// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! The one line out of the box: messages to the launcher.

use phosphor_search::wire::Msg;
use std::cell::RefCell;
use std::fs::File;
use std::io::Write;
use std::os::fd::FromRawFd;

pub struct Control {
    out: RefCell<Option<File>>,
}

impl Control {
    /// Takes standard output for itself and points descriptor 1 at nothing, so that no
    /// library and no child process can print into the line, or anywhere else.
    pub fn take() -> Control {
        let out = unsafe {
            let own = libc::fcntl(1, libc::F_DUPFD_CLOEXEC, 10);
            let null = libc::open(c"/dev/null".as_ptr(), libc::O_WRONLY | libc::O_CLOEXEC);
            if null >= 0 {
                libc::dup2(null, 1);
                libc::close(null);
            }
            (own >= 0).then(|| File::from_raw_fd(own))
        };
        Control { out: RefCell::new(out) }
    }

    /// Each message is one line that starts with a record separator. The launcher drops every other line unread.
    pub fn send(&self, m: &Msg) {
        if let (Some(f), Ok(line)) = (self.out.borrow_mut().as_mut(), serde_json::to_string(m)) {
            let _ = f.write_all(format!("\u{1e}{line}\n").as_bytes()).and_then(|()| f.flush());
        }
    }
}
