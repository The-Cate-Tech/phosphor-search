// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! `phosphor-search`: builds the box and starts the engine in it. This program never
//! shows a web page and links no web engine.
//!
//! It never prints an address or a search, not even on an error: started from the
//! desktop, what it prints lands in the journal, on disk.

use phosphor_search::boxed::{self, Missing};
use phosphor_search::settings::Settings;
use phosphor_search::wire::{Job, Msg, Setup};
use phosphor_search::{connector, engines, err, notices, selftest, NAME, VERSION};
use serde_json::Value;
use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

fn proxy() -> (Option<String>, Vec<String>) {
    let var = |names: &[&str]| names.iter().find_map(|n| std::env::var(n).ok().filter(|v| !v.trim().is_empty()));
    let no =
        var(&["no_proxy", "NO_PROXY"]).map(|v| v.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()).unwrap_or_default();
    (var(&["https_proxy", "HTTPS_PROXY", "all_proxy", "ALL_PROXY"]), no)
}

fn setup(job: Job, s: &Settings) -> Setup {
    let (proxy, no_proxy) = proxy();
    Setup { job, engine: s.engine.clone(), searxng_port: s.searxng_port, link: s.link, sound: s.sound, swap: boxed::swap_state(), proxy, no_proxy }
}

fn missing_text(m: &Missing) -> String {
    match m {
        Missing::Root => notices::ROOT.into(),
        Missing::Bubblewrap => notices::NO_BWRAP.into(),
        Missing::Desktop => notices::NO_DESKTOP.into(),
        Missing::Window => "A part of Phosphor Search is missing (phosphor-search-window). Reinstall it: sudo dnf reinstall phosphor-search".into(),
        Missing::Library(_) => notices::engine_missing_text(),
    }
}

/// Says what's missing: in the terminal, and in a small window for whoever clicked the icon.
fn say_missing(m: &Missing) {
    eprintln!("{}", missing_text(m));
    let what = match m {
        Missing::Library(_) => "engine",
        Missing::Desktop => "desktop",
        Missing::Bubblewrap => "bubblewrap",
        _ => return,
    };
    // The small window is for whoever clicked the icon: not at a terminal, and with a desktop to show it on.
    if std::io::stderr().is_terminal() || (std::env::var_os("WAYLAND_DISPLAY").is_none() && std::env::var_os("DISPLAY").is_none()) {
        return;
    }
    if let Some(n) = boxed::notice_program() {
        let _ = std::process::Command::new(n).arg(what).status();
    }
}

/// The browser, until its window is closed. "Forget now" ends the box and opens an empty one.
fn browse(mut open: Option<String>, debug: bool, mut shot: Option<(PathBuf, i32, i32, Vec<String>)>) -> i32 {
    let program = match boxed::preflight(true) {
        Ok(p) => p,
        Err(m) => {
            say_missing(&m);
            return 1;
        }
    };
    loop {
        let mut s = Settings::load();
        let job = match &mut shot {
            // The menu entries are chosen once. After a "forget" the new box is only looked at.
            Some((_, w, h, acts)) => Job::Shot { open: open.take(), width: *w, height: *h, acts: std::mem::take(acts) },
            None => Job::Window { open: open.take() },
        };
        let mut run = match boxed::spawn(&program, &setup(job, &s), debug) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("{e}");
                return 1;
            }
        };
        let mut again = false;
        while let Some(m) = run.next(None) {
            match m {
                Msg::Set { key, value } => {
                    if s.apply(&key, &value).is_ok() {
                        let _ = s.save();
                    }
                }
                Msg::Forget | Msg::Restart => {
                    again = true;
                    break;
                }
                Msg::Shot { png, text } => {
                    if let (Some((path, ..)), Some(bytes)) = (&shot, phosphor_search::wire::unb64(&png)) {
                        let _ = std::fs::write(path, bytes);
                        let _ = std::fs::write(path.with_extension("txt"), text);
                    }
                }
                Msg::Result { .. } => {}
            }
        }
        if again {
            // Not a polite goodbye: the box is ended from outside, and its memory with it.
            run.end();
            continue;
        }
        run.finish(Duration::from_secs(5));
        return 0;
    }
}

/// One job for Phosphor Local AI in a box of its own. Always ends the box.
fn run_job(program: &Path, job: &Job) -> Value {
    let s = Settings::load();
    // For a developer at a terminal. What the engine prints can name sites, so never by default.
    let debug = std::env::var_os("PHOSPHOR_SEARCH_DEBUG").is_some();
    let mut run = match boxed::spawn(program, &setup(job.clone(), &s), debug) {
        Ok(r) => r,
        Err(e) => return serde_json::json!({ "ok": false, "why": "setup", "detail": e }),
    };
    let until = Instant::now() + connector::ONE_JOB;
    let mut answer = serde_json::json!({ "ok": false, "why": "slow" });
    loop {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        match run.next(Some(left.min(Duration::from_millis(500)))) {
            Some(Msg::Result { value }) => {
                answer = value;
                break;
            }
            Some(_) => {}
            None if matches!(run.child.try_wait(), Ok(Some(_)) | Err(_)) => {
                // It ended without an answer. One last look, in case the answer was on its way.
                answer = match run.next(Some(Duration::from_millis(200))) {
                    Some(Msg::Result { value }) => value,
                    _ => serde_json::json!({ "ok": false, "why": "failed", "detail": "the engine stopped" }),
                };
                break;
            }
            None => {}
        }
    }
    run.end();
    if debug {
        eprintln!("engine: {answer}");
    }
    answer
}

fn call(tool: &str, args: &str) -> i32 {
    // If Phosphor Local AI goes away, so does this, and the box with it.
    unsafe { libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM) };
    let a = match serde_json::from_str::<Value>(if args.trim().is_empty() { "{}" } else { args }) {
        Err(e) => err(format!("The arguments aren't JSON: {e}")),
        Ok(a) => {
            let linked = Settings::load().link;
            // Looked up only when a box is really needed, so a refusal costs nothing.
            let program = std::cell::OnceCell::new();
            connector::call(tool, &a, linked, &|job| match program.get_or_init(|| boxed::preflight(true)) {
                Ok(p) => run_job(p, job),
                Err(m) => serde_json::json!({ "ok": false, "why": "setup", "detail": missing_text(m).lines().next().unwrap_or("") }),
            })
        }
    };
    // Not println: if whoever asked has gone away, there is nobody to tell, and nothing to panic about.
    let _ = writeln!(std::io::stdout(), "{a}");
    i32::from(a["ok"] != true)
}

/// True when exactly `word` was typed at a keyboard. A program that a model runs has no
/// terminal, so it can't answer this for itself.
fn typed(prompt: &str, word: &str) -> bool {
    if !std::io::stdin().is_terminal() {
        println!("This has to be typed by a person, at a terminal.");
        return false;
    }
    print!("{prompt}");
    let _ = std::io::stdout().flush();
    let mut line = String::new();
    std::io::stdin().read_line(&mut line).is_ok() && line.trim().eq_ignore_ascii_case(word)
}

fn para(text: &str) {
    let mut line = String::new();
    for w in text.split_whitespace() {
        if line.len() + w.len() + 1 > 88 {
            println!("{line}");
            line.clear();
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(w);
    }
    println!("{line}\n");
}

fn save(s: &Settings) -> i32 {
    match s.save() {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("The setting couldn't be saved: {e}");
            1
        }
    }
}

fn link(arg: Option<&str>) -> i32 {
    let mut s = Settings::load();
    match arg {
        None => {
            println!("Phosphor Local AI {} search and read with Phosphor Search.", if s.link { "may" } else { "may not" });
            0
        }
        Some("on") => {
            println!("{}\n", notices::AI_TITLE);
            notices::AI_LINK.iter().for_each(|t| para(t));
            if !typed("Type yes to allow it: ", "yes") {
                println!("Phosphor Link stays as it was.");
                return 0;
            }
            s.link = true;
            let code = save(&s);
            if code == 0 {
                println!("Phosphor Link is on. In Phosphor Local AI: TOOLS, then Phosphor apps on this PC.");
            }
            code
        }
        Some("off") => {
            s.link = false;
            let code = save(&s);
            if code == 0 {
                println!("Phosphor Link is off.");
            }
            code
        }
        Some(_) => usage(),
    }
}

fn engine(arg: Option<&str>) -> i32 {
    let mut s = Settings::load();
    match arg {
        None => {
            for e in &engines::ENGINES {
                println!("{} {:<11} {} ({})", if e.id == s.engine { "*" } else { " " }, e.id, e.name, e.about);
            }
            println!("\nChoose one with: phosphor-search engine NAME");
            0
        }
        Some(id) if engines::find(id).is_some() => {
            s.engine = id.to_string();
            save(&s)
        }
        Some(_) => {
            eprintln!("There is no search site with that name. See them with: phosphor-search engine");
            2
        }
    }
}

fn sound(arg: Option<&str>) -> i32 {
    let mut s = Settings::load();
    match arg {
        None => println!("Sound is {}.", if s.sound { "on" } else { "off" }),
        Some("on") => {
            s.sound = true;
            println!("Sound is on from the next start. It opens one door in the box: the sound system, which a page that broke out of the engine could also record from.");
            return save(&s);
        }
        Some("off") => {
            s.sound = false;
            println!("Sound is off from the next start.");
            return save(&s);
        }
        Some(_) => return usage(),
    }
    0
}

fn status() -> i32 {
    let s = Settings::load();
    println!("{NAME} {VERSION}");
    println!(
        "Kept on this PC:      four settings, in {}. Nothing about what you browse",
        phosphor_search::settings::dir().join("settings.json").display()
    );
    println!("Search site:          {}", engines::find(&s.engine).map_or("?", |e| e.name));
    println!("Sound:                {}", if s.sound { "on" } else { "off" });
    println!("Phosphor Local AI:    {}", if s.link { "may search and read through this" } else { "may not use this" });
    println!("Swap:                 {}", selftest::swap_words(&boxed::swap_state()));
    match boxed::window_program().map(|p| boxed::engine_missing(&p)) {
        Some(None) => println!("Web engine:           installed"),
        _ => println!("Web engine:           not installed\n\n{}", notices::engine_missing_text()),
    }
    0
}

fn usage() -> i32 {
    eprint!("{}", notices::HELP);
    2
}

/// Words on the command line can be read by every account on the PC, in the process
/// list, for as long as the browser is open. So when there is an address, a search or a
/// tool call there, this program starts itself again with the words in its environment
/// instead, which only the same account can read.
fn arguments() -> Vec<String> {
    const KEY: &str = "PHOSPHOR_SEARCH_ARGS";
    if let Ok(packed) = std::env::var(KEY) {
        std::env::remove_var(KEY);
        if let Ok(args) = serde_json::from_str::<Vec<String>>(&packed) {
            return args;
        }
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let private = match args.first().map(String::as_str) {
        None => false,
        Some("call") => args.len() > 2,
        Some("--debug" | "--dev-shot") => args.len() > 1,
        Some(first) => !first.starts_with('-') && !matches!(first, "link" | "engine" | "sound" | "status" | "help"),
    };
    if private {
        if let (Ok(me), Ok(packed)) = (std::env::current_exe(), serde_json::to_string(&args)) {
            use std::os::unix::process::CommandExt;
            // Only comes back if it didn't work. Then go on as started.
            let _ = std::process::Command::new(me).env(KEY, packed).exec();
        }
    }
    args
}

fn main() {
    let args = arguments();
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    // The commands that only print end quietly when nobody reads on (`... | head`). The
    // others write to the engine's pipe and must hear about a broken one instead.
    if matches!(
        a.first(),
        Some(&("--selftest" | "--help" | "-h" | "help" | "--version" | "-V" | "--tool-schema" | "status" | "engine" | "sound" | "link"))
    ) {
        unsafe { libc::signal(libc::SIGPIPE, libc::SIG_DFL) };
    }
    let root = unsafe { libc::geteuid() } == 0;
    let code = match a.as_slice() {
        ["--help" | "-h" | "help"] => {
            print!("{}", notices::HELP);
            0
        }
        ["--version" | "-V"] => {
            println!("{NAME} {VERSION}");
            0
        }
        ["--selftest"] => selftest::run(),
        ["--tool-schema"] => {
            println!("{}", connector::tool_schema());
            0
        }
        // Run by the self-test, inside a box.
        ["--probe"] => {
            println!("{}", selftest::probe_line(&boxed::probe()));
            0
        }
        _ if root => {
            eprintln!("{}", notices::ROOT);
            2
        }
        ["call", tool] => call(tool, "{}"),
        ["call", tool, json] => call(tool, json),
        ["link"] => link(None),
        ["link", x] => link(Some(x)),
        ["engine"] => engine(None),
        ["engine", x] => engine(Some(x)),
        ["sound"] => sound(None),
        ["sound", x] => sound(Some(x)),
        ["status"] => status(),
        // For developers: FILE WIDTHxHEIGHT [--act ENTRY,ENTRY] [ADDRESS]. Writes a picture of the window and the page's text.
        ["--dev-shot", file, size, rest @ ..] => match size.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))) {
            Some((w, h)) => {
                let (acts, rest) = match rest {
                    ["--act", list, more @ ..] => (list.split(',').map(String::from).collect(), more),
                    more => (Vec::new(), more),
                };
                browse((!rest.is_empty()).then(|| rest.join(" ")), false, Some((PathBuf::from(file), w, h, acts)))
            }
            None => usage(),
        },
        ["--debug", rest @ ..] => browse((!rest.is_empty()).then(|| rest.join(" ")), true, None),
        [first, ..] if first.starts_with('-') => usage(),
        words => browse((!words.is_empty()).then(|| words.join(" ")), false, None),
    };
    std::process::exit(code);
}
