// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! `phosphor-search-notice`: one small window that says what Phosphor Search is missing
//! and how to get it. It exists because the browser's own window can't start without the
//! web engine, and someone who clicked the icon has no terminal to read an error in (D22).
//! It links GTK and nothing of the web.

use adw::prelude::*;
use gtk::{gdk, glib};
use phosphor_search::{notices, APP_ID, NAME};

fn text(what: &str) -> (&'static str, String, Vec<&'static str>) {
    match what {
        "desktop" => ("Phosphor Search needs a Wayland session", notices::NO_DESKTOP.into(), vec![]),
        "bubblewrap" => (
            "One part is missing",
            "Phosphor Search builds its box with bubblewrap, and it isn't installed.".into(),
            vec!["sudo dnf install bubblewrap"],
        ),
        _ => {
            let os = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
            let (why, steps) = notices::engine_steps(&os);
            ("The web engine isn't installed", why.into(), steps)
        }
    }
}

fn main() -> glib::ExitCode {
    let what = std::env::args().nth(1).unwrap_or_default();
    glib::set_prgname(Some(APP_ID));
    glib::set_application_name(NAME);
    let app = adw::Application::builder().application_id(format!("{APP_ID}.Notice")).build();
    app.connect_activate(move |app| {
        gtk::Window::set_default_icon_name(APP_ID);
        adw::StyleManager::default().set_color_scheme(adw::ColorScheme::ForceDark);
        let (title, why, steps) = text(&what);
        let page = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(14)
            .margin_top(8)
            .margin_bottom(26)
            .margin_start(28)
            .margin_end(28)
            .build();
        page.append(&gtk::Label::builder().label(title).css_classes(["title-2"]).xalign(0.0).wrap(true).build());
        page.append(&gtk::Label::builder().label(&why).xalign(0.0).wrap(true).build());
        if !steps.is_empty() {
            page.append(&gtk::Label::builder().label("In a terminal, one line at a time:").xalign(0.0).css_classes(["dim-label"]).build());
            for s in &steps {
                let row = gtk::Box::builder().orientation(gtk::Orientation::Horizontal).spacing(8).build();
                row.append(&gtk::Label::builder().label(*s).selectable(true).xalign(0.0).hexpand(true).css_classes(["monospace", "card"]).build());
                let copy = gtk::Button::builder().label("Copy").build();
                let line = s.to_string();
                copy.connect_clicked(move |b| {
                    if let Some(d) = gdk::Display::default() {
                        d.clipboard().set_text(&line);
                        b.set_label("Copied");
                    }
                });
                row.append(&copy);
                page.append(&row);
            }
            page.append(&gtk::Label::builder().label("Then start Phosphor Search again.").xalign(0.0).build());
        }
        let view = adw::ToolbarView::new();
        view.add_top_bar(&adw::HeaderBar::new());
        view.set_content(Some(&page));
        let win = adw::ApplicationWindow::builder().application(app).title(NAME).default_width(560).content(&view).build();
        win.present();
    });
    app.run_with_args::<&str>(&[])
}
