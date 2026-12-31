# Changelog

## 0.1.0 — 2026-12-31

First release, a beta. Not yet tried on real hardware.

- The browser: an address and search bar, tabs, back, forward, reload, find on the page, zoom.
- The box: the system read-only, the home folder, cache and temporary files in memory, the real home folder and other drives not there. Checked by the engine at every start.
- Forget now: ends the box from outside and opens an empty one.
- No swap for the box where systemd allows it (checked against the kernel's own limit), no core dumps.
- No bookmarks, history, saved passwords, downloads, uploads or printing.
- Sound off until switched on. No camera, microphone, location, notifications, WebRTC or WebGL.
- Search sites: SearXNG on this PC, DuckDuckGo, Startpage, Brave Search, Mojeek, Google.
- For Phosphor Local AI, after `phosphor-search link on`: `search` and `read`, each in a box of its own without a window. A fence keeps a model away from this PC and the home network. A site's "are you a person?" check is never answered for a model.
- `phosphor-search --selftest`, `status`, `engine`, `sound`, `link`.
- A small window that says how to get the web engine when it isn't installed.

Downloads: the RPM for RHEL, Rocky and AlmaLinux 10, and the source with vendored crates.
