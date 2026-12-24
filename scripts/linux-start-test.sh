#!/usr/bin/env bash
# Starts an AppImage on a virtual screen, waits for the launcher's window and takes a picture of it.
# Needs Xvfb, xdotool, ImageMagick and D-Bus.
# Usage: linux-start-test.sh <AppImage> <name of the result files>
# Leaves <name>.png and <name>.log. Fails when no window shows within 30 seconds, or its page has died.
set -u
app=$(realpath "$1"); name=$2
export DISPLAY=:77 HOME=$(mktemp -d)
Xvfb :77 -screen 0 1280x800x24 >/dev/null 2>&1 & screen=$!
sleep 2
dbus-run-session -- "$app" --appimage-extract-and-run > "$name.log" 2>&1 & launcher=$!
shown=
for second in $(seq 1 30); do
  sleep 1
  if [ -n "$(xdotool search --onlyvisible --name 'LTR Launcher' 2>/dev/null)" ]; then shown=$second; break; fi
  kill -0 $launcher 2>/dev/null || break
done
sleep 8
import -window root "$name.png"
# The page's process, not one that has ended ("Z").
page=$(ps -eo stat=,comm= | grep -E '^[^Z ]+ +WebKitWebProc' || true)
echo "--- $name: window after ${shown:-no} s, its page $([ -n "$page" ] && echo runs || echo is gone)"
tail -n 40 "$name.log"
kill $launcher $screen 2>/dev/null
[ -n "$shown" ] && [ -n "$page" ]
