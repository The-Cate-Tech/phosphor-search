// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! The search sites, and what the address bar makes of what's typed into it.

pub struct Engine {
    pub id: &'static str,
    pub name: &'static str,
    /// Where a search goes. `{}` is the words, percent-encoded.
    pub search: &'static str,
    /// The page a job for Phosphor Local AI reads instead, where a plainer one exists.
    pub plain: Option<&'static str>,
    /// One line for the menu and for `phosphor-search engine`.
    pub about: &'static str,
}

pub const SEARXNG: &str = "searxng";
pub const DEFAULT: &str = "duckduckgo";

/// `searxng` has no fixed address: see `searxng_base`.
pub const ENGINES: [Engine; 6] = [
    Engine { id: SEARXNG, name: "SearXNG on this PC", search: "/search?q={}", plain: None, about: "your own, if one runs on this PC" },
    Engine {
        id: "duckduckgo",
        name: "DuckDuckGo",
        search: "https://duckduckgo.com/?q={}",
        plain: Some("https://html.duckduckgo.com/html/?q={}"),
        about: "says it keeps no search history",
    },
    Engine {
        id: "startpage",
        name: "Startpage",
        search: "https://www.startpage.com/sp/search?query={}",
        plain: None,
        about: "Google's results, asked for you",
    },
    Engine { id: "brave", name: "Brave Search", search: "https://search.brave.com/search?q={}", plain: None, about: "its own index" },
    Engine { id: "mojeek", name: "Mojeek", search: "https://www.mojeek.com/search?q={}", plain: None, about: "its own index, no tracking" },
    Engine { id: "google", name: "Google", search: "https://www.google.com/search?q={}", plain: None, about: "sees the search and your address" },
];

/// The order a search for Phosphor Local AI tries them in, most private first (D17).
pub const AI_ORDER: [&str; 4] = ["startpage", "brave", "duckduckgo", "google"];

pub fn find(id: &str) -> Option<&'static Engine> {
    ENGINES.iter().find(|e| e.id == id)
}

pub fn searxng_base(port: u16) -> String {
    format!("http://127.0.0.1:{port}")
}

/// Percent-encoding for a query value: everything but letters, digits and `-._~`.
pub fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 3);
    for b in text.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => out.push(b as char),
            b' ' => out.push('+'),
            b => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// The address of a search. `plain` asks for the page that is easier to read by program.
pub fn search_url(engine: &str, words: &str, searxng_port: u16, plain: bool) -> String {
    let e = find(engine).unwrap_or_else(|| find(DEFAULT).unwrap());
    let q = encode(words.trim());
    if e.id == SEARXNG {
        return format!("{}{}", searxng_base(searxng_port), e.search.replace("{}", &q));
    }
    match (plain, e.plain) {
        (true, Some(p)) => p.replace("{}", &q),
        _ => e.search.replace("{}", &q),
    }
}

/// What the address bar opens.
#[derive(Debug, PartialEq)]
pub enum Typed {
    Nothing,
    Address(String),
    Search(String),
}

/// The host without brackets and without a port.
fn host_part(h: &str) -> &str {
    if let Some(rest) = h.strip_prefix('[') {
        return rest.split(']').next().unwrap_or(rest);
    }
    match h.rsplit_once(':') {
        Some((a, p)) if !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()) && !a.contains(':') => a,
        _ => h,
    }
}

/// A host on this PC or typed as a number gets http, since almost none of those has a
/// certificate. Everything else gets https, and never falls back to http by itself.
fn local(host: &str) -> bool {
    host.eq_ignore_ascii_case("localhost") || host.parse::<std::net::IpAddr>().is_ok()
}

fn looks_like_host(h: &str) -> bool {
    let host = host_part(h);
    if local(host) {
        return true;
    }
    let Some((_, tld)) = host.rsplit_once('.') else { return false };
    !host.starts_with('.')
        && host.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '.')
        && tld.chars().count() >= 2
        && tld.chars().all(char::is_alphabetic)
}

pub fn typed(input: &str) -> Typed {
    let t = input.trim();
    if t.is_empty() {
        return Typed::Nothing;
    }
    let lower = t.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return Typed::Address(t.to_string());
    }
    if t.contains(char::is_whitespace) {
        return Typed::Search(t.to_string());
    }
    let host = t.split(['/', '?', '#']).next().unwrap_or(t);
    if looks_like_host(host) {
        return Typed::Address(format!("{}://{t}", if local(host_part(host)) { "http" } else { "https" }));
    }
    Typed::Search(t.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_and_searches_are_told_apart() {
        assert_eq!(typed("rockylinux.org"), Typed::Address("https://rockylinux.org".into()));
        assert_eq!(typed(" https://a.example/x y "), Typed::Address("https://a.example/x y".into()));
        assert_eq!(typed("docs.rs/gtk4?search=x"), Typed::Address("https://docs.rs/gtk4?search=x".into()));
        assert_eq!(typed("localhost:8888"), Typed::Address("http://localhost:8888".into()));
        assert_eq!(typed("127.0.0.1:8096/web"), Typed::Address("http://127.0.0.1:8096/web".into()));
        assert_eq!(typed("[::1]:8080"), Typed::Address("http://[::1]:8080".into()));
        assert_eq!(typed("example.com:8443"), Typed::Address("https://example.com:8443".into()));
        for words in ["how do I scan", "what is 3.5", "rust", "file:///etc/passwd", "javascript:alert(1)", "a.b", "v1.2", "c++", "what?"] {
            assert_eq!(typed(words), Typed::Search(words.into()), "{words}");
        }
        // A name with a dot is tried as an address, as every browser does; the error page offers the search.
        assert_eq!(typed("node.js"), Typed::Address("https://node.js".into()));
        assert_eq!(typed("   "), Typed::Nothing);
    }

    #[test]
    fn a_search_becomes_an_address() {
        assert_eq!(search_url("startpage", " c++ & rust ", 8888, false), "https://www.startpage.com/sp/search?query=c%2B%2B+%26+rust");
        assert_eq!(search_url("duckduckgo", "a b", 8888, true), "https://html.duckduckgo.com/html/?q=a+b");
        assert_eq!(search_url("searxng", "a", 9000, true), "http://127.0.0.1:9000/search?q=a");
        assert_eq!(search_url("no-such", "ü", 1, false), "https://duckduckgo.com/?q=%C3%BC");
    }

    #[test]
    fn every_ai_engine_exists() {
        assert!(AI_ORDER.iter().all(|id| find(id).is_some()));
        assert!(find(DEFAULT).is_some());
    }
}
