// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! Looks. "Phosphor Modern": Phosphor Mic's tokens, copied token for token (D9). The
//! browser has this one look; a look that could be changed would be one more thing to keep.

use gtk::gdk;

/// Phosphor MODERN tokens (phosphor/ui/theme.py, `_MODERN`). The whole set, used or not, so it stays a copy.
#[allow(dead_code)]
pub mod modern {
    pub const DEFAULT_BG: &str = "#111318"; // window
    pub const DEFAULT_FG: &str = "#e3e6ec";
    pub const PANEL_BG: &str = "#0d0f13"; // header bar
    pub const PANEL_FACE: &str = "#171a21"; // cards / rows
    pub const PANEL_EDGE: &str = "#262b35";
    pub const LABEL: &str = "#c4c9d4";
    pub const DIM: &str = "#737b8a";
    pub const SELECT_BG: &str = "#24314a";
    pub const BTN: &str = "#1b1f27";
    pub const INPUT_BG: &str = "#14171d";
    pub const STATUS_BG: &str = "#0b0d10";
    pub const GREEN: &str = "#4ade80";
    pub const AMBER: &str = "#f2b25c";
    pub const RED: &str = "#f26b6b";
    pub const FONT: &str = r#""Inter", "Noto Sans", "Cantarell", "DejaVu Sans", sans-serif"#;
}

/// Phosphor Modern as libadwaita colors. libadwaita 1.6+ reads CSS variables,
/// 1.5 reads `@define-color`. 1.5 never gets the variables, which it would warn about.
fn css() -> String {
    use modern::*;
    let pairs: [(&str, &str); 29] = [
        ("window_bg_color", DEFAULT_BG),
        ("window_fg_color", DEFAULT_FG),
        ("view_bg_color", DEFAULT_BG),
        ("view_fg_color", DEFAULT_FG),
        ("headerbar_bg_color", PANEL_BG),
        ("headerbar_fg_color", DEFAULT_FG),
        ("headerbar_border_color", PANEL_EDGE),
        ("headerbar_backdrop_color", PANEL_BG),
        ("headerbar_shade_color", "rgba(0,0,0,0.6)"),
        ("sidebar_bg_color", PANEL_BG),
        ("sidebar_fg_color", DEFAULT_FG),
        ("sidebar_backdrop_color", PANEL_BG),
        ("card_bg_color", PANEL_FACE),
        ("card_fg_color", DEFAULT_FG),
        ("card_shade_color", "rgba(0,0,0,0.5)"),
        ("popover_bg_color", PANEL_FACE),
        ("popover_fg_color", DEFAULT_FG),
        ("dialog_bg_color", PANEL_FACE),
        ("dialog_fg_color", DEFAULT_FG),
        ("accent_bg_color", "#1f6b3d"),
        ("accent_fg_color", "#ffffff"),
        ("accent_color", GREEN),
        ("success_color", GREEN),
        ("success_bg_color", "#1f6b3d"),
        ("warning_color", AMBER),
        ("warning_bg_color", "#7a5520"),
        ("error_color", RED),
        ("destructive_bg_color", "#a63a3a"),
        ("borders", PANEL_EDGE),
    ];
    let mut css = String::new();
    if adw::major_version() > 1 || adw::minor_version() >= 6 {
        css.push_str(":root {\n");
        for (k, v) in pairs {
            css.push_str(&format!("  --{}: {v};\n", k.replace('_', "-")));
        }
        css.push_str("}\n");
    }
    for (k, v) in pairs {
        css.push_str(&format!("@define-color {k} {v};\n"));
    }
    css.push_str(&format!(
        r#"
window, .background {{ font-family: {FONT}; }}
.dim-label {{ color: #8d95a5; opacity: 1; }}
button.flat:hover, menubutton > button:hover {{ background-color: {BTN}; }}
button.suggested-action {{ background-color: #1f6b3d; color: #ffffff; }}
switch:checked, check:checked, radio:checked {{ background-color: #1f6b3d; }}
tabbar tab:selected {{ background-color: {PANEL_FACE}; }}
entry.address {{ background-color: {INPUT_BG}; border-radius: 9px; min-height: 34px; }}
entry.address > progress > trough > progress {{ background-color: {GREEN}; border-radius: 0; min-height: 2px; }}
entry.address.plain image {{ color: {AMBER}; }}
button.forget {{ font-weight: 600; padding-left: 12px; padding-right: 12px; }}
button.forget:hover {{ color: {GREEN}; }}
.statusbar {{ background-color: {STATUS_BG}; border-top: 1px solid {PANEL_EDGE}; padding: 3px 10px; min-height: 22px; font-size: 0.82em; }}
.statusbar button {{ min-height: 0; padding: 1px 6px; font-weight: normal; }}
.dot {{ min-width: 8px; min-height: 8px; border-radius: 99px; background-color: {GREEN}; }}
.dot.open {{ background-color: {AMBER}; }}
.kept {{ color: {GREEN}; font-weight: 600; }}
.swap-open {{ color: {AMBER}; }}
.by-line {{ color: {DIM}; }}
.hover-link {{ color: {LABEL}; }}
.command {{ font-family: "JetBrains Mono", "Source Code Pro", "Noto Sans Mono", "DejaVu Sans Mono", monospace; color: {GREEN}; background-color: {STATUS_BG}; border: 1px solid {PANEL_EDGE}; border-radius: 9px; padding: 10px 12px; }}
searchbar > revealer > box {{ background-color: {PANEL_BG}; border-bottom: 1px solid {PANEL_EDGE}; }}
"#
    ));
    css
}

pub fn install() {
    adw::StyleManager::default().set_color_scheme(adw::ColorScheme::ForceDark);
    let provider = gtk::CssProvider::new();
    provider.load_from_string(&css());
    if let Some(display) = gdk::Display::default() {
        gtk::style_context_add_provider_for_display(&display, &provider, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
    }
}
