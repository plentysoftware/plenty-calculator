# Plenty Calculator: status

## Version

**0.21.2 (beta), 14 December 2026:** on Plenty Core 0.11.1 (the family look and Settings of the Standard 3.1.0): screenshots off with the one-time Blocked for privacy question, the header card's icon, values in one quiet colour, Backups' Keep (daily by default, 7 kept; weekly 4), Going online (Frankfurter), the bin's switch and Export, and the bin page's words fixed (0.21.1 showed "%1$d" and a missing word). Checked on the Pixel 9a with the debug build: the screenshot was blanked and the question came; every page's icon; Keep; Going online; the bin switch asks once and stays on when cancelled; Back reports clickable.

**0.21.1 (beta), 14 December 2026:** the same app as 0.21.0, as one APK per phone processor (arm64, armv7, x86_64), each about a third the size.
Releases on GitHub now: 0.21.2 and 0.21.1 (the fallback); 0.20.4's and 0.21.0's releases were removed (their tags kept). Since 17 Dec, `Takeover` and `Update test` build 0.20.4 from its tag, signed with the real key (`.github/workflows/old-kotlin-app.yml`), instead of downloading its release. The **Update test** workflow (run by hand) passed on 17 Dec (run 49844967827): 0.20.4 → 0.21.1 → 0.21.2, and 0.20.4 straight to 0.21.2, each with no first open and its history kept; `Takeover` passed the same day (run 49844954180).

**0.21.0 (beta), released 14 December 2026: rewritten in Rust** on Plenty Core 0.10.3. On GitHub (signed with the same key as 0.20.4, version code 11) and F-Droid. 0.20.4 stays on GitHub as the fallback; the older releases (0.20.3, 0.20.1, 0.20.0, 0.4.0, 0.3.0, 0.2.0, 0.1.2, 0.1.1, 0.1.0) were removed and their tags kept.

## Checks it passed

- The takeover test (GitHub Actions `Takeover`): the real 0.20.4 worked out 12 × 3 =, 0.21.0 went over it, no first open, "12 × 3 = 36" in History.
- All six screens (normal, large text, small phone, tablet, sideways, dark), the build and the app's own tests.
- On the Pixel 9a: every new piece (see `docs/REWRITE.md`).

The APK is now 52.8 MB (0.20.4 was 6.6 MB): the Rust engine is built in for three kinds of phone processor.

## Held (waiting for Declan's go)

- Nothing new. (Today's 0.20.4 fixes stay held: first open after turning the phone, the key check sideways.)

## Decisions made for Declan

- 14 Dec: the header card says "Calculator" (the short name, Standard 3.1.0); backups default to daily for anyone who never chose (they still need a folder first).
- 16 Dec: the old Kotlin app/ removed (Declan); main gets it at the next release, when Build checks it. The root settings.gradle.kts, build.gradle.kts and gradle/libs.versions.toml went with it (the Rust build uses android/'s own); gradlew, gradle/wrapper and gradle.properties stay.
- 17 Dec, Declan ("all yes"): **every app's backup carries the bin.** The app's own file inside the Export everything backup gains a top-level `bin` list (0.20.4's bin entries), which 0.20.4 and the released build pass over; bringing it in puts each back in the bin with its deletion time (not ones here already, nor ones 30 days old), and sums or saved conversions waiting in this phone's bin are no longer brought back live. Also: Screens pictures keep showing the app already set up for first open; the privacy round's design calls are accepted as in Plenty Core's STATUS.

## Click-test first (0.21.2)

- Try a screenshot: blank, then Blocked for privacy; choose either. Settings: an icon on every page; Backups' Keep; Privacy and security › Going online; Recycle bin's switch (asks once) and Export.

## Click-test first (0.21.0)

- Install over 0.20.4: your history, settings and App lock should all be there, with no first open.
- Backups: choose a folder, Back up now, then a daily backup the next day.
- App lock with a fingerprint.
- Send to a phone nearby, between two phones on the same Wi-Fi.

## Screens pictures (17 Dec 2026)

- Screens screenshots were black (the app hides itself from screenshots until "Allow screenshots?" is answered, and the check never answered it). Fixed on `rust` 6726a75: `tools/screens_seed.sh` writes `files/calculator.json` with screenshots allowed (and True black, a new install's look) before the first start, on the emulator's debug build only (run-as), so first open is still a new person's; a broken seed fails the check. Screens 49888183704 green; its pictures (the run's artifacts; this workflow doesn't publish to ci-results) show the app. Release builds still start hidden.
