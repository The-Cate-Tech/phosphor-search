# Phosphor Search: Licensing

Phosphor Search is GPL-3.0-or-later. Copyright (C) 2026 Dennis Walter Godowsky.

| What | Licence | How it's used |
|---|---|---|
| WebKitGTK 6.0 | LGPL-2.1-or-later and BSD-2-Clause (parts under other compatible licences) | The system's library, linked dynamically by the window. Never carried in this package |
| GTK 4, libadwaita | LGPL-2.1-or-later | The system's libraries, linked dynamically |
| bubblewrap | LGPL-2.0-or-later | Run as a separate program |
| systemd (`systemd-run`) | LGPL-2.1-or-later | Run as a separate program |
| Rust crates | MIT, Apache-2.0 and similar | Compiled in. The list is THIRD-PARTY.md, made by `build-aux/gen-third-party.sh`, which stops on a licence that isn't on its list |
| Inter (the font) | OFL-1.1 | The outlines of six letters in the icon |

## Names of others

"Firefox", "Tor Browser", "Mullvad Browser", "DuckDuckGo", "Startpage", "Brave", "Mojeek", "Google" and "SearXNG" are named only to say what they are. Nothing of theirs is in this repository: no logos, no code. The search sites are reached at their public addresses, as any browser reaches them.

The pictures in `docs/screenshots/` show Phosphor Search's own start page and a page made up for its tests. Nobody else's material is in them.

## A note on search sites' terms

A person searching in the window is an ordinary visitor. A search for Phosphor Local AI is a program asking. Some sites' terms don't allow that (Google's among them). Phosphor Search asks rarely, one question at a time, never answers a human check, and tries the sites that allow more first. Whoever switches the link on decides whether that is right for them.
