#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Dennis Walter Godowsky
#
# Runs a command inside a desktop session that nobody can see: a session bus and mutter
# without a screen. For tests on a machine without a desktop.
#   tests/session.sh COMMAND [ARGS]
set -u
export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/tmp/phosphor-search-test-$(id -u)}"
mkdir -p "$XDG_RUNTIME_DIR" && chmod 700 "$XDG_RUNTIME_DIR"
export SESSION_SIZE="${SESSION_SIZE:-1600x1000}"
exec dbus-run-session -- bash -c '
  rm -f "$XDG_RUNTIME_DIR"/wayland-0*
  mutter --headless --wayland --no-x11 --virtual-monitor "$SESSION_SIZE" >/dev/null 2>&1 &
  for _ in $(seq 1 100); do [ -S "$XDG_RUNTIME_DIR/wayland-0" ] && break; sleep 0.1; done
  export WAYLAND_DISPLAY=wayland-0
  "$@"; code=$?
  kill %1 2>/dev/null
  exit $code
' session "$@"
