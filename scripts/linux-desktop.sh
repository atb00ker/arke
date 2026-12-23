#!/usr/bin/env bash
# Runs a command on a small desktop of its own: a screen and a session bus, without the files of
# this person's apps. Needs `xvfb` and `dbus`.
set -euo pipefail

desktop="$(mktemp -d)"
trap 'rm -rf "$desktop"' EXIT
mkdir -m 700 "$desktop/run"
export XDG_RUNTIME_DIR="$desktop/run" XDG_DATA_HOME="$desktop/data"
export XDG_CONFIG_HOME="$desktop/config" XDG_CACHE_HOME="$desktop/cache"
# WebKitGTK on a screen without a graphics card.
export WEBKIT_DISABLE_COMPOSITING_MODE=1
xvfb-run -a -s "-screen 0 1280x900x24" dbus-run-session -- "$@"
