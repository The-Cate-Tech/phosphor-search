// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! `phosphor-search --selftest`: is the box closed on this PC? It builds a real box,
//! steps inside and tries to write to the disk. Needs no network and no desktop.

use crate::boxed::{self, Host, Opts, Probe};
use crate::wire::Swap;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};

/// What `--probe` prints from inside the box, and the self-test reads outside it.
pub fn probe_line(p: &Probe) -> String {
    serde_json::json!({ "closed": p.closed, "problems": p.problems, "core_dumps_off": p.core_dumps_off }).to_string()
}

/// Builds a box without a window, runs this program's own `--probe` in it.
pub fn boxed_probe() -> Result<Probe, String> {
    let me = std::env::current_exe().and_then(|p| p.canonicalize()).map_err(|e| format!("can't find this program: {e}"))?;
    let opts = Opts { program: me.to_string_lossy().into_owned(), args: vec!["--probe".into()], display: false, sound: false };
    let argv = boxed::plan(&Host::read(), &opts)?;
    let mut cmd = Command::new(&argv[0]);
    cmd.args(&argv[1..]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    unsafe {
        cmd.pre_exec(|| {
            let none = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
            libc::setrlimit(libc::RLIMIT_CORE, &none);
            Ok(())
        });
    }
    let out = cmd.output().map_err(|e| format!("bubblewrap didn't start: {e}"))?;
    let said = String::from_utf8_lossy(&out.stdout);
    let v: serde_json::Value = said.lines().last().and_then(|l| serde_json::from_str(l).ok()).ok_or_else(|| {
        let why = String::from_utf8_lossy(&out.stderr);
        format!("the box didn't open: {}", why.lines().last().unwrap_or("no reason given").trim())
    })?;
    Ok(Probe {
        closed: v["closed"] == true,
        problems: v["problems"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default(),
        core_dumps_off: v["core_dumps_off"] == true,
    })
}

/// Starts a box that only sleeps, the way the browser's is started, and reads the
/// kernel's swap limit for it from outside. "Blocked" is then something seen, not hoped.
pub fn swap_really_blocked() -> Result<(), String> {
    let opts = Opts { program: "/usr/bin/sleep".into(), args: vec!["4".into()], display: false, sound: false };
    let argv = boxed::no_swap(boxed::plan(&Host::read(), &opts)?);
    let mut child = Command::new(&argv[0])
        .args(&argv[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let until = std::time::Instant::now() + std::time::Duration::from_secs(3);
    let mut seen = None;
    // The limit is written a moment after the process is moved, so "not yet" is not "no".
    while seen.as_deref() != Some("0") && std::time::Instant::now() < until && matches!(child.try_wait(), Ok(None)) {
        seen = boxed::swap_max_of(child.id());
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    let _ = child.kill();
    let _ = child.wait();
    match seen.as_deref() {
        Some("0") => Ok(()),
        Some(other) => Err(format!("the kernel's swap limit for the box is {other}, not 0")),
        None => Err("the box's swap limit couldn't be read".into()),
    }
}

pub fn swap_words(s: &Swap) -> String {
    match s {
        Swap::Blocked => "the box is kept out of swap".into(),
        Swap::None => "this PC has no swap on a disk, so there is nothing to block".into(),
        Swap::Open { why } => format!("swap is NOT blocked for the box: {why}. Memory could be written to the swap space on disk"),
    }
}

/// Prints one line per check. 0 when the box works and is closed.
pub fn run() -> i32 {
    let mut bad = 0;
    let mut line = |good: bool, text: String| {
        println!("{}  {text}", if good { "ok" } else { "NO" });
        bad += i32::from(!good);
    };
    let have_bwrap = std::path::Path::new(boxed::BWRAP).is_file();
    line(have_bwrap, if have_bwrap { "bubblewrap is installed".into() } else { "bubblewrap is missing: sudo dnf install bubblewrap".into() });
    if have_bwrap {
        match boxed_probe() {
            Ok(p) => {
                line(
                    p.closed,
                    if p.closed {
                        "a box opens, and from inside it nothing on a disk can be written".into()
                    } else {
                        format!("the box has holes: {}", p.problems.join("; "))
                    },
                );
                line(
                    p.core_dumps_off,
                    if p.core_dumps_off {
                        "a crash in the box leaves no memory dump".into()
                    } else {
                        "core dumps are still allowed in the box".into()
                    },
                );
            }
            Err(e) => line(false, e),
        }
    }
    match boxed::window_program() {
        None => line(false, "the engine program (phosphor-search-window) is missing: reinstall Phosphor Search".into()),
        Some(p) => match boxed::engine_missing(&p) {
            None => line(true, "the web engine is installed".into()),
            Some(_) => line(false, format!("the web engine isn't installed.\n    {}", crate::notices::engine_missing_text().replace('\n', "\n    "))),
        },
    }
    // The last two are for a person to read. They don't fail the test: a build machine has neither.
    let swap = boxed::swap_state();
    match (&swap, have_bwrap) {
        (Swap::Blocked, true) => match swap_really_blocked() {
            Ok(()) => println!("ok  the box is kept out of swap (checked: the kernel's swap limit for it is 0)"),
            Err(e) => println!("--  swap is NOT blocked for the box: {e}"),
        },
        _ => println!("--  {}", swap_words(&swap)),
    }
    println!(
        "--  {}",
        if Host::read().wayland.is_some() {
            "a Wayland desktop is here"
        } else {
            "no Wayland desktop here (the browser needs one, this test doesn't)"
        }
    );
    println!("{}", if bad == 0 { "Phosphor Search works on this PC." } else { "Phosphor Search can't work like this." });
    i32::from(bad != 0)
}
