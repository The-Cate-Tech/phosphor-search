# Phosphor Search: Decisions

Numbered, never renumbered. A changed decision gets a new entry that says which one it replaces and why. D1–D9 are suite-wide and identical in every Phosphor repo.

### D1. Licence: GPL-3.0-or-later

Copyright held by Dennis Walter Godowsky personally, not the LLC. Names and icons are trademarks (see TRADEMARKS.md); forks rename. Matches every Phosphor app.

### D2. Docs before code

This repo starts as plans only, so the goals, paths and decisions are written down before development and don't get lost.

### D3. Zero telemetry, offline by default

No crash reporters, no analytics, no network code unless a feature needs it. Network features are off by default and announced first. CI proves it with `--selftest` under `unshare -rn`.

### D4. Main target: RHEL/Rocky 10+

It must work first and best there. Fedora, Debian and Arch are tested too.

### D5. Packages

AppImage, RPM (el10, `rpmbuild -ta` on clean Rocky, the reference build), .deb (Debian stable), Arch PKGBUILD, Flatpak (Flathub-shaped, not submitted yet), source tarball with vendored deps, SHA256SUMS.

### D6. Propose, preview, apply, journal, undo

Phosphor and local models only ever propose. A person approves every change in a preview. Applied changes are journaled and undoable where the job allows. There is no auto-apply switch.

### D7. Facts from code, words from the model

A deterministic engine computes, reads and checks. A model only explains, names, summarises and drafts, and its output is always labelled as AI. The app works fully with no model loaded.

### D8. Never run the GUI as root

Privileged steps go through a small helper with narrow polkit actions, one action per job.

### D9. Phosphor Modern look

Dark theme, thin white structure lines, phosphor green for meaning. Tokens copied from Phosphor Mic. Word icon per the suite design guide (https://github.com/The-Cate-Tech/phosphor-suite/blob/main/DESIGN-GUIDE.md).

### D10. The box: the kernel refuses the write

The engine runs under bubblewrap. /usr and /etc are read-only. The home folder, /tmp, /var/tmp and /run are empty filesystems in memory. The real home folder, other drives, the session bus, the keyring and the agents are not in the box. The root of the box is made read-only after the last mount.

Why: every "private mode" rests on the browser choosing not to write. Engines are large and change; one cache nobody thought of breaks the promise. A box makes the promise independent of the engine. The engine also checks the box itself at every start (mount list, and a real attempt to write) and doesn't start outside one.

### D11. Memory stays off the disk too

- Swap: the box starts in a systemd scope with `MemorySwapMax=0`. The launcher then reads the kernel's limit for the group the box is really in, from outside, and waits up to three seconds for it to become 0 (systemd writes it a moment after it moves the process). Anything else is shown as "swap is not blocked". `--selftest` makes the same check with a box that only sleeps.
- Core dumps: size limit 0 for everything in the box; the window's process is not dumpable.
- Not covered, and said so: hibernation.

Why checked and not assumed: on a PC without a systemd user session, or with the old cgroup layout, the limit can't be set. A silent failure would be a false promise.

### D12. Three programs

`phosphor-search` builds the box, keeps the settings and answers Phosphor Local AI. It links no GTK and no web engine. `phosphor-search-window` is the window and the engine, and only runs in the box. `phosphor-search-notice` says what's missing.

Why: the part that meets web pages should hold nothing and decide nothing. And the launcher must start on a PC where the engine isn't installed, to say so.

### D13. A model is let in from outside the box only

`phosphor-search link on` must be typed at a terminal, with `yes`. The browser's window shows the state and can switch it off, never on.

Why: the window is in the box with the web. If a page ever got control of it, it must not be able to open the door for a model. A program run by a model has no terminal, so a model can't switch it on either.

### D14. Four settings, chosen from lists

Search site, SearXNG port, sound, link. The launcher writes them, outside the box. The window asks for a change and gets it only if the value is on the launcher's list. There is no free text.

Why: settings are the one thing that must outlive a sitting. They say nothing about what was browsed, and a page that took over the window could at worst pick another listed search site or switch sound on.

### D15. Sound is off until asked for

Sound needs the desktop's PulseAudio socket in the box. That socket also records. So it's a setting, off by default, and changing it takes a fresh box.

### D16. The fence: a model reads the public web, nothing else

`read` and `search` refuse addresses on this PC, private and link-local ranges, carrier NAT range 100.64.0.0/10 (where Tailscale lives), unique-local IPv6, and names like `localhost`, `.local`, `.lan`, `.ts.net` or names without a dot. Names are resolved first. A page that sends the engine to such an address ends the job with a refusal. Addresses with a name and password in them are refused. The one exception: the port of the person's own SearXNG, for a search asked of it.

Why: a web page can talk a model into asking for `http://192.168.1.1/`. The browser is on the inside of the home network; a model's requests must not be.

A person in the window is not fenced in.

### D17. Which sites a model's search goes to

Startpage, Brave Search, DuckDuckGo, then Google: the ones that promise the most privacy first. The next one is tried when one refuses, asks for a human check or shows nothing. A human check is never answered and never avoided: the model is told, and the person can search themselves.

Google seals its links (the page holds only a link through Google). Phosphor Search hands that link on with Google's own line about where it leads, and doesn't follow it to find out.

### D18. Not a fork, and not an engine of our own

Our own window around WebKitGTK from the system.

- An engine of our own: Ladybird, with a funded team, took about seven years to its first alpha (2026-11-23) and makes no security promises yet. An engine reads hostile input all day; a young one is the easiest thing on the PC to attack, and a one-of-a-kind engine is a fingerprint of one.
- A fork of Firefox: every security release would have to be rebuilt and shipped by this project within days, forever. A changed build may not be called Firefox either.
- WebKitGTK is maintained upstream and packaged by Fedora and EPEL. Bookmarks, history and logins aren't hidden here: the code was never written.

Cost, accepted: weaker against fingerprinting than Firefox-based browsers, and EPEL on EL10 (D23). Servo may become a second engine behind the same boundary when it's ready.

### D19. No graphics card in 0.1

GTK draws with its Cairo renderer; the engine's hardware acceleration and WebGL are off; /sys shows the box only the processor count.

Why: nothing of the card for a site to read, no shader cache, no device files in the box, and no driver problems on NVIDIA. Cost: heavy pages are slower.

### D20. No downloads, uploads or printing in 0.1

A download is the one thing that would leave the box, an upload the one thing that would bring your files into it, and a printer or "print to file" both ways out. A "keep this file" with a question each time is planned (ROADMAP).

### D21. No "open anyway" for a bad certificate

On a real site a bad certificate usually means something in between isn't what it claims to be. Cost: a home server with a self-made certificate can't be opened with Phosphor Search.

### D22. A small window for what's missing

Whoever clicks the icon has no terminal. When the engine isn't installed, `phosphor-search-notice` shows why and the lines to type, with Copy buttons.

### D23. The engine is recommended, never required and never carried

On EL10 WebKitGTK is in EPEL, not in BaseOS or AppStream. The suite's rule is that an RPM requires only BaseOS and AppStream (SOFTWARE-MANAGERS.md in The-Cate-Tech/phosphor-packages). So the RPM recommends `webkitgtk6.0`: with EPEL on, it comes along; without, the package installs and says what to do.

It is never bundled, although the rule would allow that for a main feature: a copy in this package would get its security fixes only when this project ships them. That is the trap of D18.

### D24. Nothing printed, nothing on the command line

The launcher prints nothing in normal use and sends what the engine prints to nowhere (`--debug` shows it, to a person who asks). An address, search or tool call on the command line is moved into the environment in the program's first moments. The job for the engine goes over a pipe.

Why: from a desktop launcher, output lands in the journal, on disk. And every account can read every command line.

### D25. What the box doesn't see

No session bus (so no portals, no keyring, and for now no screen reader support), the machine ID replaced by nothing, a short list of environment variables (language, time zone, cursor), no hardware description.

### D26. A model's jobs run without a window

The page is loaded in a view that is never shown, with a size, so it lays out as on a screen. Each job is its own box and ends with its answer. Cost: a page sees itself as "hidden", and animation-driven pages may not finish.

### D27. No update button

Updates come from the software manager, like every RPM. The suite's update button asks PackageKit over the session bus, and there is no bus in the box. No self-updater, nothing a distribution would patch out. See SOFTWARE-MANAGERS.md in The-Cate-Tech/phosphor-packages.

### D28. The icon: a magnifying glass, "Search"

Black magnifying glass with a light rim on the suite's tile, "Search" in Phosphor green across the lens. At 16 to 32 px the word is dropped for a green line in the lens. Made by `scripts/make-icon.py`. Proposed by Claude on 2026-12-31; Dennis has not approved it yet.

### D29. Tool names for a model: `browser_search`, `browser_read`

The prefix is `browser`, not `search`: `search_search` reads badly, and `web_search` is already Phosphor Local AI's own.

### D30. Reading a page for a model

The reading script runs in a script world of its own, apart from the page's scripts. It takes the text a person would see, so text hidden for machines only isn't read. Control characters and invisible characters are removed, the text is cut at a limit, and the answer says it is data.

### D31. On Fedora, the same package for now

The Phosphor repository carries one build of each app, made on and for RHEL 10; the suite's rule is RHEL first, with Fedora's own builds (COPR) on its roadmap (SOFTWARE-MANAGERS.md in The-Cate-Tech/phosphor-packages). So a Fedora PC that has the repository gets this RHEL 10 build. Nothing in the package had to change for that: the engine is a recommended package, and on Fedora it is in Fedora itself, so it comes along; the notice for a missing engine already gives Fedora its own line (D22).

Tried on 2026-12-31 on Fedora 45 in a container: it installs with dnf, the proof passes, and GNOME Software and KDE Discover list it (TESTING.md). One release of Fedora, no real desktop. If a later Fedora drops something this build links against, the answer is the Fedora build, not a carried library (D23).

