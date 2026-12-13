20261213 · Plenty Calculator Rust rewrite outline · 1.0.0

# The build outline given to Declan (13 December 2026), as given

Declan said go on 14 December 2026. Decisions made since are in `docs/REWRITE.md`.

I've read the handover end to end, and the card and pictures match it. I've updated `Inbox-log.md` and the `9-Old/` list; by the time I went to move the old 1.1.0 handover, you'd already put it in `9-Old/`.

Below is my build outline. I haven't started anything and will wait for your go.

# Plenty Calculator 0.21.0 (beta) in Rust: build outline

**Where the work happens:** in `plenty-calculator`, on a new `rust` branch. Today's Kotlin app stays on `main`, untouched, until release. Merging `rust` into `main` for 0.21.0 needs your go (rule 13), so the release waits for you, even though it's a beta.

**The same app:** `org.plentysoftware.calculator`, the same release key (the repo's existing signing secrets), `VERSION_CODE` up, so it updates the Kotlin app in place.

## The order (handover §13)

1. **Plenty Core first, as 0.9.0.** These are shared gaps that later apps need too (rule 14):
   - **`plenty-ui`:**
     - the "Switch to" mode picker;
     - Settings pages with the page title and search bar in the top bar, and Notifications hidden when an app has none;
     - the Recycle bin page in the sub-page style;
     - Make it yours as the handover lists it: Theme with True black as the default, App colour, Accent, Same colours in every Plenty app, Widget style;
     - the tool-screen pieces: input card, Answers card with tap to copy, stepper, number boxes that take the region's decimal mark.
   - **Takeover reader:** reads a Kotlin app's saved settings files and old recycle-bin entries once, checks them, and moves them into the store. Every rewrite needs this.
   - **Shell:** a home-screen widget bridge (Rust says what the widget shows, and taps come back to Rust), a Quick Settings tile, and launcher shortcuts.
   - **Move:** never opens a Plenty Connect join in an app without Connect.
   - **Screens check:** all six variants the handover asks for: phone, small phone, tablet, sideways, large text, dim dark.
2. **The engine:** exact decimal maths, the percent rules, the problems in plain words, number display, fractions, number bases. Every example in the handover becomes a test vector.
3. **Basic and Scientific:** display, keys, memory, copy and paste, sideways.
4. **History screen and the Switch to picker.**
5. **Converter and currency:** 18 groups, unit ids unchanged, currency asks first, Frankfurter over https only.
6. **The eight existing tools,** with words and maths exactly as today.
7. **Settings:** every page in §7.
8. **Data:**
   - the takeover from 0.20.4;
   - the app's own export format, readable both ways;
   - Backups;
   - Move.
9. **Widget, tile and shortcuts,** keeping the ids `converter`, `gst`, `split`.
10. **Check everything against the inventory,** with every check green, before any new tool.
11. **The new tools:**
    - **the eight new tools:** Pay, Time maths, Power cost, Paint and materials, Speed, distance and time, Ratio and scaling, Statistics, Equations;
    - **two smaller additions:** Trip cost gets Electric, and the Round cash to 5c setting;
    - **three new settings:** Round cash to 5c, Electricity price, Paint covers.
12. **Release 0.21.0** after your go, with the handover's release note.

## Crates (§11), each tested on the Pixel 9a and credited in About

| Job | Crate | Note |
|---|---|---|
| Exact decimals | `rust_decimal` | Its scientific functions (sin, ln, powers) are checked against 15-digit vectors. If they fall short, I'll work those out another way on top of it and tell you which. |
| Dates | `jiff` | Working days are our own code. |
| Currency rates | Plenty Core's `ureq` with `rustls` | Already in Core. |
| JSON | `serde_json` | Already in Core. |
| Parser, fractions, statistics, equations, number bases | our own code | |

## Decisions I'll make and record unless you say otherwise

- **Style, Corners and Spacing (§15):** keep them in Make it yours, since a rewrite loses nothing.
- **Widget, tile and shortcuts:** the handover says "shell, Kotlin". Rule 11 says no app has Kotlin of its own, so these become small shared Java classes in `plenty-shell`, like the others built tonight, and the app has none.
- **Today's Kotlin first-open bug:** stays held for your go, as the card says. The rewrite fixes it, and the calc check proves it.

## Checks (§14)

- **Unit tests:** every example in the handover, the takeover, and import and export both ways.
- **The screens check:** all six variants. I'll read every screenshot.
- **The extended calc check:** includes sideways mid-sum, and the app being closed by Android mid-sum.
- **The takeover test:** install 0.20.4, fill it with history, pins, memory, conversions, settings, a widget sum and bin items, then update.
- **Accessibility:** spoken names, touch sizes, contrast in all three themes, largest text.
- **Your click-test:** on the Pixel 9a. Voice Access and Switch Access matter most, since Slint's buttons may not show as clickable to them (in STATUS). If they fail, that's fixed in Plenty Core before release.

## Risks

- **Slint is still pinned** to the screen-reader fork until those changes are released. CI fetches it by its checksum.
- **The widget is the newest kind of shell work:** a working calculator on the home screen, drawn by Android from Rust's description.
- **Exact maths for the scientific keys** depends on how good `rust_decimal`'s functions are.

## How long

About **three to four weeks of the build session sessions**, with your click-tests in between:
- the Plenty Core gaps: about 3 days;
- the engine and the two calculators: about 4 days;
- converter, tools, Settings and data: about 7 days;
- shell, checks and the new tools: about 6 days.

The first thing you'd see on the phone, about a week in, is Basic and Scientific working, with exact maths.

**For the Plenty Connect chat (§12, unchanged):**
- Standard §5.1: allow an app's own icons, such as History, in the top bar;
- Standard §8 and the layout sheet: Notifications hides when an app has none, and Permissions is "hidden when the app needs none";
- Standard §19.6: Calculator's exception (new tools in the rewrite release);
- Standard §18 and the layout sheet: Calculator's picker;
- the listing's new tools, at release.

Say "go" when you're happy, or tell me what to change.
