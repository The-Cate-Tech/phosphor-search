# Phosphor Search: Architecture

Rust. GTK 4 and libadwaita for the window, WebKitGTK 6.0 as the web engine, bubblewrap for the box, systemd for the swap limit.

```
phosphor-search            /usr/bin       builds the box, keeps settings, answers Phosphor Local AI
  │  systemd-run --user --scope -p MemorySwapMax=0      (where it works)
  │    bwrap ...                                        (the box)
  │      phosphor-search-window   /usr/libexec   window + engine; checks the box, then starts
  │        WebKitNetworkProcess
  │        bwrap ... WebKitWebProcess                   (the engine's own sandbox, one per site)
  └─ phosphor-search-notice       /usr/libexec   "the engine is missing", shown outside the box
```

## The parts

| Crate | Program | Links | Job |
|---|---|---|---|
| `phosphor-search` | `phosphor-search` | libc only | `boxed` (the box and its checks), `settings`, `connector` (tools for a model), `guard` (the fence), `engines`, `text`, `wire`, `selftest` |
| `phosphor-search-window` | `phosphor-search-window` | GTK 4, libadwaita, WebKitGTK | `window` (the browser), `job` (search and read without a window), `web` (engine settings), `pages`, `theme`, `control` |
| `phosphor-search-notice` | `phosphor-search-notice` | GTK 4, libadwaita | one message |

## How they talk (`wire.rs`)

- Launcher to engine: one line of JSON on standard input, the `Setup` with its `Job` (window, search, read). Then the pipe closes.
- Engine to launcher: lines on standard output that start with a record separator: a setting to change, a job's answer, forget, restart. Every other line is dropped unread. The engine takes its standard output for itself and points descriptor 1 at nothing, so no library can print into it.
- Nothing else leaves the box.

## The box (`boxed::plan`)

| In the box | How |
|---|---|
| /usr, /etc | read-only |
| /bin, /lib, /lib64, /sbin | links into /usr, as on the PC |
| /proc, /dev | new and minimal |
| /sys | five empty folders the engine's sandbox insists on, and the processor count |
| /etc/machine-id | empty |
| home, /tmp, /var/tmp, /run | empty, in memory |
| the Wayland socket | read-only bind |
| the PulseAudio socket | only with sound on |
| where resolv.conf really is | when that is under /run |
| the font cache | read-only |
| environment | cleared, then a short list |

New process, IPC and host-name namespaces. The network is shared: it's a browser. The box dies with the launcher.

## Forget now

The window sends `forget`. The launcher kills the box and starts a new one. Nothing inside gets a say.

## A job for Phosphor Local AI

`phosphor-search call search '{...}'` → `connector` checks the link and the arguments → for each site in turn: a box, an engine with a view that is never shown, the page, `extract.js` in its own script world, the answer on the wire, the box killed → the answer, made plain and cut, as one line of JSON.

## Paths

| What | Where |
|---|---|
| Settings | `~/.config/phosphor-search/settings.json` |
| Tools file for Phosphor Local AI | `/usr/share/phosphor/tools/phosphor-search.json` |
| Guide for CH7 MANUAL | `/usr/share/phosphor/guides/phosphor-search.md` |
| Data, journal, cache, bus socket | none |
