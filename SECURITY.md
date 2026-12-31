# Security

## Reporting

Please report security problems privately: open the [Security tab](https://github.com/The-Cate-Tech/phosphor-search/security) and choose **Report a vulnerability**. If that button isn't there, open an issue that only asks for a private contact, and leave the details out of it.

## The web engine is not ours

Pages are shown by WebKitGTK from your system (on Rocky and RHEL 10: from EPEL). Its security fixes come with your system's updates, and a browser is only as safe as its engine is current. **Keep the system updated.** Phosphor Search never carries a copy of the engine.

## What stands between a web page and your PC

1. **The engine's own sandbox.** WebKitGTK runs each page in a process with its own bubblewrap sandbox and system call filter.
2. **Phosphor Search's box around all of it.** If a page breaks out of the engine's sandbox, it lands in a box where the disk is read-only, your home folder and other drives are not there, and there is no session bus, no keyring, no SSH or GPG agent and no printer. It does have the network, the Wayland socket of your desktop, and, only if you switched sound on, the sound system (which can also record).
3. **Nothing to steal in the box.** No saved passwords, no cookies from earlier, no history.

The window's process is the part outside the engine's own sandbox. It refuses to start anywhere but in the box.

## What a page can't do

Ask for the camera, microphone, screen, location, notifications or the clipboard's contents: all refused without asking. Open a window nobody clicked for. Start a download. Open `file:` or any address that isn't http or https. Be opened with a certificate that isn't valid: there is no "open anyway".

## What a local AI can and can't do

Only after a person types `phosphor-search link on` and `yes` at a terminal. It can't be switched on from the browser's window, which is the part that meets web pages.

- Two tools, `search` and `read`. Both only look. Nothing clicks, types, signs in, downloads or opens a window.
- **The fence.** A model can't read addresses on this PC, the home network, a VPN's or a tailnet's private range, or names like `.local` and `.lan`. Names are looked up first; if one leads to such an address, or a page sends the engine to one, the job ends with a refusal. Only the port of your own SearXNG is let through, and only for a search asked of it.
- **Text from pages is the attack.** A page can be written to fool a model. What goes back is plain text, cut short, with a sentence that says it is data. Text a page hides from people isn't read. The worst a fooled model can do through Phosphor Search is another search or another read.
- A site's "are you a person?" check is never answered or avoided for a model.

Known limits: a page can make the engine send requests to addresses on your network, as in any browser (it can't read the answers); a name that changes where it points between the check and the load could slip past the fence.

## How this is checked

Unit tests cover the box's command line, the fence, the settings a window may change and what goes back to a model. `tests/proof.sh` runs the real thing. `--selftest` checks the box on your PC. A weekly scan looks for leaked secrets (gitleaks) and dependencies with known vulnerabilities (OSV-Scanner). This app has had no outside security review.

## Supported versions

Only the newest release gets fixes.
