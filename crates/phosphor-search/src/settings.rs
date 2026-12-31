// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! The only file Phosphor Search keeps: four choices, none of them about what was
//! browsed (D14). It is written by the launcher, outside the box. The window can ask
//! for a change, and gets it only if the value is on the list here. A page that broke
//! into the window could at worst pick another search site or switch the sound on.

use crate::engines;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    /// Search site for the address bar.
    pub engine: String,
    /// Where a SearXNG on this PC listens. Phosphor Local AI's own default is 8888.
    pub searxng_port: u16,
    /// May Phosphor Local AI search and read through this? Off until a person types yes.
    pub link: bool,
    /// Sound needs a door out of the box, so it's off until asked for (D15).
    pub sound: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { engine: engines::DEFAULT.into(), searxng_port: 8888, link: false, sound: false }
    }
}

pub fn dir() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"));
    base.join("phosphor-search")
}

impl Settings {
    /// What can't be read or makes no sense becomes the default, one value at a time.
    pub fn parse(text: &str) -> Settings {
        let mut s: Settings = serde_json::from_str(text).unwrap_or_default();
        if engines::find(&s.engine).is_none() {
            s.engine = engines::DEFAULT.into();
        }
        if s.searxng_port == 0 {
            s.searxng_port = 8888;
        }
        s
    }

    pub fn load() -> Settings {
        std::fs::read_to_string(dir().join("settings.json")).map_or_else(|_| Settings::default(), |t| Settings::parse(&t))
    }

    pub fn save(&self) -> std::io::Result<()> {
        let d = dir();
        std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&d)?;
        let tmp = d.join(format!(".settings.{}.tmp", std::process::id()));
        let mut f = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&tmp)?;
        f.write_all(serde_json::to_string_pretty(self).unwrap_or_default().as_bytes())?;
        f.write_all(b"\n")?;
        f.sync_all()?;
        std::fs::rename(tmp, d.join("settings.json"))
    }

    /// A change the window asked for. Only these keys, only these values; `link` can be
    /// switched off from the window but never on (D13).
    pub fn apply(&mut self, key: &str, value: &Value) -> Result<(), String> {
        match (key, value) {
            ("engine", Value::String(id)) if engines::find(id).is_some() => self.engine = id.clone(),
            ("searxng_port", Value::Number(n)) => match n.as_u64() {
                Some(p @ 1..=65535) => self.searxng_port = p as u16,
                _ => return Err("not a port".into()),
            },
            ("sound", Value::Bool(b)) => self.sound = *b,
            ("link", Value::Bool(false)) => self.link = false,
            _ => return Err(format!("refused: {key}")),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_damaged_file_becomes_defaults() {
        assert_eq!(Settings::parse("not json"), Settings::default());
        let s = Settings::parse(r#"{"engine":"evil","searxng_port":0,"link":true,"more":"ignored"}"#);
        assert_eq!(s, Settings { link: true, ..Settings::default() });
        assert_eq!(Settings::parse(r#"{"engine":"startpage"}"#).engine, "startpage");
    }

    #[test]
    fn the_window_can_only_choose_from_the_list() {
        let mut s = Settings { link: true, ..Settings::default() };
        assert!(s.apply("engine", &json!("mojeek")).is_ok());
        assert!(s.apply("sound", &json!(true)).is_ok());
        assert!(s.apply("searxng_port", &json!(9001)).is_ok());
        assert_eq!((s.engine.as_str(), s.sound, s.searxng_port), ("mojeek", true, 9001));
        for (k, v) in [
            ("engine", json!("https://evil.example/?q={}")),
            ("engine", json!(1)),
            ("searxng_port", json!(0)),
            ("searxng_port", json!(70000)),
            ("searxng_port", json!("8888; reboot")),
            ("sound", json!("yes")),
            ("home", json!("/")),
        ] {
            assert!(s.apply(k, &v).is_err(), "{k} {v}");
        }
    }

    #[test]
    fn the_window_can_never_let_a_model_in() {
        let mut s = Settings::default();
        assert!(s.apply("link", &json!(true)).is_err());
        assert!(!s.link);
        s.link = true;
        assert!(s.apply("link", &json!(false)).is_ok());
        assert!(!s.link);
    }
}
