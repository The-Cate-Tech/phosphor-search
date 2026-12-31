// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! The browser's window: an address bar, tabs, and a button that forgets everything.
//! There is no code here for bookmarks, history, saved logins or downloads, and so
//! nothing to switch off or to trust (D18, D20).

use crate::control::Control;
use crate::{pages, web};
use adw::prelude::*;
use gtk::{gdk, gio, glib, pango};
use phosphor_search::engines::{self, Typed};
use phosphor_search::wire::{Job, Msg, Setup};
use phosphor_search::{APP_ID, BY, HOME_PAGE, NAME, VERSION};
use serde_json::json;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
use webkit::prelude::*;

/// What a new tab starts with.
pub enum Open {
    Start,
    /// What a person typed: an address or a search.
    Typed(String),
    /// An address from a link.
    Uri(String),
    /// Whatever the page that asked for the tab wants; WebKit loads it.
    FromPage,
}

pub struct Win {
    pub win: adw::ApplicationWindow,
    tabs: adw::TabView,
    entry: gtk::Entry,
    back: gtk::Button,
    forward: gtk::Button,
    reload: gtk::Button,
    toasts: adw::ToastOverlay,
    hover: gtk::Label,
    find_bar: gtk::SearchBar,
    find_entry: gtk::SearchEntry,
    session: webkit::NetworkSession,
    settings: webkit::Settings,
    setup: RefCell<Setup>,
    control: Rc<Control>,
}

/// What a menu entry or a key does.
type Act = Box<dyn Fn(&Rc<Win>)>;

fn icon_button(icon: &str, tip: &str) -> gtk::Button {
    let b = gtk::Button::from_icon_name(icon);
    b.set_tooltip_text(Some(tip));
    b.add_css_class("flat");
    b
}

/// The site part of an address, for a tab that has no title yet.
fn site(uri: &str) -> String {
    phosphor_search::guard::host_of(uri).unwrap_or_default()
}

impl Win {
    pub fn new(app: &adw::Application, setup: Setup, control: Rc<Control>) -> Rc<Win> {
        let session = web::session(&setup);
        let w = Rc::new(Win {
            win: adw::ApplicationWindow::builder().application(app).title(NAME).default_width(1180).default_height(800).build(),
            tabs: adw::TabView::new(),
            entry: gtk::Entry::builder()
                .placeholder_text("Search or type an address")
                .hexpand(true)
                .input_purpose(gtk::InputPurpose::Url)
                .css_classes(["address"])
                .build(),
            back: icon_button("go-previous-symbolic", "Back (Alt+Left)"),
            forward: icon_button("go-next-symbolic", "Forward (Alt+Right)"),
            reload: icon_button("view-refresh-symbolic", "Reload (Ctrl+R)"),
            toasts: adw::ToastOverlay::new(),
            hover: gtk::Label::builder().ellipsize(pango::EllipsizeMode::Middle).xalign(0.0).hexpand(true).css_classes(["hover-link"]).build(),
            find_bar: gtk::SearchBar::new(),
            find_entry: gtk::SearchEntry::builder().placeholder_text("Find on this page").width_request(320).build(),
            session,
            settings: web::settings(false),
            setup: RefCell::new(setup),
            control,
        });
        w.build();
        w.actions(app);
        let open = match &w.setup.borrow().job {
            Job::Window { open: Some(t) } | Job::Shot { open: Some(t), .. } => Open::Typed(t.clone()),
            _ => Open::Start,
        };
        w.new_tab(open, None, true);
        w
    }

    fn build(self: &Rc<Self>) {
        let header = adw::HeaderBar::new();
        header.pack_start(&self.back);
        header.pack_start(&self.forward);
        header.pack_start(&self.reload);
        let clamp = adw::Clamp::builder().maximum_size(900).tightening_threshold(500).hexpand(true).child(&self.entry).build();
        header.set_title_widget(Some(&clamp));

        let menu = gtk::MenuButton::builder().icon_name("open-menu-symbolic").tooltip_text("Menu").menu_model(&self.menu()).build();
        menu.add_css_class("flat");
        header.pack_end(&menu);
        let forget = gtk::Button::builder()
            .label("Forget now")
            .tooltip_text("Close everything and start empty (Ctrl+Shift+Delete)")
            .action_name("win.forget")
            .build();
        forget.add_css_class("flat");
        forget.add_css_class("forget");
        header.pack_end(&forget);

        let tab_bar = adw::TabBar::builder().view(&self.tabs).autohide(true).build();
        self.find_bar.set_child(Some(&self.find_entry));
        self.find_bar.connect_entry(&self.find_entry);
        self.find_bar.set_show_close_button(true);

        let view = adw::ToolbarView::new();
        view.add_top_bar(&header);
        view.add_top_bar(&tab_bar);
        view.add_top_bar(&self.find_bar);
        view.set_content(Some(&self.tabs));
        view.add_bottom_bar(&self.status_bar());
        self.toasts.set_child(Some(&view));
        self.win.set_content(Some(&self.toasts));

        let w = self.clone();
        self.back.connect_clicked(move |_| {
            if let Some(v) = w.current() {
                v.go_back();
            }
        });
        let w = self.clone();
        self.forward.connect_clicked(move |_| {
            if let Some(v) = w.current() {
                v.go_forward();
            }
        });
        let w = self.clone();
        self.reload.connect_clicked(move |_| {
            if let Some(v) = w.current() {
                if v.is_loading() {
                    v.stop_loading();
                } else {
                    v.reload();
                }
            }
        });

        let w = self.clone();
        self.entry.connect_activate(move |e| {
            let text = e.text().to_string();
            if let Some(v) = w.current() {
                w.load_typed(&v, &text);
                v.grab_focus();
            }
        });
        // Escape puts the page's own address back.
        let keys = gtk::EventControllerKey::new();
        let w = self.clone();
        keys.connect_key_pressed(move |_, key, _, _| {
            if key == gdk::Key::Escape {
                if let Some(v) = w.current() {
                    v.grab_focus();
                }
                w.sync();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        self.entry.add_controller(keys);

        let w = self.clone();
        self.tabs.connect_selected_page_notify(move |_| w.sync());
        // The last tab closed is the browser closed.
        let w = self.clone();
        self.tabs.connect_page_detached(move |tabs, _, _| {
            if tabs.n_pages() == 0 {
                w.win.close();
            }
        });

        let w = self.clone();
        self.find_entry.connect_search_changed(move |e| w.find(&e.text(), 0));
        let w = self.clone();
        self.find_entry.connect_activate(move |e| w.find(&e.text(), 1));
        let w = self.clone();
        self.find_entry.connect_next_match(move |e| w.find(&e.text(), 1));
        let w = self.clone();
        self.find_entry.connect_previous_match(move |e| w.find(&e.text(), -1));
        let w = self.clone();
        self.find_bar.connect_search_mode_enabled_notify(move |bar| {
            if !bar.is_search_mode() {
                if let Some(c) = w.current().and_then(|v| v.find_controller()) {
                    c.search_finish();
                }
            }
        });
    }

    fn status_bar(self: &Rc<Self>) -> gtk::Box {
        let bar = gtk::Box::builder().orientation(gtk::Orientation::Horizontal).spacing(10).css_classes(["statusbar"]).build();
        let dot = gtk::Box::builder().valign(gtk::Align::Center).css_classes(["dot"]).build();
        let kept = gtk::Button::builder()
            .label("Nothing is kept")
            .tooltip_text("What that means, and how this box stands")
            .action_name("win.kept")
            .css_classes(["flat", "kept"])
            .build();
        bar.append(&dot);
        bar.append(&kept);
        if let phosphor_search::wire::Swap::Open { .. } = self.setup.borrow().swap {
            dot.add_css_class("open");
            bar.append(
                &gtk::Label::builder()
                    .label("Swap isn't blocked")
                    .tooltip_text("Under memory pressure, this browser's memory could be written to the swap space on disk. The start page says why.")
                    .css_classes(["swap-open"])
                    .build(),
            );
        }
        bar.append(&self.hover);
        bar.append(&gtk::Label::builder().label(format!("{NAME} {VERSION} \u{b7} {BY}")).css_classes(["by-line"]).build());
        bar
    }

    fn menu(&self) -> gio::Menu {
        let menu = gio::Menu::new();
        let first = gio::Menu::new();
        first.append(Some("New tab"), Some("win.new-tab"));
        first.append(Some("Find on this page"), Some("win.find"));
        menu.append_section(None, &first);
        let sites = gio::Menu::new();
        for e in &engines::ENGINES {
            sites.append(Some(e.name), Some(&format!("win.engine::{}", e.id)));
        }
        menu.append_section(Some("Search with"), &sites);
        let doors = gio::Menu::new();
        doors.append(Some("Sound"), Some("win.sound"));
        doors.append(Some("Phosphor Local AI\u{2026}"), Some("win.link"));
        menu.append_section(None, &doors);
        let about = gio::Menu::new();
        about.append(Some("What is kept?"), Some("win.kept"));
        about.append(Some("About Phosphor Search"), Some("win.about"));
        menu.append_section(None, &about);
        menu
    }

    fn actions(self: &Rc<Self>, app: &adw::Application) {
        let add = |name: &str, keys: &[&str], f: Act| {
            let a = gio::SimpleAction::new(name, None);
            let w = self.clone();
            a.connect_activate(move |_, _| f(&w));
            self.win.add_action(&a);
            app.set_accels_for_action(&format!("win.{name}"), keys);
        };
        add(
            "new-tab",
            &["<Control>t"],
            Box::new(|w| {
                w.new_tab(Open::Start, None, true);
            }),
        );
        add(
            "close-tab",
            &["<Control>w"],
            Box::new(|w| {
                if let Some(p) = w.tabs.selected_page() {
                    w.tabs.close_page(&p);
                }
            }),
        );
        add(
            "address",
            &["<Control>l", "F6"],
            Box::new(|w| {
                w.entry.grab_focus();
                w.entry.select_region(0, -1);
            }),
        );
        add(
            "reload",
            &["<Control>r", "F5"],
            Box::new(|w| {
                if let Some(v) = w.current() {
                    v.reload();
                }
            }),
        );
        add(
            "back",
            &["<Alt>Left"],
            Box::new(|w| {
                if let Some(v) = w.current() {
                    v.go_back();
                }
            }),
        );
        add(
            "forward",
            &["<Alt>Right"],
            Box::new(|w| {
                if let Some(v) = w.current() {
                    v.go_forward();
                }
            }),
        );
        add(
            "find",
            &["<Control>f"],
            Box::new(|w| {
                w.find_bar.set_search_mode(true);
                w.find_entry.grab_focus();
            }),
        );
        // The launcher ends this box from outside and opens an empty one. Nothing in here gets a say.
        add("forget", &["<Control><Shift>Delete"], Box::new(|w| w.control.send(&Msg::Forget)));
        add(
            "kept",
            &[],
            Box::new(|w| {
                w.new_tab(Open::Start, None, true);
            }),
        );
        add("link", &[], Box::new(|w| w.link_dialog()));
        add("about", &[], Box::new(|w| w.about()));
        add("zoom-in", &["<Control>plus", "<Control>equal"], Box::new(|w| w.zoom(1.1)));
        add("zoom-out", &["<Control>minus"], Box::new(|w| w.zoom(1.0 / 1.1)));
        add("zoom-reset", &["<Control>0"], Box::new(|w| w.zoom(0.0)));

        let engine = gio::SimpleAction::new_stateful("engine", Some(glib::VariantTy::STRING), &self.setup.borrow().engine.to_variant());
        let w = self.clone();
        engine.connect_activate(move |a, v| {
            let Some(id) = v.and_then(|v| v.str()) else { return };
            let Some(e) = engines::find(id) else { return };
            a.set_state(&id.to_variant());
            w.setup.borrow_mut().engine = id.to_string();
            w.control.send(&Msg::Set { key: "engine".into(), value: json!(id) });
            w.say(&format!("Searching with {} from now on", e.name));
        });
        self.win.add_action(&engine);

        let sound = gio::SimpleAction::new_stateful("sound", None, &self.setup.borrow().sound.to_variant());
        let w = self.clone();
        sound.connect_activate(move |_, _| w.sound_dialog());
        self.win.add_action(&sound);
    }

    fn say(&self, text: &str) {
        self.toasts.add_toast(adw::Toast::builder().title(text).timeout(4).build());
    }

    fn current(&self) -> Option<webkit::WebView> {
        self.tabs.selected_page().and_then(|p| p.child().downcast::<webkit::WebView>().ok())
    }

    fn zoom(&self, by: f64) {
        if let Some(v) = self.current() {
            v.set_zoom_level(if by == 0.0 { 1.0 } else { (v.zoom_level() * by).clamp(0.3, 4.0) });
        }
    }

    fn find(&self, text: &str, step: i32) {
        let Some(c) = self.current().and_then(|v| v.find_controller()) else { return };
        if text.is_empty() {
            c.search_finish();
        } else if step > 0 {
            c.search_next();
        } else if step < 0 {
            c.search_previous();
        } else {
            c.search(text, (webkit::FindOptions::CASE_INSENSITIVE | webkit::FindOptions::WRAP_AROUND).bits(), 500);
        }
    }

    /// What was typed in the address bar: an address is opened, anything else is searched for.
    fn load_typed(&self, view: &webkit::WebView, text: &str) {
        let s = self.setup.borrow();
        match engines::typed(text) {
            Typed::Nothing => {}
            Typed::Address(a) => view.load_uri(&a),
            Typed::Search(words) => view.load_uri(&engines::search_url(&s.engine, &words, s.searxng_port, false)),
        }
    }

    /// Brings the bar and the buttons in line with the tab in front.
    fn sync(&self) {
        let Some(v) = self.current() else { return };
        let uri = v.uri().map(|u| u.to_string()).unwrap_or_default();
        let shown = if uri == "about:blank" { "" } else { uri.as_str() };
        // Not while someone is typing in it.
        let typing = gtk::prelude::GtkWindowExt::focus(&self.win).is_some_and(|f| f.is_ancestor(&self.entry));
        if !typing && self.entry.text() != shown {
            self.entry.set_text(shown);
        }
        let loading = v.is_loading();
        self.entry.set_progress_fraction(if loading { v.estimated_load_progress().max(0.08) } else { 0.0 });
        self.back.set_sensitive(v.can_go_back());
        self.forward.set_sensitive(v.can_go_forward());
        self.reload.set_icon_name(if loading { "process-stop-symbolic" } else { "view-refresh-symbolic" });
        self.reload.set_tooltip_text(Some(if loading { "Stop" } else { "Reload (Ctrl+R)" }));
        let plain = uri.starts_with("http://") && !phosphor_search::guard::host_of(&uri).is_some_and(|h| phosphor_search::guard::plainly_private(&h));
        if plain {
            self.entry.add_css_class("plain");
            self.entry.set_secondary_icon_name(Some("channel-insecure-symbolic"));
            self.entry.set_secondary_icon_tooltip_text(Some("This page isn't encrypted. Others on the network can read it and change it."));
        } else {
            self.entry.remove_css_class("plain");
            self.entry.set_secondary_icon_name(None);
        }
        let title = v.title().map(|t| t.to_string()).filter(|t| !t.is_empty());
        self.win.set_title(Some(&title.map_or(NAME.to_string(), |t| format!("{t} \u{2013} {NAME}"))));
    }

    fn is_current(&self, v: &webkit::WebView) -> bool {
        self.current().as_ref() == Some(v)
    }

    pub fn new_tab(self: &Rc<Self>, open: Open, related: Option<&webkit::WebView>, select: bool) -> webkit::WebView {
        let view = web::view(&self.session, &self.settings, related);
        let page = self.tabs.append(&view);
        page.set_title("New tab");

        let p = page.clone();
        let w = self.clone();
        view.connect_title_notify(move |v| {
            let title = v.title().map(|t| t.to_string()).filter(|t| !t.is_empty());
            let uri = v.uri().map(|u| u.to_string()).unwrap_or_default();
            p.set_title(&title.unwrap_or_else(|| if uri == "about:blank" || uri.is_empty() { "New tab".into() } else { site(&uri) }));
            if w.is_current(v) {
                w.sync();
            }
        });
        let p = page.clone();
        let w = self.clone();
        view.connect_is_loading_notify(move |v| {
            p.set_loading(v.is_loading());
            if w.is_current(v) {
                w.sync();
            }
        });
        let w = self.clone();
        view.connect_uri_notify(move |v| {
            if w.is_current(v) {
                w.sync();
            }
        });
        let w = self.clone();
        view.connect_estimated_load_progress_notify(move |v| {
            if w.is_current(v) {
                w.sync();
            }
        });
        // Back and forward change with every step of a load.
        let w = self.clone();
        view.connect_load_changed(move |v, _| {
            if w.is_current(v) {
                w.sync();
            }
        });
        let w = self.clone();
        view.connect_mouse_target_changed(move |_, hit, _| w.hover.set_text(&hit.link_uri().map(|u| u.to_string()).unwrap_or_default()));

        let w = self.clone();
        view.connect_decide_policy(move |v, decision, kind| w.decide(v, decision, kind));
        // A page that opens a window gets a tab, and only when a person clicked for it.
        let w = self.clone();
        view.connect_create(move |v, action| {
            if !action.is_user_gesture() {
                return None;
            }
            Some(w.new_tab(Open::FromPage, Some(v), true).upcast::<gtk::Widget>())
        });
        let w = self.clone();
        view.connect_close(move |v| {
            let page = w.tabs.page(v);
            w.tabs.close_page(&page);
        });
        view.connect_load_failed(move |v, _, uri, error| {
            if error.matches(webkit::NetworkError::Cancelled) || error.matches(webkit::PolicyError::FrameLoadInterruptedByPolicyChange) {
                return false;
            }
            let advice = format!(
                "Check the address. If it was meant as a search, type it again with a space or a question mark in it. ({})",
                pages::esc(error.message())
            );
            v.load_alternate_html(
                &pages::problem("This page can't be opened", uri, "The site didn't answer, or there is no such site.", &advice),
                uri,
                None,
            );
            true
        });
        view.connect_load_failed_with_tls_errors(move |v, uri, _, _| {
            let advice = "Phosphor Search doesn't open such a site, and has no button to do it anyway: on a real site this usually means something between you and it is not what it claims to be.";
            v.load_alternate_html(&pages::problem("This site can't prove who it is", uri, "Its security certificate isn't valid.", advice), uri, None);
            true
        });
        let w = self.clone();
        view.connect_web_process_terminated(move |v, _| {
            let uri = v.uri().map(|u| u.to_string()).unwrap_or_default();
            v.load_alternate_html(
                &pages::problem(
                    "This page stopped working",
                    &uri,
                    "The part of the engine that showed it has ended.",
                    "Reload to try again. The other tabs are not affected.",
                ),
                &uri,
                None,
            );
            w.say("A page stopped working");
        });
        let w = self.clone();
        view.connect_run_file_chooser(move |_, request| {
            request.cancel();
            w.say("Phosphor Search can't reach your files, so it can't upload one");
            true
        });
        // Out of the right-click menu: everything that would save something, and the developer tools.
        view.connect_context_menu(|_, menu, _| {
            use webkit::ContextMenuAction as A;
            let drop = [
                A::DownloadLinkToDisk,
                A::DownloadImageToDisk,
                A::DownloadVideoToDisk,
                A::DownloadAudioToDisk,
                A::InspectElement,
                A::OpenLinkInNewWindow,
                A::OpenImageInNewWindow,
                A::OpenVideoInNewWindow,
                A::OpenAudioInNewWindow,
            ];
            for item in menu.items() {
                if drop.contains(&item.stock_action()) {
                    menu.remove(&item);
                }
            }
            false
        });

        match open {
            Open::Start => {
                view.load_html(&pages::start(&self.setup.borrow()), None);
                if select {
                    self.entry.set_text("");
                    self.entry.grab_focus();
                }
            }
            Open::Typed(t) => self.load_typed(&view, &t),
            Open::Uri(u) => view.load_uri(&u),
            Open::FromPage => {}
        }
        if select {
            self.tabs.set_selected_page(&page);
        }
        view
    }

    /// Every navigation and every answer passes here before the engine acts on it.
    fn decide(self: &Rc<Self>, view: &webkit::WebView, decision: &webkit::PolicyDecision, kind: webkit::PolicyDecisionType) -> bool {
        if kind == webkit::PolicyDecisionType::Response {
            // Something the engine can't show would be a download. There are none (D20).
            if decision.downcast_ref::<webkit::ResponsePolicyDecision>().is_some_and(|r| !r.is_mime_type_supported()) {
                decision.ignore();
                self.say("Phosphor Search doesn't download. Nothing was saved");
                return true;
            }
            return false;
        }
        let Some(action) = decision.downcast_ref::<webkit::NavigationPolicyDecision>().and_then(|n| n.navigation_action()) else { return false };
        let uri = action.request().and_then(|r| r.uri()).map(|u| u.to_string()).unwrap_or_default();
        if !web::allowed_scheme(&uri) {
            decision.ignore();
            let s = web::scheme(&uri);
            self.say(&if s == "file" {
                "Phosphor Search doesn't open files on this PC".to_string()
            } else {
                format!("Phosphor Search doesn't open {s}: links")
            });
            return true;
        }
        // Ctrl+click or a middle click: the link in a tab of its own, behind this one.
        let wants_tab = action.navigation_type() == webkit::NavigationType::LinkClicked
            && (action.mouse_button() == 2 || gdk::ModifierType::from_bits_truncate(action.modifiers()).contains(gdk::ModifierType::CONTROL_MASK));
        if kind == webkit::PolicyDecisionType::NavigationAction && wants_tab {
            decision.ignore();
            self.new_tab(Open::Uri(uri), None, false);
            let _ = view;
            return true;
        }
        false
    }

    fn sound_dialog(self: &Rc<Self>) {
        let on = self.setup.borrow().sound;
        let d = if on {
            adw::AlertDialog::new(
                Some("Switch sound off?"),
                Some("That closes the one door in the box.\n\nIt takes a fresh start: everything open now is forgotten."),
            )
        } else {
            adw::AlertDialog::new(
                Some("Switch sound on?"),
                Some("Sound needs one door in the box: this PC's sound system. A page that broke out of the engine could also record from the microphone through it.\n\nIt takes a fresh start: everything open now is forgotten."),
            )
        };
        d.add_responses(&[("no", "Not now"), ("yes", if on { "Switch off and restart" } else { "Switch on and restart" })]);
        d.set_default_response(Some("no"));
        d.set_close_response("no");
        let w = self.clone();
        d.connect_response(None, move |_, r| {
            if r == "yes" {
                w.control.send(&Msg::Set { key: "sound".into(), value: json!(!on) });
                w.control.send(&Msg::Restart);
            }
        });
        d.present(Some(&self.win));
    }

    fn link_dialog(self: &Rc<Self>) {
        let on = self.setup.borrow().link;
        let d = adw::AlertDialog::new(
            Some(if on { "Phosphor Local AI may search with this" } else { "Phosphor Local AI may not use this" }),
            Some(if on {
                "A model in Phosphor Local AI can run a web search and read a public web page through this PC, each in a box of its own that is gone afterwards. It can't click, type, sign in, download, or reach this PC or your home network.\n\nModels make mistakes, and a web page can try to fool one."
            } else {
                "With the link on, a model in Phosphor Local AI can run a web search and read a public web page through this PC. It can't click, type, sign in or download.\n\nIt is switched on in a terminal, outside this window, so that nothing a web page does in here can switch it on:"
            }),
        );
        if on {
            d.add_responses(&[("close", "Close"), ("off", "Switch it off")]);
            d.set_response_appearance("off", adw::ResponseAppearance::Destructive);
        } else {
            d.set_extra_child(Some(&gtk::Label::builder().label("phosphor-search link on").selectable(true).css_classes(["command"]).build()));
            d.add_responses(&[("close", "Close")]);
        }
        d.set_default_response(Some("close"));
        d.set_close_response("close");
        let w = self.clone();
        d.connect_response(None, move |_, r| {
            if r == "off" {
                w.setup.borrow_mut().link = false;
                w.control.send(&Msg::Set { key: "link".into(), value: json!(false) });
                w.say("Phosphor Local AI may not use this any more");
            }
        });
        d.present(Some(&self.win));
    }

    fn about(self: &Rc<Self>) {
        let d = adw::AboutDialog::builder()
            .application_name(NAME)
            .application_icon(APP_ID)
            .version(VERSION)
            .developer_name("Dennis Godowsky (Cate-Tech)")
            .comments("A browser that forgets. Nothing is kept outside memory, and all of it is gone when the window closes.\n\nIt shows pages with the WebKitGTK engine, which comes from your system and is updated with it.")
            .website(HOME_PAGE)
            .issue_url(format!("{HOME_PAGE}/issues"))
            .copyright("\u{a9} 2026 Dennis Walter Godowsky")
            .license_type(gtk::License::Gpl30)
            .build();
        // There is no way out of the box to another browser, and this is one: links open here.
        let w = self.clone();
        d.connect_activate_link(move |d, uri| {
            w.new_tab(Open::Uri(uri.to_string()), None, true);
            d.close();
            true
        });
        d.present(Some(&self.win));
    }

    /// A picture of the window as it is now, as PNG. For the store listing (`--dev-shot`).
    pub fn shot(&self) -> Option<Vec<u8>> {
        let paintable = gtk::WidgetPaintable::new(Some(&self.win));
        let (w, h) = (paintable.intrinsic_width(), paintable.intrinsic_height());
        let snapshot = gtk::Snapshot::new();
        paintable.snapshot(&snapshot, f64::from(w), f64::from(h));
        let node = snapshot.to_node()?;
        let texture = self.win.native()?.renderer()?.render_texture(&node, None);
        Some(texture.save_to_png_bytes().to_vec())
    }
}

pub fn run(setup: Setup, control: Rc<Control>) -> glib::ExitCode {
    // Window class = app ID, so the window, launcher and icon match.
    glib::set_prgname(Some(APP_ID));
    glib::set_application_name(NAME);
    // There is no session bus in the box, so there is nobody to be the "only instance" for.
    let app = adw::Application::builder().application_id(APP_ID).flags(gio::ApplicationFlags::NON_UNIQUE).build();
    app.connect_startup(|_| {
        gtk::Window::set_default_icon_name(APP_ID);
        crate::theme::install();
    });
    let shot = match &setup.job {
        Job::Shot { width, height, acts, .. } => Some((*width, *height, acts.clone())),
        _ => None,
    };
    let once = RefCell::new(Some((setup, control)));
    app.connect_activate(move |app| {
        let Some((setup, control)) = once.borrow_mut().take() else { return };
        let w = Win::new(app, setup, control.clone());
        if let Some((width, height, acts)) = shot.clone() {
            w.win.set_default_size(width, height);
            // When the first page has loaded (or after half a minute, on a very slow machine):
            // the menu entries, chosen as if clicked, one after the other, and then the picture.
            let started = Rc::new(std::cell::Cell::new(false));
            let (w2, app) = (w.clone(), app.clone());
            let go: Rc<dyn Fn()> = Rc::new(move || {
                if started.replace(true) {
                    return;
                }
                let mut at = 500;
                for act in acts.clone() {
                    let w = w2.clone();
                    glib::timeout_add_local_once(Duration::from_millis(at), move || match act.split_once('=') {
                        Some((name, value)) => gio::prelude::ActionGroupExt::activate_action(&w.win, name, Some(&value.to_variant())),
                        None => gio::prelude::ActionGroupExt::activate_action(&w.win, &act, None),
                    });
                    at += 300;
                }
                let (w3, app, control) = (w2.clone(), app.clone(), control.clone());
                glib::timeout_add_local_once(Duration::from_millis(at + 1500), move || {
                    let Some(view) = w3.current() else { return app.quit() };
                    let w4 = w3.clone();
                    view.evaluate_javascript("document.body.innerText", None, None, gio::Cancellable::NONE, move |r| {
                        let text = r.map(|v| v.to_str().to_string()).unwrap_or_default();
                        if let Some(png) = w4.shot() {
                            control.send(&Msg::Shot { png: phosphor_search::wire::b64(&png), text });
                        }
                        app.quit();
                    });
                });
            });
            if let Some(view) = w.current() {
                let go = go.clone();
                view.connect_load_changed(move |_, event| {
                    if event == webkit::LoadEvent::Finished {
                        go();
                    }
                });
            }
            glib::timeout_add_local_once(Duration::from_secs(30), move || go());
        }
        w.win.present();
    });
    app.run_with_args::<&str>(&[])
}
