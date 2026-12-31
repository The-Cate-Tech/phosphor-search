// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! Phosphor Search: a browser that forgets.
//!
//! Three programs (D12). This crate is the first, `phosphor-search`: it builds the box
//! (`boxed`), keeps the few settings there are (`settings`), and answers Phosphor Local AI
//! (`connector`). It links no GTK and no web engine. The window and the engine are
//! `phosphor-search-window`, which only ever runs inside the box.

pub mod boxed;
pub mod connector;
pub mod engines;
pub mod guard;
pub mod notices;
pub mod selftest;
pub mod settings;
pub mod text;
pub mod wire;

pub const APP_ID: &str = "io.github.the_cate_tech.PhosphorSearch";
pub const NAME: &str = "Phosphor Search";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const BY: &str = "By Dennis Godowsky, a.k.a. Cate-Tech";
pub const HOME_PAGE: &str = "https://github.com/The-Cate-Tech/phosphor-search";

/// One line of JSON for whoever called: `{"ok":true,"result":...}`.
pub fn ok(v: serde_json::Value) -> serde_json::Value {
    serde_json::json!({ "ok": true, "result": v })
}

/// One line of JSON for whoever called: `{"ok":false,"error":"..."}`.
pub fn err(e: impl Into<String>) -> serde_json::Value {
    serde_json::json!({ "ok": false, "error": e.into() })
}
