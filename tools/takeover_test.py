#!/usr/bin/env python3
"""The takeover test (docs/REWRITE.md): 0.20.4's own data carries into the Rust app.

Run on an emulator with adb, in two steps:
  takeover_test.py old   -- 0.20.4 is installed: go through its first open and work out 12 × 3 = (its History keeps it)
  takeover_test.py new   -- the Rust app is installed over it (same app ID, same key): first open must not show, and
                            History must have 12 × 3 = 36
Screens are read with uiautomator (content descriptions and text). Writes what it saw to takeover-out/.
"""
import os
import re
import subprocess
import sys
import time

APP = "org.plentysoftware.calculator"
OUT = "takeover-out"


def adb(*args, check=False):
    return subprocess.run(["adb", *args], capture_output=True, text=True, check=check).stdout


def screen():
    adb("shell", "uiautomator", "dump", "/sdcard/x.xml")
    xml = adb("shell", "cat", "/sdcard/x.xml")
    nodes = []
    for m in re.finditer(r"<node [^>]*>", xml):
        n = m.group(0)
        desc = re.search(r'content-desc="([^"]*)"', n)
        text = re.search(r' text="([^"]*)"', n)
        b = re.search(r'bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"', n)
        if not b:
            continue
        x1, y1, x2, y2 = map(int, b.groups())
        for label in (desc.group(1) if desc else "", text.group(1) if text else ""):
            if label:
                nodes.append((label, (x1 + x2) // 2, (y1 + y2) // 2))
    return nodes


def find(names, exact=True):
    for label, x, y in screen():
        for name in names:
            if (label == name) if exact else (name.lower() in label.lower()):
                return x, y, label
    return None


def tap(names, exact=True, tries=4):
    for _ in range(tries):
        got = find(names, exact)
        if got:
            adb("shell", "input", "tap", str(got[0]), str(got[1]))
            time.sleep(0.8)
            return got[2]
        time.sleep(1)
    return None


def save(name):
    os.makedirs(OUT, exist_ok=True)
    with open(os.path.join(OUT, name + ".txt"), "w") as f:
        f.write("\n".join(sorted({l for l, _, _ in screen()})))


def start():
    adb("shell", "am", "force-stop", APP)
    adb("shell", "monkey", "-p", APP, "-c", "android.intent.category.LAUNCHER", "1")
    time.sleep(6)


def old():
    start()
    save("old-start")
    # first open: whatever button moves on, until the keys show
    # (0.20.4's: "Let's start", then the promise's "I agree, carry on", then setting up: start fresh, never a backup)
    for step in range(10):
        if find(["7", "8", "9"]):
            break
        save(f"old-step-{step}")
        if not tap(["Let's start", "I agree, carry on", "Start fresh", "Start new", "Get started", "Start", "Next",
                    "Continue", "Done", "Skip", "Skip for now", "Not now", "No thanks", "OK", "Got it"], tries=1):
            tap(["carry on", "fresh", "start", "next", "continue", "done", "skip"], exact=False, tries=1)
        time.sleep(1)
    save("old-keys")
    if not find(["7", "8", "9"]):
        sys.exit("0.20.4's keys never showed")
    tap(["AC", "Clear", "C"], tries=1)
    for k in (["1"], ["2"], ["times", "Times", "×", "multiply", "Multiply", "multiplied by"], ["3"], ["equals", "Equals", "="]):
        if not tap(k):
            sys.exit(f"0.20.4 has no key {k[0]}")
    time.sleep(1)
    save("old-after-sum")
    adb("shell", "am", "force-stop", APP)
    print("0.20.4: 12 × 3 = worked out")


def new():
    start()
    save("new-start")
    if find(["Get started"]) or find(["Welcome"], exact=False):
        sys.exit("first open showed: 0.20.4's data didn't carry over")
    if not find(["Settings"]):
        sys.exit("the Rust app's main screen didn't show")
    if not tap(["History"]):
        sys.exit("no History button")
    time.sleep(1.5)
    save("new-history")
    if not find(["12 × 3"], exact=False) and not find(["= 36"], exact=False):
        sys.exit("History hasn't got 0.20.4's 12 × 3 = 36")
    print("takeover: first open skipped, and 0.20.4's 12 × 3 = 36 is in History")


if __name__ == "__main__":
    {"old": old, "new": new}[sys.argv[1] if len(sys.argv) > 1 else "new"]()
