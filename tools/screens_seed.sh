#!/usr/bin/env bash
# The Screens check's set-up on the emulator, before the app's first start: the made-up person has already answered
# "Allow screenshots in this app?" with Allow, so the pictures show the app (until it's answered, the app hides itself
# from screenshots and the pictures are black). Written only into the debug build's own folder on the test emulator
# (run-as); a release build, and any real install, still starts hidden.
# Kept the way Calculator keeps it (files/calculator.json, the shared settings under Prefs, True black as a new install starts), not as 0.20.4's Prefs.xml, which would count as taken over and skip first open.
# It also holds a few made-up sums in History (Plenty Core 0.32.0's PLENTY_SCREENS_BEFORE), so History is pictured
# with something in it; first open is still a new person's.
#   screens_seed.sh <package>
set -euo pipefail
pkg="${1:-${PLENTY_PKG:?the package of the app}}"
file=files/calculator.json
kept='{"version":1,"Prefs":{"plenty_theme_mode":3,"plenty_screenshots_asked":true,"plenty_secure_screen":false},"data":{"app":"calculator","history":[{"sum":"72 × 3 + 4","answer":220.0,"at":1797000000000},{"sum":"1,250 ÷ 4","answer":312.5,"at":1797000600000},{"sum":"18% of 640","answer":115.2,"at":1797001200000}]}}'
# handed over as base64 inside the command (adb exec-in's stdin didn't reach run-as on the emulator)
b64="$(printf '%s' "$kept" | base64 -w0)"
adb shell "echo $b64 | run-as $pkg sh -c 'mkdir -p ${file%/*} && base64 -d > $file'"
back="$(adb exec-out run-as "$pkg" cat "$file")"
if [ "$back" != "$kept" ]; then
  echo "screenshots not allowed: $file reads '$back'"
  exit 1
fi
echo "screenshots allowed ($file)"
