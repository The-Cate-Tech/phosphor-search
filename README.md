# Phosphor Search

A web browser that forgets. Part of the Phosphor suite.

**Status: 0.1.0, a beta.** Built and tested in containers and a virtual machine. Nobody has used it on a real desktop yet: see [TESTING.md](TESTING.md).

![The start page](docs/screenshots/start.png)

## The end goal

A browser you can open, use and close, and nothing of it is left on the PC: no history, no cookies, no cache, no downloads, nothing in the swap space and nothing in a crash dump. Simple enough that there is nothing to configure and nothing to clean up afterwards.

## What it does

- **Keeps nothing.** There are no bookmarks, no history, no saved passwords, no autofill, no downloads and no extensions. The code for them was never written, so there is nothing to switch off.
- **Can't write to your disk.** It runs in a box (bubblewrap) in which the system is read-only and its home folder, cache and temporary files are in memory. Your real home folder, your other drives, the session bus and your keys are not in the box at all.
- **Forget now.** One button ends the box from outside and opens an empty one.
- **Keeps memory off the disk too.** The box is kept out of swap where systemd allows it, and that is checked, not assumed. A crash leaves no memory dump.
- **Closed doors.** No camera, microphone, location, notifications or clipboard reading for any site. No WebRTC, no WebGL. Sound is off until you switch it on.
- **Six search sites**: your own SearXNG, DuckDuckGo, Startpage, Brave Search, Mojeek, Google.
- **A last-resort web search for Phosphor Local AI**, off until you allow it: `search` and `read`, nothing that clicks or types. See [docs/CONNECTOR.md](docs/CONNECTOR.md).

## What it doesn't do

- **It doesn't hide you.** It forgets. Sites still see your network address and can tell, within one sitting, that it's the same browser. For hiding who you are, use Tor Browser or Mullvad Browser.
- No downloads, uploads or printing in this version.
- No graphics card: pages are drawn by the processor. Fine for reading and ordinary video, slow for heavy 3D pages.
- No screen reader support yet (there is no accessibility bus in the box).
- Hibernating the PC writes all memory to disk, this browser's included.

The full list is in [PRIVACY.md](PRIVACY.md) and [SECURITY.md](SECURITY.md).

## Install

On Rocky Linux, RHEL or AlmaLinux 10, from the Phosphor repository:

```bash
sudo dnf install https://the-cate-tech.github.io/phosphor-packages/phosphor-repo.rpm
sudo dnf install phosphor-search
```

It shows pages with the WebKitGTK engine. Rocky and RHEL 10 don't carry that themselves; it comes from EPEL, which also brings its security updates:

```bash
sudo dnf install epel-release
sudo dnf install webkitgtk6.0
```

If EPEL is already on, the engine is installed along with Phosphor Search. If it's missing, Phosphor Search says so and shows these two lines.

On Fedora the first two lines are the same, and the engine is Fedora's own and comes along. The package is the one built for RHEL 10. It was tried on Fedora 45 in a container, not on a Fedora desktop: see [TESTING.md](TESTING.md).

## Use

```bash
phosphor-search
phosphor-search rockylinux.org
phosphor-search --selftest
phosphor-search status
```

`--selftest` builds a real box, steps inside and tries to write to the disk. It also checks whether the box really is kept out of swap on this PC.

Keys: Ctrl+L address bar, Ctrl+T new tab, Ctrl+W close tab, Ctrl+F find, Ctrl+Shift+Delete forget now.

## How it fits the suite

- **Phosphor Local AI** can use it when its own web search is refused: `phosphor-search link on`, then TOOLS, "Phosphor apps on this PC". The guide for CH7 MANUAL is [docs/guide.md](docs/guide.md).
- Follows the suite's [design guide](https://github.com/The-Cate-Tech/phosphor-suite/blob/main/DESIGN-GUIDE.md): Phosphor Modern, GPL-3.0-or-later, zero telemetry.

## Where its files live

| What | Where |
|---|---|
| Settings (four values, nothing about what you browse) | `~/.config/phosphor-search/settings.json` |
| Everything else | nowhere |

Command `phosphor-search`. App ID `io.github.the_cate_tech.PhosphorSearch`. Repo `The-Cate-Tech/phosphor-search`.

## AI assistance

Most of the code and documentation here is written by Claude, an AI assistant made by Anthropic, working to Dennis Godowsky's direction. Commits say so. [TESTING.md](TESTING.md) says what was tested and what wasn't.

The policy for the whole suite: [AI-POLICY.md](AI-POLICY.md).

## Build it yourself

```bash
sudo dnf install rust cargo gcc make gtk4-devel libadwaita-devel webkitgtk6.0-devel bubblewrap
make
make selftest
sudo make install
```

`gtk4-devel` and `libadwaita-devel` need CRB, `webkitgtk6.0-devel` needs EPEL. `make proof` runs the whole thing in a real box against a made-up site (needs mutter).

GPL-3.0-or-later. The name and icon: [TRADEMARKS.md](TRADEMARKS.md).
