#!/usr/bin/env python3
"""
Plenty Calculator's own check on an emulator: types real sums on the keys and reads the answers off the screen.

Usage: calc_check.py <apk> <out folder>   (run after plenty-apps/tools/screens.py, on the same emulator)

What it checks: answers as you type, 200 + 10% = 220, carrying on from an answer (0.1 + 0.2 = then + reads "0.3 +"),
history, turning the phone on its side mid-sum, the app killed in the background, a very long sum (more keys than a sum
can hold), dividing by 0, the mode menu, memory keys and fractions in Scientific, the converter (typing in either box,
currency asking first and staying off), every tool opening, GST worked out, and that the app never crashed. Writes
report.md and screenshots to the out folder.
"""
import os
import re
import subprocess
import sys
import time
import xml.etree.ElementTree as ET

APK, OUT = sys.argv[1], sys.argv[2]
SHOTS = os.path.join(OUT, "shots")
os.makedirs(SHOTS, exist_ok=True)
problems, report = [], []
count = [0]


def run(args, timeout=60):
    try:
        return subprocess.run(args, capture_output=True, text=True, timeout=timeout).stdout
    except (subprocess.TimeoutExpired, OSError):
        return ""


def shell(cmd, timeout=60):
    return run(["adb", "shell", cmd], timeout)


def package():
    """The installed calculator's ID (org.plentysoftware.calculator, or .debug for a debug build)."""
    run(["adb", "install", "-r", "-g", APK], timeout=300)
    found = sorted(l.split(":", 1)[1].strip() for l in shell("pm list packages org.plentysoftware.calculator").splitlines() if ":" in l)
    debug = [p for p in found if p.endswith(".debug")]
    # the CI's emulator is fresh and gets one build: the debug one if it's there
    return (debug or found or [""])[0]


PKG = package()


def note(s):
    report.append(s)
    print(s, flush=True)


def check(ok, what):
    note(("- ok: " if ok else "- PROBLEM: ") + what)
    if not ok:
        problems.append(what)


def shot(name):
    count[0] += 1
    path = os.path.join(SHOTS, f"{count[0]:03d}-{re.sub(r'[^a-z0-9]+', '-', name.lower()).strip('-')}.png")
    with open(path, "wb") as f:
        f.write(subprocess.run(["adb", "exec-out", "screencap", "-p"], capture_output=True, timeout=30).stdout)


def nodes():
    for _ in range(4):
        xml = shell("uiautomator dump /sdcard/ui.xml >/dev/null 2>&1; cat /sdcard/ui.xml", timeout=40)
        try:
            ns = list(ET.fromstring(xml[xml.index("<?xml"):]).iter("node"))
        except Exception:
            time.sleep(1)
            continue
        # Android's "<another app> isn't responding" box over the calculator: close it and look again
        if not system_dialog(ns):
            return ns
    return []


def centre(n):
    a, b, c, d = map(int, re.findall(r"\d+", n.get("bounds")))
    return (a + c) // 2, (b + d) // 2


def find(desc=None, text=None, ns=None):
    for n in ns if ns is not None else nodes():
        # keys are the tappable ones: the display reads "0" to a screen reader too
        if desc is not None and n.get("content-desc") == desc and n.get("clickable") == "true":
            return n
        if text is not None and n.get("text") == text:
            return n
    return None


def press(*keys):
    """Taps keys by what a screen reader calls them ("7", "plus", "Equals")."""
    ns = nodes()
    for k in keys:
        n = find(desc=k, ns=ns)
        if n is None:
            # the layout may have changed (scientific keys opening): look again
            ns = nodes()
            n = find(desc=k, ns=ns)
        if n is None:
            check(False, f"no key called {k!r} on the screen")
            return
        x, y = centre(n)
        shell(f"input tap {x} {y}")
        # two quick taps on the same key can count as one (a tablet missed a 0 in 200)
        time.sleep(0.15)


def open_mode(name):
    """Opens the menu from the top bar and picks [name] (Basic, Scientific, Converter, GST...)."""
    ns = nodes()
    picker = next((n for n in ns if "Tap to switch" in (n.get("content-desc") or "") and n.get("clickable") == "true"), None)
    if picker is None:
        check(False, f"no mode menu in the top bar (wanted {name})")
        return False
    x, y = centre(picker)
    shell(f"input tap {x} {y}")
    time.sleep(1.5)
    for _ in range(4):
        row = find(desc=name)
        if row is not None:
            x, y = centre(row)
            shell(f"input tap {x} {y}")
            time.sleep(1.5)
            return True
        # further down the menu: swipe inside its list, whatever the screen's size
        lists = [n for n in nodes() if n.get("class") == "android.widget.ScrollView" and n.get("scrollable") == "true"]
        if lists:
            a, b, c, d = map(int, re.findall(r"\d+", lists[-1].get("bounds")))
            x = (a + c) // 2
            shell(f"input swipe {x} {d - (d - b) // 6} {x} {b + (d - b) // 6} 400")
        else:
            shell("input keyevent KEYCODE_PAGE_DOWN")
        time.sleep(1)
    check(False, f"{name} isn't in the mode menu")
    shell("input keyevent KEYCODE_BACK")
    return False


def type_in(desc, value):
    """Types [value] into the box a screen reader calls [desc]."""
    n = next((n for n in nodes() if n.get("content-desc") == desc and n.get("class") == "android.widget.EditText"), None)
    if n is None:
        check(False, f"no box called {desc!r}")
        return
    x, y = centre(n)
    shell(f"input tap {x} {y}")
    time.sleep(0.5)
    shell("input keyevent KEYCODE_MOVE_END; for i in $(seq 1 12); do input keyevent KEYCODE_DEL; done")
    shell(f"input text {value}")
    time.sleep(0.8)
    shell("input keyevent KEYCODE_BACK")
    time.sleep(0.8)


def tap_text(t):
    n = find(text=t)
    if n is None:
        check(False, f"nothing says {t!r} on the screen")
        return
    x, y = centre(n)
    shell(f"input tap {x} {y}")
    time.sleep(1)


def texts():
    return [n.get("text") for n in nodes() if n.get("text")]


def screen_has(s):
    return any(s == t or s in t for t in texts())


def rotate(r):
    """Turns the screen: 0 upright, 1 on its side (the settings alone don't turn an Android 14 emulator)."""
    shell(f"settings put system accelerometer_rotation 0; settings put system user_rotation {r}; cmd window user-rotation lock {r}")
    time.sleep(3)


def sideways():
    """Is the screen wider than it is tall right now?"""
    for n in nodes():
        if n.get("bounds"):
            a, b, c, d = map(int, re.findall(r"\d+", n.get("bounds")))
            return c - a > d - b
    return False


def crashed():
    out = run(["adb", "logcat", "-d", "-b", "crash"])
    return out if PKG and PKG in out else ""


def system_dialog(ns):
    """Closes Android's own "<another app> isn't responding" box (a freshly started emulator's launcher is often slow):
    it sits over the calculator and hides its keys. Returns True if there was one. The calculator's own isn't closed:
    that's a real problem, and the check reports the keys missing."""
    for n in ns:
        t = n.get("text") or ""
        if re.search(r"isn.t responding$", t) and "Calculator" not in t:
            w = find(text="Wait", ns=ns)
            if w is not None:
                x, y = centre(w)
                shell(f"input tap {x} {y}")
                time.sleep(1.5)
                return True
    return False


def launch():
    shell(f"am start -W -n {PKG}/org.plentysoftware.calculator.MainActivity", timeout=30)
    time.sleep(2)
    # first open: get through the welcome (privacy promise, start fresh) if it's showing
    for _ in range(10):
        if find(desc="Equals"):
            return True
        ns = nodes()
        for word in ["Start fresh", "Get started", "Next", "Continue", "Skip", "Not now", "No", "Done", "OK", "Open the app"]:
            n = find(text=word, ns=ns)
            if n is not None:
                x, y = centre(n)
                shell(f"input tap {x} {y}")
                time.sleep(1.5)
                break
        else:
            shell("input keyevent KEYCODE_BACK")
            time.sleep(1)
            shell(f"am start -W -n {PKG}/org.plentysoftware.calculator.MainActivity", timeout=30)
            time.sleep(1.5)
    return find(desc="Equals") is not None


def main():
    if not PKG:
        check(False, "the calculator didn't install")
        return
    run(["adb", "logcat", "-c", "-b", "all"])
    rotate(0)
    note(f"# Calculator check: {PKG}\n")
    if not launch():
        check(False, "the calculator's keys never showed (stuck on first open?)")
        shot("stuck")
        return

    note("\n## Sums\n")
    press("Clear", "2", "0", "0", "plus", "1", "0", "Percent")
    time.sleep(0.5)
    check(screen_has("= 220"), "answers as you type: 200 + 10% shows = 220 before Equals")
    shot("as you type 200 plus 10 percent")
    press("Equals")
    time.sleep(0.5)
    check("220" in texts(), "200 + 10% = 220")
    shot("200 plus 10 percent")

    press("Clear", "0", "Point", "1", "plus", "0", "Point", "2", "Equals")
    time.sleep(0.5)
    check("0.3" in texts(), "0.1 + 0.2 = 0.3")
    press("plus")
    time.sleep(0.5)
    t = texts()
    check("0.3 +" in t, f"carrying on from the answer reads \"0.3 +\" (screen: {[x for x in t if '+' in x][:2]})")
    shot("carry on from 0.3")

    press("Clear", "1", "divided by", "0", "Equals")
    time.sleep(0.5)
    check(screen_has("Can't divide by 0"), "1 ÷ 0 says it can't divide by 0")
    shot("divide by zero")

    note("\n## History\n")
    press("Clear", "1", "2", "times", "3", "Equals")
    time.sleep(0.5)
    press("History")
    time.sleep(1.5)
    check(screen_has("= 36") and screen_has("= 220"), "history shows the sums just worked out")
    shot("history")
    shell("input keyevent KEYCODE_BACK")
    time.sleep(1)

    note("\n## Turned on its side mid-sum\n")
    press("Clear", "1", "2", "times", "3")
    time.sleep(0.5)
    # a tablet is wide to start with: what counts is that the screen turned
    upright = sideways()
    rotate(1)
    check(sideways() != upright, "the screen really turned")
    check(screen_has("12 × 3"), "the sum is still there after turning sideways")
    check(screen_has("= 36"), "its answer still shows as you type, sideways")
    shot("sideways mid sum")
    press("Equals")
    time.sleep(0.5)
    press("History")
    time.sleep(1.5)
    # sideways the list is short: the newest sum shows, the older ones are a scroll away
    check(screen_has("= 36") and screen_has("Clear history"), "sideways, history opens all the way and shows the newest sum")
    shot("sideways history")
    shell("input keyevent KEYCODE_BACK")
    time.sleep(1)
    press("Settings")
    time.sleep(2)
    # the family order puts Your data first; the calculator's own pages can be below the fold on a small phone
    check(screen_has("Your data"), "sideways, Settings opens")
    shot("sideways settings")
    shell("input keyevent KEYCODE_BACK")
    time.sleep(1.5)
    press("Clear", "1", "2", "times", "3")
    time.sleep(0.5)
    rotate(0)
    check(sideways() == upright, "the screen turned back")
    check(screen_has("12 × 3"), "the sum is still there after turning back")

    note("\n## Killed in the background\n")
    shell("input keyevent KEYCODE_HOME")
    time.sleep(1.5)
    shell(f"am kill {PKG}")
    time.sleep(1)
    launch()
    check(screen_has("12 × 3"), "the sum is still there after Android closed the app in the background")
    shot("after being killed")

    note("\n## A very long sum\n")
    press("Clear")
    n = find(desc="1")
    if n is not None:
        x, y = centre(n)
        # 320 presses: more than a sum can hold (300)
        shell(f"for i in $(seq 1 320); do input tap {x} {y}; done", timeout=600)
        time.sleep(1)
        press("plus", "1", "Equals")
        time.sleep(1)
        check(find(desc="Equals") is not None, "still working after 320 key presses")
        shot("very long sum")
    press("Clear")

    note("\n## Scientific: memory and fractions\n")
    if open_mode("Scientific"):
        press("Clear", "5", "Equals", "Memory add", "Clear")
        time.sleep(0.5)
        check(any(n.get("text") == "M" for n in nodes()), "M+ puts 5 in memory and the display shows M")
        press("Memory recall")
        time.sleep(0.5)
        check(screen_has("5"), "MR puts 5 into the sum")
        press("Memory clear", "Clear", "3", "divided by", "4", "Equals", "Show answers as fractions or decimals")
        time.sleep(1)
        check("3/4" in texts(), "a/b shows 3 ÷ 4 as 3/4")
        shot("scientific fraction")
        press("Show answers as fractions or decimals", "Clear")

    note("\n## Converter\n")
    if open_mode("Converter"):
        time.sleep(1)
        shot("converter")
        tap_text("Length")
        press("Clear", "2", "5", "Point", "4")
        time.sleep(0.5)
        t = texts()
        check("25.4" in t and "10" in t, f"25.4 cm is 10 in (screen: {[x for x in t if x[:1].isdigit()][:4]})")
        # type in the bottom box instead
        n = next((n for n in nodes() if (n.get("content-desc") or "").endswith("Inch") or n.get("text") == "10"), None)
        if n is not None:
            x, y = centre(n)
            shell(f"input tap {x} {y}")
            time.sleep(0.5)
            press("Clear", "1")
            time.sleep(0.5)
            check("2.54" in texts(), "typing 1 in the inch box shows 2.54 cm")
        shot("converter either box")
        tap_text("Currency")
        time.sleep(1)
        check(screen_has("Currency is off"), "currency asks before going online")
        shot("currency asks")
        tap_text("Keep off")
        check(screen_has("Currency is off"), "Keep off keeps currency off")

    note("\n## Tools\n")
    for tool in ["Percent and discount", "Tip and split", "Date maths", "Loan and interest", "Unit price", "Trip fuel cost", "Number bases"]:
        if open_mode(tool):
            check(any(n.get("content-desc", "").startswith(tool) for n in nodes()), f"{tool} opens")
            shot(tool)
    if open_mode("GST"):
        tap_text("Price has GST in it")
        type_in("Amount", "110")
        time.sleep(1)
        t = texts()
        check("$100.00" in t and "$10.00" in t, f"GST in $110 is $10, $100 before GST (screen: {[x for x in t if x.startswith('$')][:4]})")
        shot("gst")
    open_mode("Basic")
    check(find(desc="Equals") is not None, "back to Basic from the menu")

    crash = crashed()
    check(not crash, "no crash" if not crash else "CRASH:\n```\n" + crash[-3000:] + "\n```")


try:
    main()
finally:
    with open(os.path.join(OUT, "report.md"), "w") as f:
        f.write(f"# Calculator check: {PKG}\n\n## Problems\n\n" + ("\n".join(f"- {p}" for p in problems) if problems else "None found.") + "\n\n")
        f.write("\n".join(report[1:]) + "\n")
    print(f"{len(problems)} problems")
