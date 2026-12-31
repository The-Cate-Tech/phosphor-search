// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! The fence around what Phosphor Local AI may read (D16). A model may ask for public web
//! pages. It may not use this PC as a way into the PC itself, the home network, a VPN or
//! a tailnet: a web page could talk a model into asking for `http://192.168.1.1/`.
//!
//! A person in the window is not fenced in. Their own router and their own SearXNG are
//! theirs to open.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

pub const REFUSED_PRIVATE: &str =
    "Phosphor Search doesn't read addresses on this PC or on the user's own network for a model. Only public web pages.";
pub const REFUSED_SCHEME: &str = "Only http and https addresses can be read.";

fn v4_private(a: Ipv4Addr) -> bool {
    let o = a.octets();
    a.is_loopback()
        || a.is_private()
        || a.is_link_local()
        || a.is_unspecified()
        || a.is_broadcast()
        || a.is_multicast()
        || o[0] == 0
        // 100.64.0.0/10: carrier NAT, and where Tailscale puts its devices.
        || (o[0] == 100 && (o[1] & 0xc0) == 64)
        // 192.0.0.0/24 protocol assignments, 198.18.0.0/15 benchmarking, 240.0.0.0/4 reserved.
        || (o[0] == 192 && o[1] == 0 && o[2] == 0)
        || (o[0] == 198 && (o[1] & 0xfe) == 18)
        || o[0] >= 240
}

fn v6_private(a: Ipv6Addr) -> bool {
    let s = a.segments();
    if let Some(v4) = a.to_ipv4_mapped() {
        return v4_private(v4);
    }
    // 64:ff9b::/96 carries an IPv4 address through NAT64.
    if s[0] == 0x64 && s[1] == 0xff9b && s[2..6] == [0, 0, 0, 0] {
        return v4_private(Ipv4Addr::new((s[6] >> 8) as u8, s[6] as u8, (s[7] >> 8) as u8, s[7] as u8));
    }
    a.is_loopback()
        || a.is_unspecified()
        || a.is_multicast()
        // fc00::/7 unique local, fe80::/10 link local.
        || (s[0] & 0xfe00) == 0xfc00
        || (s[0] & 0xffc0) == 0xfe80
        // ::a.b.c.d, the old IPv4-compatible form.
        || (s[..6] == [0, 0, 0, 0, 0, 0] && (s[6] != 0 || s[7] > 1))
}

/// Is this an address a model has no business with?
pub fn private(a: IpAddr) -> bool {
    match a {
        IpAddr::V4(a) => v4_private(a),
        IpAddr::V6(a) => v6_private(a),
    }
}

/// Names that never leave the PC or the home network, whatever they resolve to.
pub fn private_name(host: &str) -> bool {
    let h = host.trim_end_matches('.').to_ascii_lowercase();
    h == "localhost"
        || h.ends_with(".localhost")
        || h.ends_with(".local")
        || h.ends_with(".lan")
        || h.ends_with(".home")
        || h.ends_with(".internal")
        || h.ends_with(".home.arpa")
        || h.ends_with(".ts.net")
        || !h.contains('.')
}

/// The host of a web address: no name and password, no port, no brackets.
/// None when the address has a name and password in it, or no host at all.
pub fn host_of(url: &str) -> Option<String> {
    let rest = url.trim().split_once("://")?.1;
    let authority = rest.split(['/', '?', '#', '\\']).next()?;
    if authority.contains('@') || authority.is_empty() {
        return None;
    }
    let host = if let Some(v6) = authority.strip_prefix('[') {
        v6.split(']').next()?
    } else {
        match authority.rsplit_once(':') {
            Some((h, p)) if p.chars().all(|c| c.is_ascii_digit()) => h,
            _ => authority,
        }
    };
    (!host.is_empty()).then(|| host.to_ascii_lowercase())
}

/// What can be told without asking the network: an address written as a number, or a
/// name that only means something at home. The engine asks again once names are resolved.
pub fn plainly_private(host: &str) -> bool {
    host.parse::<IpAddr>().map_or_else(|_| private_name(host), private)
}

pub fn web_scheme(url: &str) -> bool {
    let l = url.trim_start().to_ascii_lowercase();
    l.starts_with("http://") || l.starts_with("https://")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_pc_and_the_home_network_are_off_limits() {
        for a in [
            "127.0.0.1",
            "127.9.9.9",
            "10.0.0.5",
            "172.16.0.1",
            "172.31.255.255",
            "192.168.1.1",
            "169.254.169.254",
            "0.0.0.0",
            "100.64.0.1",
            "100.100.100.100",
            "100.127.255.255",
            "255.255.255.255",
            "224.0.0.1",
            "198.18.0.1",
            "240.0.0.1",
            "::1",
            "::",
            "fe80::1",
            "fd7a:115c:a1e0::1",
            "fc00::1",
            "::ffff:192.168.1.1",
            "::ffff:127.0.0.1",
            "64:ff9b::7f00:1",
            "64:ff9b::c0a8:101",
            "::192.168.1.1",
            "ff02::1",
        ] {
            assert!(private(a.parse().unwrap()), "{a} must be refused");
        }
    }

    #[test]
    fn the_public_internet_is_not() {
        for a in [
            "1.1.1.1",
            "8.8.8.8",
            "93.184.216.34",
            "172.32.0.1",
            "100.63.255.255",
            "100.128.0.1",
            "198.20.0.1",
            "2606:4700:4700::1111",
            "::ffff:8.8.8.8",
            "64:ff9b::808:808",
        ] {
            assert!(!private(a.parse().unwrap()), "{a} must be allowed");
        }
    }

    #[test]
    fn names_of_the_home_network() {
        for n in
            ["localhost", "LOCALHOST.", "printer.local", "nas.lan", "router.home", "petra.tail1234.ts.net", "db.internal", "intranet", "x.home.arpa"]
        {
            assert!(private_name(n), "{n}");
        }
        for n in ["rockylinux.org", "localhost.example.com", "local.example", "lan.party.io"] {
            assert!(!private_name(n), "{n}");
        }
    }

    #[test]
    fn the_host_of_an_address() {
        assert_eq!(host_of("https://Example.com:8443/a?b#c").as_deref(), Some("example.com"));
        assert_eq!(host_of("http://[::1]:80/").as_deref(), Some("::1"));
        assert_eq!(host_of("http://192.168.1.1").as_deref(), Some("192.168.1.1"));
        assert_eq!(host_of("https://a.example\\@evil.example/").as_deref(), Some("a.example"));
        for bad in ["https://user:pw@a.example/", "https://a.example@192.168.1.1/", "https:///x", "a.example"] {
            assert_eq!(host_of(bad), None, "{bad}");
        }
        assert!(plainly_private("192.168.1.1") && plainly_private("::1") && plainly_private("nas.local") && plainly_private("router"));
        assert!(!plainly_private("rockylinux.org") && !plainly_private("1.1.1.1"));
    }

    #[test]
    fn only_the_web() {
        assert!(web_scheme("https://a.example") && web_scheme(" HTTP://a.example"));
        for u in ["file:///etc/passwd", "javascript:alert(1)", "data:text/html,x", "about:blank", "ftp://a", "a.example"] {
            assert!(!web_scheme(u), "{u}");
        }
    }
}
