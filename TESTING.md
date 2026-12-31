# Phosphor Search: Testing

## 0.1.0, tested on 2026-12-31 by Claude

Dennis installed 0.1.0 on his workstation (Rocky Linux 10.3) on 2026-12-31 and reported that it works and that he changed the search site. He hasn't reported on the list at the end of this file, so everything under "Not tested" still stands.

### In a Rocky Linux 10.3 container

WebKitGTK 2.54.5 from EPEL, GTK 4.16.7, libadwaita 1.6.10, bubblewrap 0.10.0. As an ordinary user, in a desktop session without a screen (mutter 49.4, headless).

| What | How it went |
|---|---|
| Unit tests (36), clippy with warnings as errors, rustfmt | pass |
| `phosphor-search --selftest \| head -2` (a reader that goes away) | ends quietly; an earlier build panicked here |
| `--selftest`, also with networking removed (`unshare -rn`) | pass: a box opens, nothing on disk can be written from inside, no core dumps |
| `rpmbuild -ta` from the vendored tarball, offline, with its own tests and self-test | builds |
| `tests/proof.sh`, 16 checks, from the built programs and from the installed RPM in a fresh container | all pass |
| The RPM in a fresh container with EPEL on | the engine comes along as a recommended package |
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

The Rocky 10.3 cloud image under QEMU, with no hardware acceleration (slow). SELinux enforcing, systemd 257, the newer cgroup layout, a 512 MB swap file on disk. As an ordinary user over SSH.

| What | How it went |
|---|---|
| Installing the RPM with only BaseOS, AppStream and extras switched on | installs; `rpm -V` clean |
| Starting it without the engine | says what is missing, with the two lines to type; `call` answers with the same reason |
| `--selftest` | passes, with "the box is kept out of swap (checked: the kernel's swap limit for it is 0)" |
| With EPEL on | WebKitGTK 2.54.5 installs; in the container, it also came along by itself as a recommended package |
| One whole sitting from the installed RPM, under SELinux, in a systemd scope | the made-up page loaded and its script ran; the launcher printed nothing; no process was left; nothing of the user's changed on disk; the status bar showed no swap warning |
| SELinux denials during all of it | none |
| The rest of `tests/proof.sh` | **not run**: the test's desktop (mutter, drawing on an emulated processor) crashed after the first sitting, twice. That is the test machine, not Phosphor Search, but it means the second sitting, Forget now, the menu and the jobs for a model were only tested in the container |

Found here and fixed: the check of the swap limit read the kernel's value before systemd had written it, and so said "not blocked" on a system where it was. It now waits for it (D11). The container couldn't show this: it has no systemd session.

The RPM that was tested is `phosphor-search-0.1.0-1.el10.x86_64.rpm`, SHA-256 `e59e3a2577a38bae3e56cd5dd31ad07109267b05c29fcc237d71461ba8357fb0`, built from the commit before this file was completed.

### In the software managers, on Rocky Linux 10.3 (added later on 2026-12-31)

The suite's rule (SOFTWARE-MANAGERS.md in The-Cate-Tech/phosphor-packages) asks for this before a release. A fresh container, as above, with GNOME Software 47.5, KDE Discover 6.7.5 (EPEL), PackageKit 1.2.8 and AppStream 1.0.2. The windows ran on a virtual display and pictures of them were looked at; nobody clicked in them.

The repository was a test copy: made with the Phosphor repository's own tool (its audit, signing, catalogue and index), holding this package only, signed with a throwaway key, served from the test machine. The two store pictures were served from there too, because this repo wasn't public yet. The scripts are in `tests/store/` of phosphor-packages.

| What | How it went |
|---|---|
| What `phosphor-packages add` will say about the package | nothing to fix except the two pictures, which don't open until this repo is public |
| PackageKit after a refresh (`pkcon search name phosphor`) | "Available phosphor-search-0.1.0-1.el10.x86_64 (phosphor)"; the catalogue and the icon arrive in /var/cache/swcatalog |
| GNOME Software, search for "phosphor" | found, with its own icon and summary |
| GNOME Software, the app's page | icon, name, developer, both pictures, source "phosphor", Install |
| KDE Discover, search for "phosphor" | found, with its own icon and summary |
| KDE Discover, the app's page | icon, version 0.1.0-1.el10, licence, both pictures. Its button reads "Install from Rocky Linux", which is Discover's name for any dnf repository |
| Installing through PackageKit (`pkcon install`), index and package signature checks on | installs; the engine comes along from EPEL; `rpm -V` clean; `--selftest` passes as an ordinary user |
| GNOME Software, Installed | lists it with its icon |

### On Fedora 45 (a container, 2026-12-31)

The same RPM, built on and for RHEL 10. A `fedora:45` container: no systemd, no login session, no screen. GTK 4.24.2, libadwaita 1.10.0, WebKitGTK 2.54.5 (Fedora's own), bubblewrap 0.13.1, glibc 2.44, mutter 51.2. The same test copy of the repository.

| What | How it went |
|---|---|
| `dnf install phosphor-search` (dnf5), signature checks on | installs; Fedora's `webkitgtk6.0` comes along as a recommended package; `rpm -V` clean |
| Installed without the engine (weak dependencies off) | `--selftest` says what is missing and gives Fedora's one line, `sudo dnf install webkitgtk6.0`, not the EPEL lines |
| `--selftest` with the engine | passes; no swap on a disk there, so nothing to block |
| `tests/proof.sh`, 16 checks, as an ordinary user | all pass; the swap check is skipped, as in every container |
| GNOME Software 51.1 (it uses its dnf5 plugin, not PackageKit) | found by "phosphor" with its icon; the page with both pictures; shown as installed |
| KDE Discover 6.8.4 | the app's page with icon, version and pictures |
| PackageKit 1.4.1 with its dnf5 backend | lists the package as installed from "phosphor" |

This is one run in a container. It says the RHEL 10 build starts and holds its promises with Fedora 45's libraries. It doesn't replace a Fedora desktop, and it says nothing about Fedora 44, 46 or the Atomic desktops.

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
- Swap blocking was seen working (the kernel's limit, and a sitting without the warning), but no memory pressure was made to see that nothing reaches the swap file.
- RHEL, AlmaLinux, Debian, Arch. Fedora only in a container (above): no real Fedora desktop, no swap blocking there, no Atomic desktop.
- The software managers on a real desktop, with a person clicking Install and Open. The live Phosphor repository with its real key. The store pictures at their real addresses. An update from one version to the next (there is only one version). Cockpit and COSMIC Store.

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
