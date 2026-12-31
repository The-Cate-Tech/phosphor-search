# Phosphor Search: Privacy

## What it sends, and where

- **What you ask for.** The address you type goes to that site. A search goes to the search site you chose. Pages load what they load (pictures, scripts, other sites' parts), as in any browser.
- **Nothing else.** No telemetry, no crash reports, no update check, no "safe browsing" lookups, no suggestions as you type, no sync, no account. Phosphor Search itself has no network code at all: every connection is made by the web engine for a page.
- The engine doesn't look up addresses of links ahead of time (DNS prefetching is off).

## What it keeps

One file, `~/.config/phosphor-search/settings.json`, with four values: the search site, the port of your own SearXNG, whether sound is on, whether Phosphor Local AI may use it. It is written by the launcher, outside the box.

Nothing about what you browsed, searched or typed. Not on disk, not in a log.

## How that is made sure

1. **The box.** The engine runs under bubblewrap. Inside, /usr and /etc are read-only, and the home folder, /tmp, /var/tmp and /run are empty filesystems in memory. The real home folder and other drives are not mounted. A write to disk isn't avoided by good behaviour; the kernel refuses it.
2. **The engine checks the box itself** at every start, from the kernel's list of mounts and by trying to write. If any place that can be written isn't memory, it doesn't start.
3. **Cookies, cache and site storage in memory**: the engine's session is an ephemeral one.
4. **Swap.** The box is started in a systemd scope with `MemorySwapMax=0`. The launcher then reads the kernel's limit for the group the box really is in. If it isn't 0, the start page and the status bar say that swap is not blocked.
5. **Crash dumps.** The core size limit is 0 for everything in the box, and the window's process is marked not dumpable.
6. **Nothing printed.** Started from the desktop, what a program prints lands in the journal, on disk. The launcher prints nothing in normal use, and what the engine prints goes nowhere.
7. **Nothing on the command line.** An address or search given on the command line is moved into the program's environment within its first moments, so other accounts can't read it in the process list.

The proof is a test, [tests/proof.sh](tests/proof.sh): it opens a made-up site that sets a cookie, site storage, a database and a cache, closes the browser, and then looks for anything on any disk that changed. Nothing does. A second sitting doesn't see the first one's cookie.

## What it can't do

- **It doesn't make you anonymous.** A site sees your network address (your VPN's, if you use one) and everything you type into it. Within one sitting it can recognise the browser by its fingerprint: screen size, fonts, the engine's version. WebKitGTK on Linux is a small crowd.
- **Google and the other search sites see your searches** and the address they come from. Startpage and DuckDuckGo say they don't keep them.
- **Hibernation** writes all memory to disk, including this browser's. So does a swap space where blocking didn't work; Phosphor Search says when that is so.
- **The clipboard.** What you copy goes to the desktop's clipboard like from any program. A clipboard manager (KDE's keeps a history) keeps it.
- **Your network provider, VPN provider and DNS server** see which sites you connect to.
- **A journal line when a page crashes**: that a web process crashed, and when. Not what it showed.
- **While it runs**, root can read its memory.
- **Other accounts on the PC** can see that Phosphor Search is running, and for a moment at start the address it was started with.

## Phosphor Local AI

Off until `phosphor-search link on` is typed at a terminal. Then a model can run a search and read a public page. The search words go to a search site, and the page's address to its site, from your network address. The model gets text back. A model that runs on another computer takes that text there. Nothing about these searches is kept on this PC.
