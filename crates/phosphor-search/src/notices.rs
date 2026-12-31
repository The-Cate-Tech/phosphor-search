// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! Words that more than one program shows, kept in one place so they stay the same.

pub const HELP: &str = "\
Phosphor Search: a browser that forgets. Nothing is kept outside memory.

  phosphor-search [ADDRESS OR WORDS]   open the browser
  phosphor-search status               what is on, what is off
  phosphor-search engine [NAME]        show the search sites, or choose one
  phosphor-search sound [on|off]       sound is off until you switch it on
  phosphor-search link [on|off]        may Phosphor Local AI search with it?
  phosphor-search --selftest           is the box closed on this PC? Only looks
  phosphor-search --debug [ADDRESS]    show what the engine prints (it can name sites)
  phosphor-search --version

For programs that run local models (see docs/CONNECTOR.md):
  phosphor-search --tool-schema
  phosphor-search call search '{\"query\": \"...\"}'
  phosphor-search call read '{\"url\": \"https://...\"}'
";

pub const ROOT: &str = "Phosphor Search doesn't run as root, and doesn't need to. Start it as yourself.";

pub const NO_DESKTOP: &str = "Phosphor Search needs a Wayland desktop session (GNOME or KDE on Rocky 10 are), and didn't find one here.";

pub const NO_BWRAP: &str = "bubblewrap is missing, and Phosphor Search builds its box with it:\n\n  sudo dnf install bubblewrap";

pub const AI_TITLE: &str = "Letting Phosphor Local AI search with Phosphor Search";

pub const AI_LINK: [&str; 5] = [
    "With this on, a model in Phosphor Local AI can run a web search and read a public web page through this PC. It gets text back, nothing else. It can't open a window, click, type, sign in, download, or reach this PC or your home network.",
    "Models make mistakes. A model can search for the wrong thing, and it can be fooled by what a web page says.",
    "Every search goes to a search site (Startpage, Brave Search, DuckDuckGo, then Google, in that order) and every page to its own site. They see the words and your network address, as they would if you searched yourself.",
    "Each search runs in its own box that is gone when the answer is back. Nothing about it is kept on this PC.",
    "The how-to is in Phosphor Local AI, on CH7 MANUAL. Switch this off again with: phosphor-search link off",
];

/// How to get the web engine, for this family of Linux.
pub fn engine_steps(os_release: &str) -> (&'static str, Vec<&'static str>) {
    let like = os_release
        .lines()
        .filter_map(|l| l.strip_prefix("ID_LIKE=").or_else(|| l.strip_prefix("ID=")))
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase();
    if like.contains("rhel") || like.contains("centos") || like.contains("rocky") || like.contains("almalinux") {
        (
            "Phosphor Search shows web pages with the WebKitGTK engine. Rocky and RHEL 10 don't carry it themselves. It comes from EPEL, the Fedora project's extra packages for Enterprise Linux, which also brings its security updates.",
            vec!["sudo dnf install epel-release", "sudo dnf install webkitgtk6.0"],
        )
    } else if like.contains("fedora") {
        ("Phosphor Search shows web pages with the WebKitGTK engine, and it isn't installed.", vec!["sudo dnf install webkitgtk6.0"])
    } else if like.contains("debian") || like.contains("ubuntu") {
        ("Phosphor Search shows web pages with the WebKitGTK engine, and it isn't installed.", vec!["sudo apt install libwebkitgtk-6.0-4"])
    } else if like.contains("arch") {
        ("Phosphor Search shows web pages with the WebKitGTK engine, and it isn't installed.", vec!["sudo pacman -S webkitgtk-6.0"])
    } else {
        ("Phosphor Search shows web pages with the WebKitGTK engine (version 6.0, for GTK 4), and it isn't installed. Install it with your system's software manager.", vec![])
    }
}

pub fn engine_missing_text() -> String {
    let os = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
    let (why, steps) = engine_steps(&os);
    let mut t = format!("{why}\n");
    for s in steps {
        t.push_str(&format!("\n  {s}"));
    }
    t.push_str("\n\nThen start Phosphor Search again.");
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_family_gets_its_own_steps() {
        let rocky = "NAME=\"Rocky Linux\"\nID=\"rocky\"\nID_LIKE=\"rhel centos fedora\"\n";
        assert_eq!(engine_steps(rocky).1, ["sudo dnf install epel-release", "sudo dnf install webkitgtk6.0"]);
        assert_eq!(engine_steps("ID=fedora\n").1, ["sudo dnf install webkitgtk6.0"]);
        assert_eq!(engine_steps("ID=ubuntu\nID_LIKE=debian\n").1.len(), 1);
        assert!(engine_steps("ID=void\n").1.is_empty());
    }
}
