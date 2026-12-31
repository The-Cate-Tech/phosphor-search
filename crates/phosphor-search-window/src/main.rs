// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! `phosphor-search-window`: the window and the web engine. It is the only part that
//! meets web pages, and it only runs inside the box that `phosphor-search` builds.
//!
//! Before anything else it looks at the box itself: is every place it could write to
//! memory? If not, it stops. That check is made here, at every start, and not taken on
//! trust from whoever started it.

mod control;
mod job;
mod pages;
mod theme;
mod web;
mod window;

use gtk::glib;
use phosphor_search::wire::{Job, Setup};
use phosphor_search::{boxed, NAME, VERSION};
use std::io::BufRead;
use std::rc::Rc;

fn main() -> glib::ExitCode {
    // Asked from outside the box, to see whether the engine's libraries are installed.
    if std::env::args().nth(1).as_deref() == Some("--version") {
        println!("{NAME} {VERSION} (window)");
        return glib::ExitCode::SUCCESS;
    }
    let probe = boxed::probe();
    if !probe.closed {
        eprintln!("This is the inside of Phosphor Search. It only runs in its box, and this isn't one:");
        probe.problems.iter().for_each(|p| eprintln!("  {p}"));
        eprintln!("Start the browser with: phosphor-search");
        return glib::ExitCode::from(2);
    }
    // No memory dump on a crash, and no other program of this account may read this one's memory.
    unsafe { libc::prctl(libc::PR_SET_DUMPABLE, 0) };
    let control = Rc::new(control::Control::take());

    let mut line = String::new();
    let setup = std::io::stdin().lock().read_line(&mut line).ok().and_then(|_| serde_json::from_str::<Setup>(&line).ok());
    let Some(setup) = setup else {
        eprintln!("Started without a job. Start the browser with: phosphor-search");
        return glib::ExitCode::from(2);
    };
    match setup.job {
        Job::Window { .. } | Job::Shot { .. } => window::run(setup, control),
        Job::Search { .. } | Job::Read { .. } => job::run(&setup, control),
    }
}
