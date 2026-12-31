// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! The engine's settings, in one place: one session that only exists in memory, and what
//! a page may and may not do. Used by the window and by jobs for Phosphor Local AI.

use phosphor_search::wire::Setup;
use webkit::prelude::*;

/// A session that keeps cookies, cache and site storage in memory only. The box would
/// stop a write anyway; this way the engine doesn't even try.
pub fn session(setup: &Setup) -> webkit::NetworkSession {
    let s = webkit::NetworkSession::new_ephemeral();
    // Cookies only from the site in the address bar, and WebKit's tracking prevention on.
    s.set_itp_enabled(true);
    if let Some(c) = s.cookie_manager() {
        c.set_accept_policy(webkit::CookieAcceptPolicy::NoThirdParty);
    }
    // A bad certificate is an error. There is no "open anyway" (D21).
    s.set_tls_errors_policy(webkit::TLSErrorsPolicy::Fail);
    match &setup.proxy {
        Some(p) => {
            let no: Vec<&str> = setup.no_proxy.iter().map(String::as_str).collect();
            let settings = webkit::NetworkProxySettings::new(Some(p.as_str()), &no);
            s.set_proxy_settings(webkit::NetworkProxyMode::Custom, Some(&settings));
        }
        // Not "the desktop's default": there is no desktop in the box to ask.
        None => s.set_proxy_settings(webkit::NetworkProxyMode::NoProxy, None),
    }
    // No downloads (D20). Whatever starts one is stopped before the first byte is kept.
    s.connect_download_started(|_, d| d.cancel());
    s
}

/// `plain` is for jobs without a window: no pictures, no sound, no video. They only read.
pub fn settings(plain: bool) -> webkit::Settings {
    let s = webkit::Settings::new();
    // No graphics card (D19): nothing of it for a site to read, and no shader cache.
    s.set_hardware_acceleration_policy(webkit::HardwareAccelerationPolicy::Never);
    s.set_enable_webgl(false);
    // No camera, microphone or screen, no peer-to-peer connections that could show the
    // address behind a VPN, no protected-media module.
    s.set_enable_media_stream(false);
    s.set_enable_webrtc(false);
    s.set_enable_encrypted_media(false);
    s.set_enable_mock_capture_devices(false);
    // Nothing is fetched or reported that the person didn't ask for.
    s.set_enable_dns_prefetching(false);
    s.set_javascript_can_open_windows_automatically(false);
    s.set_javascript_can_access_clipboard(false);
    s.set_media_playback_requires_user_gesture(true);
    s.set_enable_developer_extras(false);
    s.set_enable_write_console_messages_to_stdout(false);
    s.set_enable_back_forward_navigation_gestures(!plain);
    if plain {
        s.set_auto_load_images(false);
        s.set_enable_media(false);
    }
    s
}

pub fn view(session: &webkit::NetworkSession, settings: &webkit::Settings, related: Option<&webkit::WebView>) -> webkit::WebView {
    let b = webkit::WebView::builder().settings(settings);
    let v = match related {
        // A window a page opened shares that page's process and session, as WebKit requires.
        Some(r) => b.related_view(r).build(),
        None => b.network_session(session).build(),
    };
    // Every request for the camera, microphone, place, notifications or the clipboard: no.
    v.connect_permission_request(|_, request| {
        request.deny();
        true
    });
    // Nothing is printed: a printer or a "print to file" would both be ways out of the box.
    v.connect_print(|_, _| true);
    v
}

/// The scheme of an address, lower case.
pub fn scheme(uri: &str) -> String {
    uri.split_once(':').map_or("", |(s, _)| s).trim().to_ascii_lowercase()
}

/// What a page in this browser may be loaded from.
pub fn allowed_scheme(uri: &str) -> bool {
    matches!(scheme(uri).as_str(), "http" | "https" | "about" | "blob" | "data")
}
