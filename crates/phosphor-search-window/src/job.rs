// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! One job for Phosphor Local AI: a search or a page, read and handed back as text. No
//! window is ever shown. The answer goes out and the process ends, and the box with it.
//!
//! The fence (D16): a job only opens public web addresses. A page that sends the engine
//! to this PC or the home network ends the job with a refusal instead of an answer.

use crate::control::Control;
use crate::web;
use gtk::prelude::*;
use gtk::{gio, glib};
use phosphor_search::wire::{Job, Msg, Setup};
use phosphor_search::{engines, guard};
use serde_json::{json, Value};
use std::cell::{Cell, RefCell};
use std::net::IpAddr;
use std::rc::Rc;
use std::time::Duration;
use webkit::prelude::*;

const EXTRACT: &str = include_str!("extract.js");
/// The launcher gives up at 28 seconds; answer before that.
const PATIENCE: Duration = Duration::from_secs(22);

fn fail(why: &str, detail: &str) -> Value {
    json!({ "ok": false, "why": why, "detail": detail })
}

enum Fence {
    Allow,
    /// Not the web at all (mailto:, an app's own links). Not opened, and not a reason to fail.
    Skip,
    Refuse,
    /// A name: allowed if it doesn't lead to this PC or the home network.
    Ask(String),
}

fn fence(uri: &str, own: Option<&str>) -> Fence {
    match web::scheme(uri).as_str() {
        "about" | "blob" | "data" => Fence::Allow,
        "http" | "https" => {
            // The person's own SearXNG, when the search was asked of it.
            if own.is_some_and(|o| uri == o || uri.starts_with(&format!("{o}/"))) {
                return Fence::Allow;
            }
            match guard::host_of(uri) {
                None => Fence::Refuse,
                Some(h) if guard::plainly_private(&h) => Fence::Refuse,
                Some(h) if h.parse::<IpAddr>().is_ok() => Fence::Allow,
                Some(h) => Fence::Ask(h),
            }
        }
        _ => Fence::Skip,
    }
}

struct State {
    kind: &'static str,
    limit: usize,
    view: webkit::WebView,
    control: Rc<Control>,
    main: glib::MainLoop,
    done: Cell<bool>,
    status: Cell<u32>,
    tries: Cell<u32>,
    last: Cell<usize>,
    best: RefCell<Option<Value>>,
}

impl State {
    fn finish(&self, v: Value) {
        if !self.done.replace(true) {
            self.control.send(&Msg::Result { value: v });
            self.main.quit();
        }
    }

    /// What the page gave, as an answer. `last_word` is true when there's no time for another look.
    fn weigh(self: &Rc<Self>, x: Value, last_word: bool) {
        if x["check"] == true {
            return self.finish(fail("check", ""));
        }
        let status = self.status.get();
        let amount =
            if self.kind == "search" { x["results"].as_array().map_or(0, Vec::len) } else { x["text"].as_str().map_or(0, |t| t.trim().len()) };
        let settled = amount > 0 && amount == self.last.get();
        self.last.set(amount);
        self.tries.set(self.tries.get() + 1);
        if !(settled || last_word || self.tries.get() >= 10) {
            *self.best.borrow_mut() = Some(x);
            let me = self.clone();
            glib::timeout_add_local_once(Duration::from_millis(450), move || me.look(false));
            return;
        }
        if status >= 400 && (self.kind == "read" || amount == 0) {
            return self.finish(fail("failed", &format!("the site answered with error {status}")));
        }
        if amount == 0 {
            // The detail is for a developer (PHOSPHOR_SEARCH_DEBUG). A model is only told "no results".
            return self.finish(fail(
                "empty",
                &format!("{} | {} characters | {}", x["title"].as_str().unwrap_or(""), x["len"], x["head"].as_str().unwrap_or("")),
            ));
        }
        self.finish(json!({ "ok": true, "url": x["url"], "title": x["title"], "results": x["results"], "text": x["text"] }));
    }

    fn look(self: &Rc<Self>, last_word: bool) {
        if self.done.get() {
            return;
        }
        let script = format!("{EXTRACT}({}, {})", json!(self.kind), self.limit.clamp(1, 10));
        let me = self.clone();
        // A world of its own: the page's scripts can't see or change what this runs.
        self.view.evaluate_javascript(&script, Some("phosphor-search"), None, gio::Cancellable::NONE, move |r| {
            let x = r.ok().map(|v| v.to_str().to_string()).and_then(|t| serde_json::from_str::<Value>(&t).ok());
            match x {
                Some(x) => me.weigh(x, last_word),
                None if last_word => me.finish(fail("failed", "the page couldn't be read")),
                None => {
                    let again = me.clone();
                    me.tries.set(me.tries.get() + 1);
                    let over = me.tries.get() >= 10;
                    glib::timeout_add_local_once(Duration::from_millis(450), move || again.look(over));
                }
            }
        });
    }
}

pub fn run(setup: &Setup, control: Rc<Control>) -> glib::ExitCode {
    if gtk::init().is_err() {
        control.send(&Msg::Result { value: fail("failed", "there is no desktop session to run the engine in") });
        return glib::ExitCode::FAILURE;
    }
    let (kind, url, limit, own) = match &setup.job {
        Job::Search { query, engine, limit } => {
            let own = (engine == engines::SEARXNG).then(|| engines::searxng_base(setup.searxng_port));
            ("search", engines::search_url(engine, query, setup.searxng_port, true), *limit, own)
        }
        Job::Read { url, limit } => ("read", url.clone(), *limit, None),
        _ => return glib::ExitCode::FAILURE,
    };
    let session = web::session(setup);
    let view = web::view(&session, &web::settings(true), None);
    // Never shown. It gets a size anyway, so pages lay themselves out as for a real window.
    let window = gtk::Window::new();
    window.set_child(Some(&view));
    view.allocate(1280, 900, -1, None);

    let st = Rc::new(State {
        kind,
        limit,
        view: view.clone(),
        control,
        main: glib::MainLoop::new(None, false),
        done: Cell::new(false),
        status: Cell::new(0),
        tries: Cell::new(0),
        last: Cell::new(usize::MAX),
        best: RefCell::new(None),
    });

    let s = st.clone();
    view.connect_decide_policy(move |_, decision, kind| {
        if kind == webkit::PolicyDecisionType::Response {
            if let Some(r) = decision.downcast_ref::<webkit::ResponsePolicyDecision>() {
                if r.is_main_frame_main_resource() {
                    s.status.set(r.response().map_or(0, |x| x.status_code()));
                }
                if !r.is_mime_type_supported() {
                    decision.ignore();
                    if r.is_main_frame_main_resource() {
                        let status = s.status.get();
                        s.finish(fail(
                            "failed",
                            &if status >= 400 {
                                format!("the site answered with error {status}")
                            } else {
                                "that address is a file, not a page".into()
                            },
                        ));
                    }
                    return true;
                }
            }
            return false;
        }
        let uri = decision
            .downcast_ref::<webkit::NavigationPolicyDecision>()
            .and_then(|n| n.navigation_action())
            .and_then(|a| a.request())
            .and_then(|r| r.uri())
            .map(|u| u.to_string())
            .unwrap_or_default();
        if kind == webkit::PolicyDecisionType::NewWindowAction {
            decision.ignore();
            return true;
        }
        match fence(&uri, own.as_deref()) {
            Fence::Allow => false,
            Fence::Skip => {
                decision.ignore();
                true
            }
            Fence::Refuse => {
                decision.ignore();
                s.finish(fail("refused", ""));
                true
            }
            Fence::Ask(host) => {
                let (decision, s) = (decision.clone(), s.clone());
                gio::Resolver::default().lookup_by_name_async(&host, gio::Cancellable::NONE, move |found| {
                    let private = found.is_ok_and(|list| list.iter().any(|a| a.to_str().parse::<IpAddr>().is_ok_and(guard::private)));
                    if private {
                        decision.ignore();
                        s.finish(fail("refused", ""));
                    } else {
                        // A name that can't be looked up here may still load, through a proxy. The engine says so if not.
                        decision.use_();
                    }
                });
                true
            }
        }
    });

    let s = st.clone();
    view.connect_load_changed(move |_, event| {
        if event == webkit::LoadEvent::Finished {
            let s = s.clone();
            glib::timeout_add_local_once(Duration::from_millis(250), move || s.look(false));
        }
    });
    let s = st.clone();
    view.connect_load_failed(move |_, _, _, error| {
        // A stop of our own making (the fence, a file) has already answered.
        if !error.matches(webkit::NetworkError::Cancelled) {
            s.finish(fail("failed", error.message()));
        }
        true
    });
    let s = st.clone();
    view.connect_load_failed_with_tls_errors(move |_, _, _, _| {
        s.finish(fail("failed", "the site's certificate isn't valid"));
        true
    });
    let s = st.clone();
    view.connect_web_process_terminated(move |_, _| s.finish(fail("failed", "the engine stopped on that page")));

    let s = st.clone();
    glib::timeout_add_local_once(PATIENCE, move || {
        // Out of time. Whatever the page has by now is the answer.
        if s.best.borrow().is_some() || s.tries.get() > 0 {
            s.look(true);
            let s = s.clone();
            glib::timeout_add_local_once(Duration::from_millis(1500), move || s.finish(fail("slow", "")));
        } else {
            s.finish(fail("slow", ""));
        }
    });

    view.load_uri(&url);
    st.main.run();
    glib::ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fence_lets_the_web_through_and_nothing_of_the_home() {
        assert!(matches!(fence("https://rockylinux.org/", None), Fence::Ask(h) if h == "rockylinux.org"));
        assert!(matches!(fence("https://1.1.1.1/", None), Fence::Allow));
        assert!(matches!(fence("about:blank", None), Fence::Allow));
        for u in ["http://127.0.0.1:8888/search?q=x", "http://192.168.1.1/", "http://nas.local/", "https://u:p@a.example/", "http://[fd7a::1]/"] {
            assert!(matches!(fence(u, None), Fence::Refuse), "{u}");
        }
        for u in ["mailto:a@b.example", "file:///etc/passwd", "tel:1", "javascript:1"] {
            assert!(matches!(fence(u, None), Fence::Skip), "{u}");
        }
    }

    #[test]
    fn only_the_persons_own_searxng_is_let_through() {
        let own = Some("http://127.0.0.1:8888");
        assert!(matches!(fence("http://127.0.0.1:8888/search?q=x", own), Fence::Allow));
        assert!(matches!(fence("http://127.0.0.1:8888", own), Fence::Allow));
        assert!(matches!(fence("http://127.0.0.1:88889/", own), Fence::Refuse));
        assert!(matches!(fence("http://127.0.0.1:8096/", own), Fence::Refuse));
    }
}
