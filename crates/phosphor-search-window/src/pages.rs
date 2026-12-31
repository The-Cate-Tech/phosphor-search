// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! The browser's own pages: the start page and the page shown when a site can't be opened.
//! Plain HTML made here, with no script and nothing loaded from anywhere.

use crate::theme::modern::*;
use phosphor_search::engines;
use phosphor_search::wire::{Setup, Swap};
use phosphor_search::{BY, NAME, VERSION};

/// Text from outside, made safe to put between tags.
pub fn esc(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

fn shell(title: &str, body: &str) -> String {
    format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><title>{title}</title>
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'">
<style>
html {{ background: {DEFAULT_BG}; color: {DEFAULT_FG}; font-family: {FONT}; font-size: 15px; line-height: 1.5; }}
body {{ max-width: 660px; margin: 9vh auto 40px; padding: 0 24px; }}
h1 {{ font-size: 2.1em; font-weight: 800; letter-spacing: -0.5px; margin: 0 0 2px; }}
h1 span {{ color: {GREEN}; }}
h2 {{ font-size: 0.8em; letter-spacing: 1px; text-transform: uppercase; color: {DIM}; margin: 30px 0 8px; font-weight: 700; }}
p {{ margin: 8px 0; color: {LABEL}; }}
.lead {{ font-size: 1.15em; color: {DEFAULT_FG}; }}
.card {{ background: {PANEL_FACE}; border: 1px solid {PANEL_EDGE}; border-radius: 14px; padding: 4px 18px; }}
.row {{ display: flex; gap: 14px; padding: 11px 0; border-top: 1px solid {PANEL_EDGE}; align-items: baseline; }}
.row:first-child {{ border-top: 0; }}
.row b {{ flex: 0 0 150px; color: {DEFAULT_FG}; font-weight: 600; }}
.row span {{ color: {LABEL}; }}
.row .state {{ color: {DEFAULT_FG}; font-weight: 600; }}
.row .good {{ color: {GREEN}; }}
.row .warn {{ color: {AMBER}; }}
kbd {{ font-family: inherit; background: {BTN}; border: 1px solid {PANEL_EDGE}; border-radius: 6px; padding: 1px 7px; font-size: 0.9em; color: {DEFAULT_FG}; }}
code {{ font-family: "JetBrains Mono", "Source Code Pro", "Noto Sans Mono", "DejaVu Sans Mono", monospace; color: {GREEN}; background: {STATUS_BG}; border: 1px solid {PANEL_EDGE}; border-radius: 6px; padding: 1px 6px; font-size: 0.92em; }}
a {{ color: {GREEN}; }}
.foot {{ margin-top: 34px; color: {DIM}; font-size: 0.85em; }}
.url {{ word-break: break-all; color: {DEFAULT_FG}; }}
</style></head><body>{body}</body></html>"#
    )
}

fn row(name: &str, class: &str, state: &str, more: &str) -> String {
    format!(r#"<div class="row"><b>{name}</b><span><span class="state {class}">{state}</span> {more}</span></div>"#)
}

/// The start page: what is kept (nothing), and how this box stands right now.
pub fn start(setup: &Setup) -> String {
    let swap = match &setup.swap {
        Swap::Blocked => row("Swap", "good", "Blocked.", "The kernel may not move this browser's memory to the swap space on disk."),
        Swap::None => row("Swap", "good", "None on a disk.", "This PC has no swap space that memory could be written to."),
        Swap::Open { why } => row(
            "Swap",
            "warn",
            "Not blocked.",
            &format!("Under memory pressure, parts of this browser's memory could be written to the swap space on disk ({}).", esc(why)),
        ),
    };
    let sound = if setup.sound {
        row("Sound", "warn", "On.", "The sound system is the one door in the box. Switch it off in the menu.")
    } else {
        row("Sound", "good", "Off.", "Videos are silent until you switch sound on in the menu. It needs a door in the box.")
    };
    let ai = if setup.link {
        row(
            "Phosphor Local AI",
            "warn",
            "May search with this.",
            "It can run a search and read a public page, each in a box of its own. Switch it off in the menu.",
        )
    } else {
        row("Phosphor Local AI", "good", "May not use this.", "A person has to switch that on, in a terminal.")
    };
    let site = engines::find(&setup.engine).map_or("DuckDuckGo", |e| e.name);
    let body = format!(
        r#"<h1>Phosphor <span>Search</span></h1>
<p class="lead">A browser that forgets. Type an address or a search in the bar above.</p>
<h2>What is kept</h2>
<div class="card">
{disk}{swap}{dumps}{sound}{ai}{search}
</div>
<h2>What that doesn't do</h2>
<p>It forgets; it doesn't hide you. A site still sees your network address (your VPN's, if you use one) and what you type into it, and within one sitting it can tell that it's the same browser. For hiding who you are, use Tor Browser or Mullvad Browser.</p>
<p>There are no bookmarks, no history, no saved passwords and no downloads. Hibernating the PC writes all memory to disk, this browser's included.</p>
<h2>Keys</h2>
<p><kbd>Ctrl</kbd> <kbd>L</kbd> address bar &nbsp; <kbd>Ctrl</kbd> <kbd>T</kbd> new tab &nbsp; <kbd>Ctrl</kbd> <kbd>W</kbd> close tab &nbsp; <kbd>Ctrl</kbd> <kbd>F</kbd> find &nbsp; <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>Del</kbd> forget now</p>
<p class="foot">{NAME} {VERSION} &middot; {BY}</p>"#,
        disk = row(
            "Disk",
            "good",
            "Nothing.",
            "This browser can't write to it. Its home folder, cache and temporary files are in memory, and are gone when it closes."
        ),
        dumps = row("Crash dumps", "good", "Off.", "A crash leaves no copy of memory behind."),
        search = row("Search site", "", &format!("{}.", esc(site)), "Change it in the menu."),
    );
    shell(NAME, &body)
}

/// Shown instead of a page that couldn't be opened.
pub fn problem(title: &str, url: &str, why: &str, advice: &str) -> String {
    let body = format!(
        r#"<h1>{t}</h1>
<p class="url">{u}</p>
<p class="lead">{w}</p>
<p>{advice}</p>"#,
        t = esc(title),
        u = esc(url),
        w = esc(why),
    );
    shell(title, &body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use phosphor_search::wire::Job;

    fn setup() -> Setup {
        Setup {
            job: Job::Window { open: None },
            engine: "startpage".into(),
            searxng_port: 8888,
            link: false,
            sound: false,
            swap: Swap::Blocked,
            proxy: None,
            no_proxy: vec![],
        }
    }

    #[test]
    fn the_start_page_says_how_things_really_stand() {
        let p = start(&setup());
        assert!(p.contains("Blocked.") && p.contains("May not use this.") && p.contains("Startpage") && !p.contains(" warn\""));
        let p = start(&Setup { swap: Swap::Open { why: "a <b>reason</b>".into() }, link: true, sound: true, ..setup() });
        assert!(
            p.contains("Not blocked.")
                && p.contains("a &lt;b&gt;reason&lt;/b&gt;")
                && p.contains("May search with this.")
                && p.matches(" warn\"").count() == 3
        );
    }

    #[test]
    fn a_page_address_cant_bring_its_own_html() {
        let p = problem("Can't open", "https://a.example/<script>alert(1)</script>", "x\"y", "z");
        assert!(!p.contains("<script>") && p.contains("&lt;script&gt;") && p.contains("x&quot;y"));
        // And even if it could, the page allows no script.
        assert!(p.contains("default-src 'none'"));
    }
}
