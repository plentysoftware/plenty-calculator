20261214 · Plenty Calculator Rust rewrite inventory · 1.0.0

# Plenty Calculator in Rust: the definition of done

From the design handover 1.0.0 (§10, copied as it asks) and the Kotlin 0.20.4 code. Built on Plenty Core 0.9.0, on the `rust` branch; it reaches `main` and goes out as 0.21.0 (beta) only with Declan's OK (Plenty Core rule 13). Tick each line off against the new app.

**Screens:** Basic · Scientific (portrait and sideways) · Switch to · History · Converter (with the currency ask) · GST · Percent and discount · Tip and split · Date maths (both kinds) · Loan and interest (Loan, Savings) · Unit price · Trip cost (both kinds) · Number bases · Pay · Time maths (both kinds) · Power cost · Paint and materials (three kinds) · Speed, distance and time · Ratio and scaling (three kinds) · Statistics · Equations (three kinds) · First open · Settings and every page in §7 · Recycle bin.

**Features (from the website listing, checked against the code):**
- [x] One menu for everything, from the title (now the picker)
- [x] Answers as you type
- [x] Scientific: trig in degrees or radians, powers, roots, logs, factorials, π and e, memory keys; every key sideways
- [x] Answers as fractions (a/b key and setting)
- [x] Converter: 18 groups, type in either box, swap, save, recent, send to the calculator; Australian cups and 20 mL tablespoons; squares and acres
- [x] Tools: GST (rate changeable), percent and discount, tip and split, date maths, loans and savings, unit price, trip cost, number bases
- [x] History: searchable, pins, deleted sums to the bin for 30 days
- [x] Copy and Paste: hold to copy, paste a number or sum, convert it
- [x] Widget, tile, three shortcuts
- [x] Percentages done properly (200 + 10% = 220)
- [x] Offline; currency only once turned on; no Plenty Connect
- [x] Your data: choose what to export or import, Move to a new phone by QR code over your own Wi-Fi
- [x] Numbers the way the region writes them; money in Format's currency
- [x] The shared privacy pieces (Standard §8 to §11 as they apply)
- [x] For tinkerers: settings as readable JSON, What's stored
- [x] **New:** Backups · Switch to · History screen · Pay · Time maths · Power cost · Trip cost Electric · Paint and materials · Speed, distance and time · Ratio and scaling · Statistics · Equations · Round cash to 5c · Electricity price and Paint covers settings

**Permissions:** vibrate; internet; the camera only if Move scans a code. Nothing else.

**Notifications:** none.

## Keeping what people already have (the takeover)

From the Kotlin code (`app/src/main/AndroidManifest.xml`, `CalcShortcuts.kt`, `Mode.kt`, `CalcWidget.kt`):

- [x] **Same app ID** `org.plentysoftware.calculator`, same signing key, a higher version code.
- [x] **Home-screen icon:** an `activity-alias` named `org.plentysoftware.calculator.MainActivity` pointing at the Rust activity (Android drops a pinned icon whose class has gone). The alias `.SettingsEntry` (Android's app-info "Settings" link) points at it too, opening Settings.
- [x] **Widget:** a one-line stub `org.plentysoftware.calculator.CalcWidget extends org.plentysoftware.shell.PlentyWidget`, so placed widgets stay; its keys work through Rust (`plenty_shell::widget`); its sum carried across from `shared_prefs/plenty_calculator_widget.xml`.
- [x] **Tile:** a stub `org.plentysoftware.calculator.CalcTileService extends org.plentysoftware.shell.PlentyTile`, label "Calculator", opens Basic.
- [x] **Shortcuts:** set from code with `plenty_shell::widget::set_shortcuts`, ids `converter`, `gst`, `split` (pinned ones are updated). `opened_at` also reads the old extra `org.plentysoftware.calculator.MODE` (pinned shortcuts made by 0.20.4 carry it, with mode ids).
- [x] **Settings and data** read once by `plenty_store::takeover` from `shared_prefs/`: `Prefs` (shared settings), `plenty_calculator` (settings; `mode`, `keys`, `f_*` this phone's own), `plenty_calculator_data` (memory as a raw 64-bit pattern, NaN = empty; `saved`, `recent`), `plenty_calculator_history` (`list`), `plenty_calculator_widget`. Not `plenty_calculator_rates` (fetched again).
- [x] **The bin:** `files/plenty_recycle_bin.json`, kinds `calc_sum`, `calc_history`, `calc_saved` kept so old entries can be put back.
- [x] **Old export files** import, and new ones import into 0.20.4 (handover §9).

## Releasing

`plenty-core/docs/APP-RELEASE.md`: all in Rust; Declan's OK to merge and release; the README, help, links and What's new updated; Pixel 9a screenshots in the repo and the inbox (`4-Apps/Calculator/Screenshots/`); F-Droid picks the release up by itself; listing and website changes go to the Plenty Connect chat.

## Decisions made for Declan

- 14 Dec: **Numbers:** exact decimals (`rust_decimal`) for typing, + − × ÷, % and the tools, so 0.1 + 0.2 is exactly 0.3. Where decimals can't go (sin, ln, roots, powers that aren't whole, and anything past about 7.9 × 10²⁸, the most a decimal holds), the engine works in floating point tidied to 15 digits, as 0.20.4 does, and goes back to exact decimals as soon as an answer fits. So nothing today's app could do is lost (170! still works), and nothing it got right changes.
- 14 Dec: **Layout:** a Rust workspace at the repo's root (`crates/calc`, the maths, tested on the computer; `crates/app`, the screens), and `android/` from the Plenty Core sample. The Kotlin `app/` stays as the reference until the Rust app does everything, then goes, on this branch.
- 14 Dec: **Downloaded** `rust_decimal` 1.x from crates.io (about 200 KB, MIT), the crate the handover names, for the exact decimals.

## Progress

- [x] **The maths engine** (`crates/calc`): 0.20.4's `Calc.kt` in Rust, every one of its tests passing (`crates/calc/src/tests.rs`), plus the handover's §8 rules and 170!.
- [x] **The tools' maths** (`crates/calc/src/tools.rs`): GST, percent and discount, tip and split, dates (`jiff`), loans and savings, unit price, trip cost, number bases, fractions, currency rates; and the region's marks (`region.rs`). Every case of 0.20.4's ToolsTest and CalcFormatTest passes (`tests_tools.rs`).
- [x] **The converter's units** (`crates/calc/src/units.rs`): made from 0.20.4's `Units.kt` by a script (17 groups, 147 units, ids and factors unchanged), every round trip and conversion test passing; currency from the rates.
- [x] Found and fixed: an exact decimal can't hold 15 digits below about 10⁻¹³, so those are worked out in floating point (`num::fits`, tested).
- [x] **The widget's sum** (`widget.rs`), with 0.20.4's WidgetSumTest.
- [x] **What it keeps** (`data.rs`): settings with 0.20.4's keys, defaults and limits; history (pins, 200 plus pins, the bin's put-back); the export file readable both ways and Import's four outcomes; the takeover of `plenty_calculator`, `_data` (memory as raw bits) and `_history`, including pre-0.20.0 files. Modes and Switch to's groups (`modes.rs`).
- [x] **The main screen's keys** (`pad.rs`): 0.20.4's key rules (carrying on, × −, brackets, ⌫, EE, 10ˣ, memory, paste, Earlier), tested.
- [x] Plenty Core as a git submodule (`plenty-core/`), as `plenty-apps` is; pinned to the 0.9.0 tag once it's out.
- [x] **Milestone 1 running on the Pixel 9a** (14 Dec): `crates/app` (Slint on plenty-ui; `store.rs` keeps everything in one file and takes over 0.20.4's files once) and `android/` (no code of its own; the `.MainActivity` alias keeps home-screen icons; local builds are `org.plentysoftware.calculator.debug`, beside the real app). First open (one screen) and Basic match the designs; 1,284.5 + 10% = 1,412.95.
- [x] Checked on the Pixel 9a (14 Dec): equals and the answer, History (Today, the time, the tip line), Settings (Calculator's header and section), Switch to (groups, icons, the tick), Scientific (status line, the 5 × 4 keys).
- [x] Milestone 2, in order: a Plenty Core change so Settings rows can show an app's own icons (Numbers and keys has none yet); the converter; the eight tools; the new tools; Calculator's Converter and Tools Settings pages; Your data (export and import in the app's format), Backups, Move; the colour picker for Make it yours; History's hold-to-select (a Plenty Core list piece); the display's Convert this; sideways keys; the widget and tile stubs (`CalcWidget`, `CalcTileService`) and the widget's layout; then (the converter, the tools, Your data, Backups, the widget and tile stubs, the colour picker, History's hold-to-select); the screens check; the takeover test with 0.20.4.
- [x] Was: the app crate (`crates/app`: Slint screens on plenty-ui, the Android build from the Plenty Core sample) on Plenty Core 0.9.0 once it's tagged.
- 14 Dec: **Plenty Core as a submodule** is excluded from Calculator's own Cargo workspace (`exclude = ["plenty-core", ...]`), or Cargo reads Plenty Core's crates as part of Calculator's workspace.
- 14 Dec: **AC** in the accent tint like the other operator keys (the handover's Basic design), not 0.20.4's red.

## How the tools are being built (14 Dec, in flight)

- **Done:** the shared tool screen (`crates/app/src/tools_ui.rs`, screen 6 in `calc.slint`); GST, Percent and discount, Tip and split, Loan and interest (both kinds), Trip cost and Number bases described in 0.20.4's words and keys. GST checked on the Pixel 9a (110 with GST in it: $100.00, $10.00, $110.00), and Tip and split (100, 10%, 3 people: $36.67 each). Typing updates only the answers in place (rebuilding the cards lost the box's focus after one digit). Back comes home to the tool (`home` in the window). Quick tips added; Date maths added (dates shown in the region's format, picked with Android's date picker through the shell, kept as 0.20.4's "2026-12-05"), checked on the phone. Unit price added (items A to F, add and remove as 0.20.4, the cheapest marked): **all eight of 0.20.4's tools are built.** **Next:** the converter; Declan's click-test of the date picker; Percent, Loan, Trip and Bases on the phone.

- **One tool screen for all of them**, data-driven: Rust describes a tool as cards (`ToolCard { heading, boxes: [label, field key, whole?], chips: [key, [(value, words)]], stepper: (label, key, min, max, default), answers: [label, value, main] }`) and one Slint `ToolScreen` built from Plenty Core's `TextBox`, `Chip`, `Stepper` and `AnswersCard` draws it. Each edit: Rust reads the boxes with `Marks::number`, works the answers out with `calc::tools`, and redraws.
- **Field keys are 0.20.4's** (`gst_amount`, `gst_how`, `pct_p1`…`pct_off`, `split_bill`, `split_tip`, `split_people`, `split_round`, `date_kind`, `date_from`, `date_to`, `date_end`, `date_start`, `date_dir`, `date_y/m/w/d`, `loan_kind`, `loan_amount`, `loan_rate`, `loan_years`, `save_start`, `save_deposit`, `save_rate`, `save_years`, the frequency choices 12/26/52…), kept in `PhoneOwn.fields`, so what someone had typed in 0.20.4 is still there.
- **Words are 0.20.4's** (`calc_results`, `calc_gst_before`, `calc_gst_amount`, `calc_gst_with`, `calc_gst_rate_note`, `calc_pct_of_title`… see `app/src/main/kotlin/.../ToolScreens.kt` for each tool's exact layout and `crates/app/words/en.json` for the words). Money answers as 0.20.4's `CalcUi.money`: two places, Format's currency sign.
- Then the converter (`ConverterScreen.kt`: 17 groups plus currency, type in either box, swap, save, recent, send to the calculator), then the new tools (handover §6).

## Calculator's own Settings pages (14 Dec)

Numbers and keys, Converter (Currency rates switch, Update the rates now, the Frankfurter credit; Clear saved to the bin, Clear recent) and Tools (GST rate, Back to 10%, Round cash to 5c, Fuel prices in, Electricity price, Paint covers, the Format note) are built from the handover's §7. The number settings are action rows that open a plenty-ui dialog with a number box (Plenty Core's rows have no number box of their own). Tools checked on the Pixel 9a.

## The converter (14 Dec, in flight)

**Built and checked on the Pixel 9a (14 Dec): 71 cm = 27.9527559055 in; Currency asks first (Turn on / Keep off), fetches Frankfurter's rates over https through Plenty Core's `http::fetch` (0.10.1), and converts AUD to USD.** Currency names from Plenty Core's `region::currency_name` ("Australian dollar (AUD)"), and a new group starts with nothing typed. Next: the swap key's own icon (calc_ic_swap). 0.20.4's converter (`ConverterScreen.kt`) has its own keypad, so it's its own screen (7), not the tool screen: a Group row (opens the choice list of 17 groups, plus Currency once turned on), a From card and a To card (each unit opens the choice list; the active one takes the typing), saved and recent conversions as chips ("length|cm|in", 20 saved, 8 recent), and a 4 × 4 keypad from the calculator's `Keys` piece: 7 8 9 ⌫ / 4 5 6 AC / 1 2 3 Copy / ± 0 decimal Swap. Fields kept as 0.20.4's: `conv_group`, `conv_input`, `conv_active`, `conv_from_<group>`, `conv_to_<group>`. Currency asks first (Turn on / Keep off), then fetches Frankfurter over https (rates parsed by `calc::tools::rates`).

## The widget and the tile (14 Dec)

`CalcWidget` and `CalcTileService` are one-line classes with 0.20.4's names, extending plenty-shell's `PlentyWidget` and `PlentyTile`, so widgets and tiles people placed stay. The widget keeps 0.20.4's layout, colours and spoken words; its keys go to Rust (`android.rs`'s `widget_view`, on `calc::widget::WidgetSum`, kept in `files/widget.json`, taken over from `plenty_calculator_widget` on its first draw); its display opens Basic. The tile opens Basic. Both registered on the Pixel 9a; placing them is Declan's click-test.

## Your data (14 Dec, in flight)

Calculator's own file: Save your history as a file (`plenty-calculator-YYYY-MM-DD-HHmm.json`, 0.20.4's format, through Android's file picker via plenty-shell) and Bring in a history file (Import's four messages). On the Your data page under the shared rows; the picker itself is Declan's click-test. Next: the shared Choose what to export and import, Transfer between devices and Backups wired to Calculator's parts (History and pins, Memory, Saved and recent conversions, Settings).

- 14 Dec: Declan: "If it's good, just release it." Merge `rust` into `main` and release 0.21.0 (beta) once everything 0.20.4 did is here and every check is green, without asking again.

## The new tools (14 Dec)

All eight from the handover's §6 (Pay, Time maths, Power cost, Paint and materials with Tiles and Concrete, Speed distance and time, Ratio and scaling with Aspect ratio and Scale, Statistics, Equations), Trip cost's Electric kind, and Round cash to 5c's Cash total and Cash each, on the shared tool screen (`crates/app/src/new_tools_ui.rs`, maths in `crates/calc/src/new_tools.rs` with the handover's examples as tests). Time maths' Start and Finish use Android's time picker through plenty-shell. Pay checked on the Pixel 9a: the handover's example exactly. Time maths' Add to the week card too.

## Still to do before 0.21.0 can go out (14 Dec, written down so nothing is lost)

Everything 0.20.4 did must be there (rule 12). These shared Settings actions still say "still being rebuilt" in the Rust app, and Plenty Core's sample has working code for several (`plenty-core/samples/plenty-sample/src/system.rs`, `moving.rs`, `pairing.rs`), which belongs in Plenty Core first (rule 14) as a shared "Settings actions" piece every app calls:
- [x] Your data: Export and Import as 0.20.4's Export everything file (`plenty-history-everything-YYYY-MM-DD.plenty`: `data/…json` and `settings.json`, through Plenty Core's `everything`; a file never turns Currency on), Transfer between devices by file (Save a copy, Bring in a copy), What's stored, Reset all settings. Tests in `src/everything.rs`, run in GitHub Actions (they need fontconfig, which needs sudo on Fedora).
- [x] Transfer between devices opens its page (Plenty Core's Nav); Save to a folder and Share first ask "Protect this file with a password?" (Protect it / No password, as 0.20.4), a protected copy being 0.20.4's locked file (`….plenty.locked`); Share goes through Android's share sheet. Checked on the Pixel 9a up to the picker.
- [x] Send to a phone nearby (a QR code; the file sealed with a one-time key over the Wi-Fi, Plenty Core's `lan::send`) and Scan another phone's code (camera, then `lan::receive`, a code for another app refused in words), as 0.20.4. On the Pixel 9a: the QR code shows; the scanner opens (camera permission not given by me). Two phones are Declan's click-test.
- [x] Choose what to export and import: ticks for Your Calculator data and Settings, colours and look (0.20.4's words); import opens the file first and offers only what it holds; nothing ticked says "Tick something first". On the Pixel 9a.
- [x] Hide from screenshots (Plenty Core 0.10.2's `secure_screen`). - [x] App lock exactly as 0.20.4 (Plenty Core 0.10.3's `LockScreen`, `lock_glue!`, `lock`, `applock`, `biometric`): carried over from `Prefs` so a lock set in 0.20.4 still locks; PIN, pattern or fingerprint; Lock again after; 3 wrong then a 5-second wait; locks at start and on Android's Start. On the Pixel 9a: PIN and pattern set, locked on restart, the wait, opened, turned off. Fingerprint is Declan's click-test.
- [x] Help and About: Help, Send feedback (an email), About's rows (Version copies; Source code, What's new, Licence, Privacy open), Android's own settings pages, Reset all settings (asked first; data stays): Plenty Core 0.10.2's `actions`.
- [x] Make it yours: the colour wheel (Plenty Core's `colour_glue!`), checked on the Pixel 9a. (Local debug installs need `adb install -r -d` since the version comes from gradle.properties.)
- [x] Backups (new): the Export everything file into a picked folder, daily or weekly (WorkManager wakes the app daily; `backups::due` decides) or Back up now, locked with the backup password when set (sealed by the Keystore as today's apps keep it), the newest 8 kept (`plenty-calculator-YYYY-MM-DD-HHmm.plenty`). Plenty Core 0.10.3's `schedule::run`, `secret`, `PasswordFields`. On the Pixel 9a: the page, Back up now with no folder, the password's rules, set and turned off. First open's "Bring back a backup" opens a file and brings it in.
- [x] Opening a locked backup: Import (or first open's Bring back a backup) asks "This file has a password" first (Plenty Core's `locked::is_locked` and `unlock`); a wrong one says so. The folder picker and a real scheduled backup are Declan's click-test.
- [x] History: hold to choose several (the handover, Standard §5.3): Plenty Core's `SelectBar` shows "2 selected" with Pin to the top (Unpin when all are pinned), Copy and Delete (to the bin); taps add or take away; Back stops choosing. On the Pixel 9a.
- [x] Time maths' Add to the week (the handover §6.2): a "This week" card kept on this phone like typed values; each shift's day (tap to change it, hold to remove), Week total ("16 h 0 min (16.00)"), Start a new week. On the Pixel 9a.
- [x] Checks: Calculator's screens check green on all six screens; **the takeover test passed** (14 Dec, GitHub Actions `Takeover` on f099d0e: the real 0.20.4 worked out 12 × 3 =, the Rust app signed with the real key went over it, no first open, and History showed "12 × 3 = 36"); the takeover test from 0.20.4 (on the emulator in GitHub Actions, signed with the real key, so Declan's own Calculator isn't touched). **Done 14 Dec: 0.21.0 released.**
- [x] Then: VERSION_NAME 0.21.0 and VERSION_CODE 11 in gradle.properties, merge `rust` into `main` (Declan's go), the release (signed in GitHub Actions), F-Droid, only one fallback release kept, Pixel 9a screenshots to `docs/screenshots/` and the inbox, the card and the log. **Done 14 Dec: 0.21.0 released.**

## After 0.21.0

- 14 Dec (Declan's yes): **one APK per phone processor**, on GitHub and F-Droid: `plenty-calculator-<v>-arm64.apk` (nearly every phone), `-armv7.apk` (old 32-bit phones), `-x86_64.apk` (emulators, a few tablets), about a third of 0.21.0's 52.8 MB each. Version codes: `VERSION_CODE` × 10 + 1 (armv7), 2 (x86_64) or 3 (arm64), arm64 highest so F-Droid picks it on arm64 phones, all above 0.21.0's 11. First in 0.21.1.
- Building here: the debug APK is now per processor too; on the Pixel 9a install `android/app/build/outputs/apk/debug/app-arm64-v8a-debug.apk` (it was `app-debug.apk`).
- 0.21.1 released 14 Dec night: arm64 18 MB (code 123), armv7 12 MB (121), x86_64 20 MB (122), all signed with the Plenty key. The Update test passed both routes from 0.20.4.
