#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Dennis Walter Godowsky
"""Serves tests/site on this PC only, for tests/proof.sh. `search` (no extension) stands in
for a SearXNG of one's own, so it is sent as a web page."""
import http.server
import pathlib
import sys


class Handler(http.server.SimpleHTTPRequestHandler):
    extensions_map = {**http.server.SimpleHTTPRequestHandler.extensions_map, "": "text/html"}

    def log_message(self, *args):
        pass


if __name__ == "__main__":
    site = pathlib.Path(__file__).resolve().parent / "site"
    handler = lambda *a, **k: Handler(*a, directory=str(site), **k)
    http.server.ThreadingHTTPServer(("127.0.0.1", int(sys.argv[1])), handler).serve_forever()
