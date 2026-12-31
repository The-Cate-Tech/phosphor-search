# Phosphor Search: Testing

## 0.1.0, tested on 2026-12-31 by Claude

Dennis has not tested it. Nobody has used it on a real desktop.

### In a Rocky Linux 10.3 container

WebKitGTK 2.54.5 from EPEL, GTK 4.16.7, libadwaita 1.6.10, bubblewrap 0.10.0. As an ordinary user, in a desktop session without a screen (mutter 49.4, headless).

| What | How it went |
|---|---|
| Unit tests (36), clippy with warnings as errors, rustfmt | pass |
| `--selftest`, also with networking removed (`unshare -rn`) | pass: a box opens, nothing on disk can be written from inside, no core dumps |
| `rpmbuild -ta` from the vendored tarball, offline, with its own tests and self-test | builds |
| `tests/proof.sh`, 15 checks, from the built programs and from the installed RPM | all pass |
| A sitting on a made-up site that sets a cookie, site storage, a database and a cache, then a search for anything changed on any disk | nothing changed |
| A second sitting on the same site | it sees no cookie and no storage from the first |
| Forget now (chosen by the test, not clicked) | the box is ended, an empty browser opens |
| Menu entries chosen by the test: search site, find, new tab, the Local AI window, About, sound | the window stays up; pictures looked at |
| The search site chosen in the window | saved by the launcher; the file holds four values |
| What the launcher prints during a sitting | nothing |
| Processes left after the window closes, and after a job | none |
| The engine started outside the box | refuses |
| The engine's own sandbox inside the box | present: each page's process runs under a second bubblewrap |
| `call read` on real sites (example.com, rockylinux.org) | text comes back, cut at the limit |
| `call read` on 127.0.0.1, 192.168.1.1, a download | refused, with the reason |
| `call search` on a stand-in for a SearXNG of one's own | three results; a `javascript:` link dropped; text hidden from people not handed on |
| `call search` on the real sites, from a data centre's address | Startpage, DuckDuckGo and Google answered with results. Brave Search asked for a human check, which was recognised and reported. Mojeek couldn't be reached from the test network |
| With the link off | refused |
| The store audit (`phosphor-packages audit`) | passes except the two pictures, which don't exist online until the repo is public |

The real searches went through the test network's proxy. That path is the same code as a proxy from `https_proxy`.

### In a Rocky Linux 10.3 virtual machine

VM-RESULTS

## Not tested

- **Any real desktop or hardware.** GNOME or KDE on a real screen, NVIDIA, a HiDPI or fractionally scaled screen, touch.
- **A person using it.** No button was clicked and no key pressed: typing an address, tabs, back and forward, find, zoom, the right-click menu, Ctrl+click, the dialogs' buttons, closing the window. The tests choose menu entries from inside the program.
- Sound, and video with or without it.
- The sound switch's restart, and switching the link off from the window.
- A real SearXNG. A real model in Phosphor Local AI using the tools, and Phosphor Local AI's own list of apps showing Phosphor Search.
- The small window that says the engine is missing (only its text, in the terminal).
- A site with a bad certificate, a site that can't be found (the test network answers for every name), a page that crashes.
- Being started by another program with a web link, and as the default browser.
- Long sittings, many tabs, how much memory it takes.
- Input methods for other scripts. Screen readers are known not to work (D25).
- Hibernation (known to write memory to disk).
- Fedora, RHEL, AlmaLinux, Debian, Arch. GNOME Software and KDE Discover showing the listing.

## On a real PC, by a person

1. `phosphor-search --selftest`. Does it say the box is kept out of swap, "checked"?
2. Open it from the app grid. Does the icon match, and does the window say "Nothing is kept" at the bottom left?
3. Type an address, then some words. Open a link in a new tab with Ctrl+click. Go back and forward.
4. Sign in somewhere, close the browser, open it again: are you signed out?
5. **Forget now**: is everything gone at once?
6. Try to download a file. It should refuse.
7. Play a video. Then switch sound on in the menu (it restarts) and play it again.
8. `phosphor-search link on`, then in Phosphor Local AI: TOOLS, Phosphor apps on this PC. Ask a model to search for something with `browser_search`.
9. On KDE: the same, plus what the clipboard manager keeps.

## How to run the tests

```bash
make test
make selftest
make proof
```

`make proof` needs bubblewrap, mutter, the engine and an ordinary user. It rewrites that user's `~/.config/phosphor-search/settings.json` and puts it back.
