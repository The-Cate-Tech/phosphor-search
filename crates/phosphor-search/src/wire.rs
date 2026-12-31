// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! What the two programs say to each other.
//!
//! The launcher writes one `Setup` line to the engine's standard input and closes it. A
//! search or an address goes this way and never on the command line, where every account
//! on the PC could read it in the process list. The engine answers with `Msg` lines on
//! file descriptor 3. Nothing else leaves the box.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The descriptor the engine writes its messages to.
pub const CONTROL_FD: i32 = 3;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "job", rename_all = "lowercase")]
pub enum Job {
    /// The browser, for a person.
    Window { open: Option<String> },
    /// One search for Phosphor Local AI, without a window. Answers and ends.
    Search { query: String, engine: String, limit: usize },
    /// One page as text for Phosphor Local AI, without a window. Answers and ends.
    Read { url: String, limit: usize },
    /// A picture of the window, for the store listing and the tests. Developers only
    /// (`--dev-shot`). `acts` are menu entries to choose first, as if clicked.
    Shot {
        open: Option<String>,
        width: i32,
        height: i32,
        #[serde(default)]
        acts: Vec<String>,
    },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum Swap {
    /// The PC has no swap, so there is nothing to block.
    None,
    /// The box runs where the kernel may not swap it out.
    Blocked,
    /// It could not be blocked, and why.
    Open { why: String },
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Setup {
    pub job: Job,
    /// Id of the search site for the address bar.
    pub engine: String,
    pub searxng_port: u16,
    /// May Phosphor Local AI use this? Shown, never changed, from inside the box.
    pub link: bool,
    pub sound: bool,
    pub swap: Swap,
    /// A proxy from the environment (`https_proxy`, `all_proxy`), if one is set.
    pub proxy: Option<String>,
    pub no_proxy: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "msg", rename_all = "lowercase")]
pub enum Msg {
    /// A setting the person changed. The launcher checks it against its own list.
    Set { key: String, value: Value },
    /// The answer to a search or read job.
    Result { value: Value },
    /// Forget now: end this box and start an empty one.
    Forget,
    /// The same, because a setting needs a fresh box (sound).
    Restart,
    /// The picture asked for with `Job::Shot`, as base64 PNG, and the text of the page in it.
    Shot { png: String, text: String },
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Base64, so a picture fits on one line.
pub fn b64(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (u32::from(c[0]) << 16) | (u32::from(*c.get(1).unwrap_or(&0)) << 8) | u32::from(*c.get(2).unwrap_or(&0));
        out.push(B64[(n >> 18) as usize & 63] as char);
        out.push(B64[(n >> 12) as usize & 63] as char);
        out.push(if c.len() > 1 { B64[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if c.len() > 2 { B64[n as usize & 63] as char } else { '=' });
    }
    out
}

pub fn unb64(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let (mut n, mut bits) = (0u32, 0);
    for b in text.bytes() {
        if b == b'=' {
            break;
        }
        let v = B64.iter().position(|x| *x == b)? as u32;
        n = (n << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((n >> bits) as u8);
            n &= (1 << bits) - 1;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_goes_there_and_back() {
        for data in [&b""[..], b"f", b"fo", b"foo", b"foob", b"\x00\xff\x10\x80\x7f"] {
            assert_eq!(unb64(&b64(data)).unwrap(), data);
        }
        assert_eq!(b64(b"foobar"), "Zm9vYmFy");
        assert_eq!(b64(b"fo"), "Zm8=");
        assert!(unb64("a b").is_none());
    }

    #[test]
    fn a_job_reads_back_as_written() {
        let j = Job::Search { query: "rocky linux".into(), engine: "startpage".into(), limit: 5 };
        let line = serde_json::to_string(&j).unwrap();
        assert!(line.contains(r#""job":"search""#), "{line}");
        assert_eq!(serde_json::from_str::<Job>(&line).unwrap(), j);
        let m: Msg = serde_json::from_str(r#"{"msg":"forget"}"#).unwrap();
        assert_eq!(m, Msg::Forget);
    }
}
