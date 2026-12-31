# Phosphor Search: the original brief (frozen)

Written on 2026-12-30, before any code. DECISIONS.md wins where they differ.

## What Dennis asked for

1. First: a Firefox fork, stripped right down. A minute later: "our own hyper private but simple and uncomplicated browser with its own engine".
2. Privacy and memory-erasing first. Not so much as a bookmark. Nothing cached beyond RAM.
3. A Phosphor Local AI plug-in that can carry out commands in it.
4. Phosphor Local AI uses it for private searches on sites like Google when SearXNG and the other private tools fail.
5. Memory dumped every time the browser or Phosphor closes.
6. A switch in Phosphor Local AI's TOOLS to turn Phosphor Search on or off.

## What was agreed

- Not an engine of our own, and not a fork of Firefox (D18). Our own window in Rust and GTK 4 on the WebKitGTK engine from the system, which on EL10 means EPEL.
- The privacy comes from a box around the engine, not from the engine.
- For a model in 0.1: search and read only. Tools that act come later, each approved by a person.

Dennis, on the proposal: "Okay i actually love that idea", then "Let's build it".
