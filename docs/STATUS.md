# Plenty Calculator: status

## 0.22.0 (beta), released 19 Dec 2026

**Released** from `rust` 9b3a099 (pushed to `main` as that exact commit): Build 50373830669, Screens 50373830744, Takeover 50373830775 green on it; Release 50406536689 (release and tell-fdroid green). Three APKs (arm64 21 MB, armv7 15 MB, x86_64 23 MB), version codes 141 to 143, each checked with `apksigner`: SHA-256 `1a5e1a45…d83b`, the family key. The release body gained Help and Send feedback, Lock exports and backups, and one-tap choices after publishing (the note at 9b3a099 didn't have them; `.github/release-note.md` has them now). Releases on GitHub now: 0.22.0 and 0.21.2 (the fallback); **0.21.1's release was deleted** (its tag kept). **Update test** 50418045967 green (19 Dec, from `rust` 8d74c9d, whose Update test now takes the fallback as an input since 0.21.1's release is gone): 0.20.4 → 0.21.2 → 0.22.0, and 0.20.4 straight to 0.22.0, no first open and History kept; Build 50418043092, Screens 50418043080 and Takeover 50418043048 green on 8d74c9d. F-Droid (repo.yml 50417363257) and the website (deploy.yml 50420316495) show 0.22.0.

On **Plenty Core v0.33.0** (the submodule at the tag, b75dbcd; before it Core `main` 43bf3ad, from 0.11.1; v0.32.0 is the same code). `main` was merged into `rust` first (the Takeover and Update test from 0.20.4's tag). VERSION_CODE 14.

**Plenty Core 0.32.0's changes, and every older Core's since 0.11.1, done:**
- 0.12.0: `Phone::kept` at the top of `android_main` (the app kept its own phone in a `OnceLock`, so a screen Android restarted in the same process kept the first one's: pickers and permissions did nothing until the app was closed, the card's known problem since 14 Dec).
- 0.15.0: `USE_BIOMETRIC` in the manifest (App lock's fingerprint asks Android through it; it was never declared).
- 0.16.0: the manifest names `org.plentysoftware.shell.PlentyActivity` (single task; the 0.20.4 alias kept) and the app reads `took_new_intent` on Resume, so the tile, a shortcut or the widget opening a mode while Calculator is open isn't lost.
- 0.20.0: `PickerTile`'s `detail`. 0.29.0/0.30.0: `phone_first_day`, `privacy` in `Ctx`; `export` (a password, no Plenty Connect); `Tapped::Open(url)` (Help's Plenty Software did nothing: part 1 §0.1).
- 0.32.0: `Tapped::Move(m)` passed on as the moves' words; Slint from `tools/slint.sh` (Build, Release, Screens, Takeover); licence already `GPL-3.0-only`, About now says so.
- **The restore:** nothing to do: Calculator has no Plenty Connect (Standard 3.3.0 §8: "Join Plenty Connect is left out in apps without Plenty Connect (Calculator, Camera)"), so there's no Household check either.
- **The privacy round's pieces:** Offline mode (no currency rates fetched), a proxy or Tor (Orbot) for the rates, What this app sent (`sent.json` in the app's files; Clear this list), Is this app genuine? in About.
- Screens: publishes its pictures and report to `ci-results` (`screens-rust*`) like every other app's (part 1 §1.4); `PLENTY_SCREENS_BEFORE=tools/screens_seed.sh` (screenshots allowed, three made-up sums in History; first open still a new person's); 200 minutes for a build and a whole walk; Gradle with 4 GB.

**Findings fixed** (Phone click-through 1.2.0 §10; alignment findings part 1 §1):
- UI 1 (no Join Plenty Connect or sync): **as agreed**, Calculator has no Plenty Connect (Standard §8, the family review); 0.20.4's README says so too.
- UI 2: the title's spoken words are "Basic. Change mode" (it read "Basic. Switch to"). Switch to's Recent row over the groups is the family's mode picker (Standard §5: Weather, Plants and Calendar share it); it shows at most three, never the open mode.
- UI 3: a finished sum is read as one sentence ("72 × 3 + 4 = 220"; it read "72 × 3 + 4 =. 220").
- Part 1 §1.1 (pickers and permissions after a screen restart): `Phone::kept`. §1.2 (rows drawn over each other at large text) and §1.3 (walks ending early, Back from Transfer): Plenty Core 0.32.0, its walk now says when it ends early. §1.4: Screens publishes to ci-results. §0.15: `PlentyActivity` and `took_new_intent`.
- Part 1 §1.8 (Numbers and keys' Thousands marks beside Format's): **kept, decided for Declan**: it's for the sums on the keypad (Format's is for money in the tools); a Pixel look at both pages is in the phone round.

**Feature parity (0.22.0)** — 0.20.4's README and screens, the handover 1.0.0, the family review answers and the Standard 3.3.0:
- [x] One menu (the title, ⏷) for Basic, Scientific, the Converter and the tools; Recent
- [x] Answers as you type; percentages done properly (200 + 10% is 220)
- [x] Scientific: trig in degrees or radians, powers, roots, logs, factorials, π and e, second functions, memory keys (MC, MR, M+, M−); every key sideways
- [x] Answers as fractions (the a/b key or the setting)
- [x] Converter: currency (Frankfurter, once turned on), length, weight, temperature, volume (Australian cups and 20 mL tablespoons), area (squares and acres), speed, time, data, internet speed, fuel use, power, energy, pressure, angle, force, torque, frequency; type in either box, swap, save the ones you use, send an answer to the calculator
- [x] Tools: GST (rate in settings), percent and discount, tip and split, date maths (days between, working days, add or take away), loan repayments and savings, unit price, trip fuel cost, number bases; and the handover's new ones (pay, time maths, power cost, paint and materials, speed distance and time, ratio and scaling)
- [x] History: searchable, pinned sums, deleted sums to the recycle bin for 30 days
- [x] Copy and paste: hold a sum to copy, paste a number or sum, or convert it
- [x] Widget, Quick Settings tile, three icon shortcuts (converter, GST, tip and split)
- [x] Offline but for the currency rates, only once turned on; no Plenty Connect, nothing to sync
- [x] Your data: choose what to export (history, memory and saved conversions, settings), Transfer between devices (all six buttons), What's stored, the settings file as JSON
- [x] Backups (daily by default once a folder is picked; Keep), carrying the recycle bin
- [x] Numbers the way your region writes them; money in the tools in Format's currency
- [x] Make it yours, Accessibility, Language and region, Format
- [x] Privacy and security: App lock (fingerprint now declared, PIN or pattern), Hide from screenshots with Blocked for privacy, **Offline mode, a proxy or Tor, What this app sent (new)**; About with App and Core versions, Privacy last, **Is this app genuine? (new)**; Help, Send feedback, Plenty Software
- [x] The takeover of 0.20.4 (history, settings, App lock; no first open), checked by Takeover and Update test
- [x] Lock exports and backups in the `age` format (Plenty Core 0.33.0): with the switch on, the copy and exports ask for a password and go out as `.age`
- [ ] 0.20.4's own held fixes (first open after turning the phone, the key check sideways) — **needs Declan** (held since 14 Dec: "Today's 0.20.4 fixes stay held")

- [x] Help and Send feedback as the app's own pages (Plenty Core 0.33.0's HelpScreen and FeedbackScreen): the app's questions from its README, then the family's; More help on the web on plentysoftware.org
- [x] Choice dialogs act on one tap (ChoiceDialog); a dialog's only text box takes the focus
- [x] Debug builds signed with one key kept in the repo (`android/app/debug.keystore`), so each installs over the last on the test phone

**Left, and why:** the click-tests since 14 Dec (install over 0.20.4, a real backup folder over two days, App lock with a fingerprint, Send to a phone nearby between two phones: the phone round, the main session's); README screenshots (4, Standard 5 to 7), the GitHub description and F-Droid summary's tagline ("Sums, conversions and currency."), and the inbox card (the main session's, at the 0.22.0 milestone).

## Version

**0.21.2 (beta), 14 December 2026:** on Plenty Core 0.11.1 (the family look and Settings of the Standard 3.1.0): screenshots off with the one-time Blocked for privacy question, the header card's icon, values in one quiet colour, Backups' Keep (daily by default, 7 kept; weekly 4), Going online (Frankfurter), the bin's switch and Export, and the bin page's words fixed (0.21.1 showed "%1$d" and a missing word). Checked on the Pixel 9a with the debug build: the screenshot was blanked and the question came; every page's icon; Keep; Going online; the bin switch asks once and stays on when cancelled; Back reports clickable.

**0.21.1 (beta), 14 December 2026:** the same app as 0.21.0, as one APK per phone processor (arm64, armv7, x86_64), each about a third the size.
Releases on GitHub then: 0.21.2 and 0.21.1 (the fallback); 0.20.4's and 0.21.0's releases were removed (their tags kept). Since 17 Dec, `Takeover` and `Update test` build 0.20.4 from its tag, signed with the real key (`.github/workflows/old-kotlin-app.yml`), instead of downloading its release. The **Update test** workflow (run by hand) passed on 17 Dec (run 49844967827): 0.20.4 → 0.21.1 → 0.21.2, and 0.20.4 straight to 0.21.2, each with no first open and its history kept; `Takeover` passed the same day (run 49844954180).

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
