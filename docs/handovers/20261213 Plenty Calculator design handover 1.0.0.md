20261213 · Plenty Calculator design handover · 1.0.0

# Plenty Calculator: design handover for the Rust rewrite

**For:** Claude Code, building Plenty Calculator again in Rust on Plenty Core. **From:** the Plenty Calculator design chat, 13 December 2026, after reading the repo (`main` and `ci-results`, 0.20.4), the Standard 2.4.0, the app layout sheet 1.0.0, the new-app starter 2.4.0 and the app's card. **Replaces:** `20261212 Plenty Calculator rewrite handover 1.1.0.md`; move that one to `9-Old/`.

This is the first app on Plenty Core. Its screens and Settings set the pattern every later app copies, so where this handover and `plenty-ui` disagree, fix `plenty-ui` first (Standard §17 rule 9), not the app.

## Contents

1. Read this first
2. Decisions Declan made (13 December 2026)
3. The app: what stays the same
4. Today's app against the Standard: every difference and its fix
5. The screens
6. The new tools
7. Settings
8. The maths: rules the engine must keep
9. Data: what's kept, the takeover, import and export
10. Inventory: the definition of done
11. Crates
12. For Plenty Core and the Plenty Connect chat
13. Order of work
14. Checks
15. Still open
16. Pictures and where the files go

---

## 1. Read this first

- **Rules that never bend:** no Claude credit anywhere (no `Co-Authored-By`, no `Claude-Session`, nothing in commits, PRs, notes, files or comments); commits as `Declan Plenty <support@plentysoftware.org>`; hold new ideas and bugs in `docs/STATUS.md` under Held until Declan says "go"; plain Australian English, "people" never "users"; every document for Declan named `YYYYMMDD Title X.Y.Z` with the same as its first line; exact copy-paste commands with real values.
- **Outline first.** Before writing code, give Declan the rewrite outline the Standard asks for (§17 rule 7): what you'll build, in what order, the crates, how long. Wait for his go. This handover is what the outline is built from.
- **Our own code.** Today's Kotlin is a guide to what the app does. Don't copy it, or any other project's code. Unit definitions (an inch is 0.0254 m) are facts, not code, and the unit **ids** must stay the same (see §9).
- **Android first.** No iPhone work, designs or documents.
- **Click-testing** is Declan's, on his Pixel 9a. Run every code check yourself, fully.
- **Pictures:** the mock-ups are in `4-Apps/Calculator/Designs/` (list in §16). They're drawn in the true black theme, the default. Where a screen has no picture, today's app is the design, as §5 describes. Today's screenshots are on `ci-results` in `screens-p3-calculator-0204/`.

## 2. Decisions Declan made (13 December 2026)

| Decision | Why |
|---|---|
| **Ten new calculator ideas go into the rewrite release itself** (§6) | Declan's call. It's an exception to Standard §19.6 ("a rewrite is not a feature release"): build and check everything today's app does first, then add the new tools before release. The release note says both. |
| **Switching is a full-screen picker.** Tap the title to open "Switch to": a search bar, recent tools, then the tools in groups | With 19 calculators and tools, a dialog would scroll too far. A sub-screen with a search bar is what the layout sheet already allows. |
| **History becomes its own screen** (it's a slide-up sheet today) | Matches the layout sheet: a sub-screen with a back arrow, a search bar in the top bar, pinned things on the plain background, cards. No sheet component is needed in `plenty-ui`. |
| **Settings adds Backups and hides Notifications** | History, pins, memory and saved conversions are people's things, so Backups is needed (Standard §9). Calculator sends no notifications, so that row hides, the same rule Permissions already has. |
| **The outline go covers the crates** in §11 once they're tested on a real phone | Standard §17 "Our own code". |
| Approved earlier and still standing | No Plenty Connect and no sharing; no bottom bar; currency asks first (Turn on / Keep off); the only internet address is Frankfurter, https only; sending to another phone only through the share sheet. |

## 3. The app: what stays the same

- **Name:** Plenty Calculator · home screen "Calculator" · Quick Settings tile "Calculator"
- **App ID:** `org.plentysoftware.calculator` (debug `.debug`), the same release key (alias `plenty-maps`), so it updates in place.
- **Colours:** app #B3471D · accent #FF8A4C. **Icon:** `Designs/Plenty Calculator.svg`, unchanged (a cream calculator on the app colour); keep the themed one-colour icon.
- **Version:** next after 0.20.4. Use **0.21.0 (beta)** unless Declan says otherwise. `VERSION_CODE` must go up.
- **No Plenty Connect, no Other ways to sync, no sharing.** Nothing for the server.
- **Internet:** only `https://api.frankfurter.dev/v2/rates?base=EUR`, and only once currency is turned on. Move to a new phone goes phone to phone on the person's own Wi-Fi (Plenty Core's Move).
- **Launcher:** opens as the phone's calculator app too (`APP_CALCULATOR` category).

## 4. Today's app against the Standard: every difference and its fix

| # | Where | Today | The rewrite |
|---|---|---|---|
| 1 | Top bar title | A small calculator icon sits before the title | Title only, in plain words, with ⏷: "Basic ⏷". The layout sheet has no icon there. |
| 2 | Top bar icons | History and cog on every mode, including the converter and tools | **History only on Basic and Scientific** (it holds sums). Cog everywhere, always last. The converter and tools show just the cog. |
| 3 | Switching | A "Switch to" dialog, 11 rows | The full-screen picker (§5.3). |
| 4 | History | A slide-up sheet with Clear history in its header | Its own screen; Clear history moves under ⋮ (§5.4). |
| 5 | AC key | Tinted red | The same tint as the other function keys (accent on dark). Red is only for Delete, Reset and Leave (Standard §5.1). |
| 6 | First open | Three pages: Welcome, a long privacy page with "I agree, carry on", then Bring in a backup | **One screen**, as the layout sheet's page 7 shows: icon, name, a 2 to 3 line promise, **Start fresh** (main), **Bring in a backup** (second). No Join Plenty Connect. Link to the privacy policy. |
| 7 | **Bug:** first open comes back | After the phone turns, or after Android closes the app in the background, the Welcome screen shows again (the key check's "sideways" and "after being killed" problems are real, not checker noise) | First open is done once and remembered; turning the phone keeps the sum. The calc check proves it (§14). Today's app gets fixes only, so this one goes on Held for Declan unless he says otherwise. |
| 8 | Settings main page | A big "⚙ Settings" title on the plain background; no header card; no Backups row | Top bar titled "Settings" with the search bar in it, then the centred header card, then the rows (§7.1). Backups added. |
| 9 | Settings sub-pages | Top bar has only a back arrow; header card, then the search bar below it | Top bar has the page's name and the search bar; the header card comes under it (layout sheet page 5). |
| 10 | Recycle bin page | Its own style (title in the bar, no header card, a bin icon to empty) | The same sub-page style as every other page; **Empty bin** is red text at the bottom, behind a Plenty dialog; Put back on each item. This lives in `plenty-ui`. |
| 11 | "Commas in big numbers" | The name is wrong where the mark is a dot or a space | **"Thousands marks"**, with "1,284,000 or 1284000. The mark follows your region." The setting key stays `grouping`. |
| 12 | "Fuel prices typed in" | Unclear | **"Fuel prices in"**. Values: Cents a litre / Dollars a litre. Key stays `fuel_cents`. |
| 13 | Make it yours | "Light or dark: Follow phone" plus a "True black in dark mode" switch; "Theme colour", "Accent colour", "Use the Plenty Apps colours"; "Names under the tabs" in an app with no tabs | As the Standard and layout sheet say: **Theme** (Light / Dark / True black, default True black), **App colour**, **Accent**, **Same colours in every Plenty app**, **Widget style**. Names under the tabs hides in apps with no bottom bar. Widgets section at the top. The theme default change is for `plenty-ui`; on takeover, keep whatever the person had chosen. |
| 14 | About | Privacy is the third row; Fossify is credited | Version (tap to copy) · Made by Plenty Software · GPL-3.0 · Source code · What's new · Credits · **Privacy last**. Credits: Frankfurter, plus each crate (§11). No Fossify: none of its code is in the rewrite. |
| 15 | Leftover Plenty Connect screens | Join screens kept in the manifest, closed with a note | Gone. Plenty Core's Move must not open a Connect join for an app with no Connect. |
| 16 | Shortcuts note | Under Settings › Numbers and keys › Keys | Moves to Make it yours › Widgets, beside the widget and tile rows it talks about. |
| 17 | Long notes in cards | Several paragraphs in settings cards | Keep them, but short. Where a row needs more, use its ⓘ. |
| 18 | Maths | Doubles, tidied to 15 digits | Exact decimal maths (§8). |

## 5. The screens

**The frame every screen shares:** the top bar in the app colour, edge to edge, curved bottom corners, behind the status bar; rounded cards on the plain background; no bottom bar; no light/dark toggle anywhere. Everything comes from `plenty-ui`. Nothing is typed into the app.

### 5.1 Basic (`Designs/20261213 Plenty Calculator Basic.png`)

- **Top bar:** "Basic ⏷" (tap: Switch to) · History · Settings cog.
- **Display card** (big, rounded): "Earlier: 12 × 3 = 36" (muted, small) when carrying on; the sum; the answer as you type, muted, beginning "= ". After equals, the answer is big and the sum moves up as "200 + 10% =". Problems show in the answer line in plain words (§8).
- **Hold the display:** a `plenty-ui` menu with Copy answer · Paste · Convert this · Show as fractions (or Show as decimals).
- **Keys, 4 × 5:** AC · ( ) · % · ÷ / 7 8 9 × / 4 5 6 − / 1 2 3 + / 0 · decimal mark · delete · =. Number keys dark; AC, ( ), %, ÷ × − + in the accent tint; **= filled in the accent** (the screen's one main action). The decimal key shows the region's mark (a comma in much of Europe). Delete: tap deletes, hold clears. Every key has a spoken name (today's words, for example "Delete. Hold to clear", "divided by").
- Vibrate on each key if the setting is on.

### 5.2 Scientific (`Designs/20261213 Plenty Calculator Scientific.png`)

- **Top bar:** "Scientific ⏷" · History · cog.
- A shorter display card, with a status line ("Angles in degrees · Memory holds 36").
- **Scientific keys, 5 × 4, above the basic keys:** 2nd · Deg/Rad · sin · cos · tan / xʸ · log · ln · ( · ) / √ · x² · π · e · ! / MC · MR · M+ · M− · a/b. **2nd** turns sin, cos, tan into sin⁻¹, cos⁻¹, tan⁻¹; log into 10ˣ; ln into eˣ; √ into |x|. **Deg/Rad** flips the Angles setting.
- **Sideways:** every key at once, adding 1/x · |x| · EE · Ans · Rand. Tablets: the same.
- Memory: M+ adds the answer, M− takes it away, MR recalls it, MC clears it. Messages: "Memory holds 36" · "Memory cleared" · "Nothing in memory yet. M+ puts the answer in." · "Finish the sum first, then M+ or M−".

### 5.3 Switch to (new) (`Designs/20261213 Plenty Calculator Switch to.png`)

Opens from the title on every mode. A sub-screen:

- **Top bar:** back arrow · "Switch to" · search bar "Search tools" (matches names and simple words like "tax", "fuel", "shift").
- **Recent:** up to 3 chips, the last tools used (not the one on screen).
- **Groups,** each a small grey label then a 2-column grid of tiles (accent icon, name). The one on screen has an accent outline and a tick.
  - **Calculator:** Basic · Scientific
  - **Convert:** Converter
  - **Money:** GST · Percent and discount · Tip and split · Loan and interest · Unit price · Pay
  - **Time:** Date maths · Time maths
  - **Home and travel:** Trip cost · Power cost · Paint and materials · Speed, distance and time
  - **Maths:** Number bases · Ratio and scaling · Statistics · Equations
- Tap a tile: that tool opens and the picker closes. Back: no change.
- **Build it in `plenty-ui`** as a shared "mode picker", so any later app that switches from its title uses the same screen (Standard §17 rule 9).

### 5.4 History (now a screen) (`Designs/20261213 Plenty Calculator History.png`)

- **Top bar:** back arrow · "History" · ⋮ (Clear history, in red, behind the Plenty dialog: "Your past sums go to the recycle bin, where they're kept for 30 days in case you want them back. Pinned sums stay." · Clear / Cancel) · search bar "Search your sums".
- **Pinned** (label) then pinned cards; then cards grouped as Today, Yesterday, Earlier this week, then by month. Each card: the time or date (region format; "6:50 pm", "Thursday 10 December"), the sum (muted, right), "= answer" (bold, right). A pin icon on pinned cards.
- **Tap** a card: use its answer in the calculator and go back. **Hold:** select, as every list does (Standard §5.3): the top bar shows the count and Pin, Copy and Delete. Deleting one goes to the bin with "Moved to the bin · Undo".
- Footer line: "Tap a sum to use its answer. Hold it to pin, copy or delete it."
- **Empty:** "Sums you work out show here." **No match:** "No sums match that."
- Keeps every pinned sum plus the newest 200 others. Off when Keep history is off (then the History icon hides).

### 5.5 Converter (unchanged)

As today. 18 groups (Currency, Length, Weight, Temperature, Volume, Area, Speed, Time, Data, Internet speed, Fuel use, Power, Energy, Pressure, Angle, Force, Torque, Frequency) as chips or a picker. Two boxes; type in either; swap; tap a unit to pick from a searchable list ("Search", "Nothing matches that."); save the conversion (up to 20, at the top: "Saved. It's at the top of the converter." / "You can save up to 20. Remove one first."); recent (8); copy the answer; **Use in calculator**.

**Currency asks first:** the first time Currency is picked, a card: "Currency is off" with today's words, **Turn on** (main) / **Keep off**. On: "Getting today's rates…", then the rates (kept on the phone, so currency works offline). It fetches again when they're over 6 hours old and the converter is open. Failure: "Couldn't get the rates" · "Check your phone is online and try again. Once they're here, currency works offline too." · Try again. Under the boxes: "Rates from [date], by Frankfurter. Tap to update."

### 5.6 The tools: one pattern

Every tool screen, old and new, is the same shape (`Designs/20261213 Plenty Calculator Pay.png` shows it):

- **Top bar:** the tool's name ⏷ · cog.
- **Choice chips** at the top where a tool has kinds (Loan / Savings).
- **An input card:** labelled boxes in pairs, the number keyboard, the region's decimal mark accepted (a point always works too).
- **An "Answers" card:** rows of label and value; the main answer bigger and in the accent tint. Answers update as you type; "—" when there's nothing to show. **Tap an answer to copy it.**
- **A short note** under it where the answer is a guide.
- What's typed stays for next time, on this phone only (`phoneOnly`).
- Money uses the currency in Settings › Format; distances follow its units.

**The existing tools keep their screens, words and maths exactly:** GST (Add GST / Price has GST in it; Before GST, GST, With GST), Percent and discount (four cards), Tip and split (quick tip chips, people stepper, Exact shares / Round each up), Date maths (Between dates; Add or take away; working days Monday to Friday, with the note about public holidays), Loan and interest (Loan / Savings, monthly, fortnightly or weekly), Unit price (items, cheapest marked, per 100 g / kg, per 100 mL / L, each), Number bases (decimal, hex, binary, octal; whole numbers). **Trip fuel cost becomes "Trip cost"** and gains Electric (§6.4).

### 5.7 First open (one screen) (`Designs/20261213 Plenty Calculator First open.png`)

- The icon, "Plenty Calculator", and: "Your sums, history and conversions stay on this phone. Nothing is sent anywhere, and there are no ads or tracking. Currency rates come from the internet only if you turn them on."
- **Start fresh** (main, accent) · **Bring in a backup** (outlined) · "Read the privacy policy" link (plentysoftware.org/privacy/).
- Then straight to Basic. No questions: everything has a default. Currency asks the first time it's used. Permissions are asked for only when needed (the camera, if Move scans a code).

### 5.8 Widget, tile and shortcuts (shell, Kotlin)

- **Widget:** a working calculator on the home screen (the display and the basic keys), in the app's colours, following Widget style. Tap the display to open the app. Its sum is this phone's own and never exported.
- **Quick Settings tile:** "Calculator", opens the app.
- **Icon shortcuts:** Converter · GST · Tip and split. Each opens that tool. Keep the shortcut ids `converter`, `gst`, `split` so pinned shortcuts keep working.

## 6. The new tools

Build after the rest checks out (§13). Each follows §5.6. Pictures exist for Time maths, Pay and Trip cost; the rest are described here.

### 6.1 Pay (Money) (`…Pay.png`)
- **Inputs:** Pay · Per (a picker: Hour, Day, Week, Fortnight, Month, Year; default Hour) · Hours a week (default 38) · Days a week (default 5).
- **Answers:** Hourly · Daily · **Weekly** · Fortnightly · Monthly · Yearly.
- **Maths:** a year is 52 weeks; a month is a year ÷ 12; a day is a week ÷ days a week; an hour is a week ÷ hours a week. Example: $32.50 an hour, 38 hours, 5 days → $247.00 a day, $1,235.00 a week, $2,470.00 a fortnight, $5,351.67 a month, $64,220.00 a year.
- **Note:** "Before tax. A month is a year divided by 12. Tap an answer to copy it."

### 6.2 Time maths (Time) (`…Time maths.png`)
- **Chips:** Shift length · Add or take away.
- **Shift length:** Start · Finish (time pickers, in the 12 or 24-hour clock from Format) · Unpaid break (min, default 0). **Answers:** Hours worked ("8 h 0 min") · In hours ("8.00"). A finish earlier than the start counts as overnight. **Add to the week** puts the shift into a "This week" card (today's date; tap a row to change its day; hold to remove), with **Week total** ("15 h 30 min (15.50)") and a "Start a new week" button. The week is kept on this phone like typed values.
- **Add or take away:** rows of hours and minutes, each with + or −, and "Add another". **Answers:** Total ("15 h 45 min") · In hours. A total below zero shows with a minus.
- **Note:** "Finish before start counts as overnight. Tap an answer to copy it."

### 6.3 Power cost (Home and travel)
- **Inputs:** Power (watts) · Hours a day (default 1) · Price (c a kWh; starts from Settings › Tools › Electricity price when that's set).
- **Answers:** Energy a day (kWh) · Cost an hour · **Cost a day** · a week · a month (a year ÷ 12) · a year (365 days).
- **Note:** "A guide only: things with a thermostat, like a fridge or air conditioner, run only part of the time."

### 6.4 Trip cost (was Trip fuel cost) (`…Trip cost.png`)
- **Chips:** Petrol or diesel · Electric. **Petrol or diesel** is today's tool, unchanged. **Electric:** Distance · People sharing · One way / There and back · Use (kWh/100 km; kWh/100 miles in imperial) · Price (c a kWh, from the Electricity price setting when set).
- **Answers (Electric):** Power needed (kWh) · **Trip cost** · Each. Example: 340 km there and back, 16.5 kWh/100 km, 32.5c → 112.2 kWh, $36.47, $18.23 each between 2.
- **Note:** "A guide only: charging losses and public charger prices aren't in it."
- The mode id stays `fuel` (settings, shortcuts and Open in use it).

### 6.5 Paint and materials (Home and travel)
- **Chips:** Paint · Tiles and flooring · Concrete.
- **Paint:** Room length, width, height (m) · Take away for doors and windows (m², default 0) · Coats (default 2) · Include the ceiling (switch, off) · Covers (m² a litre, from the Paint covers setting, default 16). **Answers:** Area to paint (m²) · **Paint needed** (litres, rounded up to the next 0.1 L). Note: "Check the tin for how far it goes, and buy a little extra for touch-ups."
- **Tiles and flooring:** Length, width (m) · Tile size (mm × mm) · Extra for cuts (%, default 10) · Tiles in a box (optional). **Answers:** Area (m²) · **Tiles needed** (rounded up) · Boxes (when tiles in a box is typed).
- **Concrete:** Length, width (m) · Depth (mm, default 100) · One bag makes (m³, optional, "it's on the bag"). **Answers:** **Volume** (m³, 2 places) · Bags needed (rounded up, when one bag makes is typed).
- In imperial: feet, square feet, US gallons, cubic yards, inches.

### 6.6 Speed, distance and time (Home and travel)
- **Inputs:** Speed (km/h or mph) · Distance (km or miles) · Time (h, min, s). Leave one empty: it's worked out from the other two.
- **Answers:** the missing one (big) · Pace (min per km, or min per mile).
- **Note:** "Leave one box empty: it's worked out from the other two."

### 6.7 Ratio and scaling (Maths)
- **Chips:** Ratio · Aspect ratio · Scale.
- **Ratio:** a : b = c : ? (any one of the four left empty is solved).
- **Aspect ratio:** Width · Height → Ratio in lowest terms (1920 × 1080 → 16:9); New width → New height (or the other way).
- **Scale:** Amount · Scale by (a number like 1.5, or a percentage like 150%) → Scaled amount.

### 6.8 Statistics (Maths)
- **Input:** one big box "Numbers": separated by spaces, new lines or semicolons, plus commas where the region's decimal mark is a point. Paste works. Shows "12 numbers" under it.
- **Answers:** Count · Sum · **Mean (average)** · Median · Mode (or "None") · Smallest · Largest · Range · Standard deviation (sample) · Standard deviation (population). ⓘ explains sample and population in two lines.

### 6.9 Equations (Maths)
- **Chips:** Linear · Quadratic · Two unknowns.
- **Linear:** a x + b = c → x.
- **Quadratic:** a x² + b x + c = 0 → x₁ and x₂; "One answer" when they're the same; with no real answers, show them as "x = −1 ± 2i" and say "No real answers". a = 0: "That's not a quadratic: a can't be 0".
- **Two unknowns:** a₁x + b₁y = c₁ and a₂x + b₂y = c₂ → x and y; "No single answer: the lines are parallel or the same" when there isn't one.

### 6.10 Round cash to 5c (a setting)
- Settings › Tools › Money › **Round cash to 5c** (off). When on, GST adds a **Cash total** under With GST, and Tip and split adds **Cash total** and **Cash each**, rounded the Australian way: 1 or 2c down, 3 or 4c up to 5, 6 or 7c down to 5, 8 or 9c up.

## 7. Settings

### 7.1 The main page (`Designs/20261213 Plenty Calculator Settings main page.png`)

Built by `plenty-ui`'s shared main page, in the fixed order. Top bar: back arrow, "Settings", search bar "Search settings". Then the header card: icon, **Calculator**, "How numbers show, the converter, the tools and your history". No words under rows; accent icons; › on rows that open a page.

1. ~~Plenty Connect~~: skipped (no Plenty Connect)
2. **Your data · Backups · Recycle bin**
3. **Calculator** (label): **Numbers and keys · Converter · Tools**
4. ~~Notifications~~: hidden, none (new rule: hide when an app has none)
5. **Permissions**: shown only while something needs allowing (today: the camera, for scanning the other phone's code in Move); hidden when none
6. **Look and feel** (label): **Make it yours · Accessibility · Language and region · Format**
7. **Privacy and security**
8. ~~Advanced~~: none
9. **Help and About** (label): **Help · Send feedback · About**

### 7.2 Numbers and keys (`…Settings Numbers and keys.png`)
Header: "Numbers and keys" · "How answers show, what opens first, and your history".

| Section | Row | Values · default | Key | ⓘ / short line |
|---|---|---|---|---|
| Numbers | Angles | Degrees / Radians · **Degrees** | `degrees` | What sin, cos and tan take, and what their inverses give back. The Deg key changes it too. |
| | Decimal places | Auto, 0, 2, 4, 6, 8, 10 · **Auto** | `places` (−1 = Auto) | Auto shows as many as the answer needs, up to 10. |
| | Thousands marks | switch · **on** | `grouping` | Line: "1,284,000 or 1284000. The mark follows your region." |
| | Answers as fractions | switch · **off** | `fractions` | 0.75 shows as 3/4 when an answer is a fraction (bottom number up to 10,000). The a/b key changes it too. |
| | Fractions over 1 | Mixed (1 1/2) / Top-heavy (3/2) · **Mixed** | `mixed` | Shows only when Answers as fractions is on. |
| Keys | Open in | Where I left off / Basic / Scientific / Converter · **Where I left off** | `start_in` | Shortcuts, the widget and the tile open what they say. |
| | Vibrate on each key | switch · **on** | `vibrate` | A small tap you can feel as you type. |
| History | Keep history | switch · **on** | `keep_history` | Line: "The last 200 sums, on this phone". |
| | Clear history | red; value: how many unpinned sums | — | The dialog in §5.4. |

### 7.3 Converter (unchanged)
Header: "Converter" · "Currency rates, and your saved and recent conversions".
- **Currency:** Currency rates (switch; starts as "ask" until first used, then on or off; key `currency`, 0 ask / 1 on / 2 off; **protected**: an import can turn it off but never on) · Update the rates now (shows the rates' date; only when on) · the Frankfurter note.
- **Saved and recent:** Clear saved conversions (red; count; to the bin) · Clear recent conversions (count) · the units note (exact definitions; Australian cups 250 mL, tablespoons 20 mL; US and UK listed apart).

### 7.4 Tools (`…Settings Tools.png`)
Header: "Tools" · "The rates and prices the tools start from".

| Section | Row | Values · default | Key |
|---|---|---|---|
| Money | GST rate | a number box, 0 to 100 · **10%** | `gst_rate` |
| | Back to 10% | shows only when the rate isn't 10 | — |
| | Round cash to 5c (new) | switch · **off** · line "Adds a cash total to GST and Tip and split" | `cash_round` |
| Trip cost and power | Fuel prices in | Cents a litre / Dollars a litre · **Cents a litre** | `fuel_cents` |
| | Electricity price (new) | c a kWh · **Not set** · line "Power cost and electric trips start from it" | `power_price` |
| Paint and materials | Paint covers (new) | m² a litre · **16** · line "Check the tin: most cover 12 to 16 m²" | `paint_cover` |

Note at the foot: "Distances and amounts follow Settings › Format."

### 7.5 The shared pages, as they apply here
- **Your data:** Choose what to export (tick boxes: **History and pins · Memory · Saved and recent conversions · Settings**) · Choose what to import · Move to a new phone · the app's own format (§9) · On this phone: What's stored · Reset all settings (red). Reset leaves history, memory and conversions alone.
- **Backups (new):** Plenty Core's scheduled backups: daily or weekly to a folder the person picks, locked with the backup password, the newest 8 kept. No server copy (no Plenty Connect).
- **Recycle bin:** deleted sums, a cleared history and cleared saved conversions, each put back whole. 30 days.
- **Make it yours:** Widgets (Add the calculator widget · Add the Quick Settings tile · the shortcuts note), Theme, App colour, Accent, Same colours in every Plenty app, Widget style (§4 #13).
- **Privacy and security:** App lock · Hide from screenshots · then **Going online**: the **Currency rates** switch (the same setting as in Converter, so it can be checked and turned off from here) and today's text about the internet · Our promise.
- **Language and region / Format:** shared. The decimal and thousands marks come from the region; money uses Format's currency; distances use Format's units.
- **Help:** the repo's `#help`. **Send feedback:** shared. **About:** §4 #14.

## 8. The maths: rules the engine must keep

- **Exact decimals** for typing, + − × ÷, %, and every tool: 0.1 + 0.2 = 0.3; 1 − 0.9 − 0.1 = 0. Scientific functions (sin, ln, powers, roots) to at least 15 correct significant digits.
- **Percent:** "a + b%" and "a − b%" mean a ± (a × b ÷ 100): 200 + 10% = 220. "a × b%" and "a ÷ b%" use b ÷ 100. A % on its own is ÷ 100.
- **Answers as you type**, muted, before equals. **Carrying on:** after equals, an operator carries on from the answer ("0.3 +", with "Earlier: 0.1 + 0.2 = 0.3" above).
- **Showing numbers:** up to 15 significant digits; at 10¹⁵ and over, or under 10⁻⁹, as "1.5E20" (10 significant digits, "−" for minus). Rounding to a set number of places is the way people do it: 2.5 → 3, 2.345 → 2.35. Region marks for decimals and thousands.
- **Fractions:** when on, an answer that is a fraction with a bottom number up to 10,000 shows as one (0.75 → 3/4; 1.5 → 1 1/2, or 3/2 if top-heavy).
- **Problems, in words:** "Can't divide by 0" · "That has no answer" (0⁻¹ is divide by zero; √−1 has no answer) · "Too big to show" · "Finish the sum first". Paste: "What you copied isn't a number or a sum" · "That's too long to paste".
- **Limits:** 300 keys in a sum; 2,000 characters in a stored sum.
- **Number bases:** whole numbers, at least 64 bits signed.

## 9. Data: what's kept, the takeover, import and export

**What today's app keeps** (Android shared preferences; the takeover reads these once, checks them, and moves them into Plenty Core's store):

| File | Holds | Kept? |
|---|---|---|
| `plenty_calculator` | the settings in §7 (keys as listed), plus `mode` (on screen), `keys` (the sum on screen) and `f_<name>` typed values in tools and the converter (`conv_group`, `conv_input`, `conv_active`, `conv_from_<group>`, `conv_to_<group>`) | Settings: yes. `mode`, `keys`, `f_*`: this phone's own (`phoneOnly`), carried across on takeover, never exported |
| `plenty_calculator_data` | `memory` (a double stored as its raw 64-bit pattern; NaN means empty), `saved`, `recent` (JSON lists of "group\|from\|to", for example "length\|cm\|in") | Yes. Your data, not settings |
| `plenty_calculator_history` | `list`: JSON `[{sum, keys[], answer, at, pinned?}]`, newest first | Yes |
| `plenty_calculator_rates` | rates, date, fetched time | No: fetched again (only if currency was on) |
| `plenty_calculator_widget` | the widget's sum | This phone's own; carry it across |
| Shared bin entries | kinds `calc_sum`, `calc_history`, `calc_saved` | Plenty Core's bin takeover; keep these kinds so old entries can be put back |

- **Doubles become decimals** by their shortest form (0.30000000000000004 was never stored, because answers were tidied; 0.3 stays 0.3).
- **Unit and group ids stay exactly as today** (`length`, `cm`, `in`, `nmi` and the rest in today's `Units.kt`), because saved and recent conversions name them. Currency codes are ISO 4217.
- **Mode ids stay:** `basic`, `scientific`, `converter`, `gst`, `percent`, `split`, `dates`, `loan`, `unit_price`, `fuel`, `bases`. New: `pay`, `time`, `power`, `paint`, `speed`, `ratio`, `stats`, `equations`.
- **The app's own export format stays readable both ways:** `plenty-calculator-YYYY-MM-DD-HHmm.json`, `{"app":"calculator","history":[…],"memory":n,"saved":[…],"recent":[…]}`. Import checks every entry, refuses files over 5 MB ("That file is too big to be a Plenty Calculator history."), skips sums already there ("Nothing new: those sums are already in your history"), and says what it added ("Added 12 sums to your history"). Old files must import into the new app, and new files into 0.20.4.
- **Settings file:** the shared readable JSON. `currency` is protected (an import can turn it off, never on). Rules: `start_in` is "last" or a mode id; `gst_rate` is 0 to 100; `places` −1 to 10.
- **Limits:** history 200 plus pins; saved conversions 20; recent 8; rates file 2 MB; rates stale after 6 hours.

## 10. Inventory: the definition of done

Copy this into `docs/REWRITE.md` and tick each one off against the new app.

**Screens:** Basic · Scientific (portrait and sideways) · Switch to · History · Converter (with the currency ask) · GST · Percent and discount · Tip and split · Date maths (both kinds) · Loan and interest (Loan, Savings) · Unit price · Trip cost (both kinds) · Number bases · Pay · Time maths (both kinds) · Power cost · Paint and materials (three kinds) · Speed, distance and time · Ratio and scaling (three kinds) · Statistics · Equations (three kinds) · First open · Settings and every page in §7 · Recycle bin.

**Features (from the website listing, checked against the code):**
- [ ] One menu for everything, from the title (now the picker)
- [ ] Answers as you type
- [ ] Scientific: trig in degrees or radians, powers, roots, logs, factorials, π and e, memory keys; every key sideways
- [ ] Answers as fractions (a/b key and setting)
- [ ] Converter: 18 groups, type in either box, swap, save, recent, send to the calculator; Australian cups and 20 mL tablespoons; squares and acres
- [ ] Tools: GST (rate changeable), percent and discount, tip and split, date maths, loans and savings, unit price, trip cost, number bases
- [ ] History: searchable, pins, deleted sums to the bin for 30 days
- [ ] Copy and Paste: hold to copy, paste a number or sum, convert it
- [ ] Widget, tile, three shortcuts
- [ ] Percentages done properly (200 + 10% = 220)
- [ ] Offline; currency only once turned on; no Plenty Connect
- [ ] Your data: choose what to export or import, Move to a new phone by QR code over your own Wi-Fi
- [ ] Numbers the way the region writes them; money in Format's currency
- [ ] The shared privacy pieces (Standard §8 to §11 as they apply)
- [ ] For tinkerers: settings as readable JSON, What's stored
- [ ] **New:** Backups · Switch to · History screen · Pay · Time maths · Power cost · Trip cost Electric · Paint and materials · Speed, distance and time · Ratio and scaling · Statistics · Equations · Round cash to 5c · Electricity price and Paint covers settings

**Permissions:** vibrate; internet; the camera only if Move scans a code. Nothing else.

**Notifications:** none.

## 11. Crates

These are candidates. Test each on the Pixel 9a, run `cargo deny`, credit each in About and the README, and name them in the outline.

| Job | Crate | Licence | Notes |
|---|---|---|---|
| Exact decimals and scientific functions | `rust_decimal` with its `maths` feature | MIT | 28 to 29 significant digits; check that its sin, cos, tan, ln, exp and powers meet §8 against test vectors. If they fall short, work out only the scientific functions another way (our own series on `rust_decimal`, or `f64` rounded to 15 digits) and say which in the outline. Pure Rust. |
| Dates (Date maths, working days, Time maths) | `jiff` | MIT or Unlicense | Calendar-correct adding of months and years. Working days are our own code. Pure Rust. |
| Currency rates over https | `ureq` with `rustls` | MIT or Apache-2.0 | One GET, 2 MB cap, redirects followed safely. Use Plenty Core's network piece if it has one (rule 9). |
| JSON (export, import, rates) | `serde`, `serde_json` | MIT or Apache-2.0 | Probably already in Plenty Core. |
| Fractions, statistics, equations, number bases, the expression parser | our own code | — | Small and specific; no crate needed. |

## 12. For Plenty Core and the Plenty Connect chat

**Plenty Core first (Standard §17 rule 9), because other apps need them too:**
1. `plenty-ui` **mode picker**: the full-screen "Switch to" (§5.3), for any app that switches from its title.
2. `plenty-ui` **Settings**: Notifications hides when an app has none (like `hidePermissionsWhenNone`); the top bar holds the page title and search bar with the header card under them (main page and sub-pages); the Recycle bin page in the same style as other sub-pages.
3. `plenty-ui` **Make it yours**: Theme (Light / Dark / True black, default True black); App colour; Accent; Same colours in every Plenty app; Widget style; Names under the tabs hidden in apps with no bottom bar. Decide whether Style, Corners and Spacing stay (§15).
4. `plenty-ui` **tool screen pieces**: input card, Answers card (tap to copy), chips, stepper, time and date pickers, number boxes that take the region's mark.
5. Move to a new phone must never open a Plenty Connect join in an app with no Connect.

**For the Plenty Connect chat** (it owns the Standard, the layout sheet and the listings):
1. Standard §5.1: allow an app's own screen icons (like History) in the top bar, after sort and before ⋮. Add a note that History shows only where it applies.
2. Standard §8 and layout sheet page 4: Notifications hides when an app has none. Page 4 also says Permissions is hidden for Calculator, which isn't so while Move needs the camera: say "hidden when the app needs none".
3. Standard §19.6: note Declan's exception for Plenty Calculator (new tools in the rewrite release).
4. Standard §18 and the layout sheet's family table: Calculator's switching is a full-screen picker from the title.
5. `apps.py` and the website listing: add the new tools, Backups and Trip cost (Electric) to Calculator's feature list when 0.21.0 is released.

## 13. Order of work

1. **Outline** to Declan (crates, order, time); wait for go.
2. **Plenty Core gaps** in §12 first, each with tests, in a new Plenty Core release.
3. **The engine:** the maths in §8, with test vectors (every example in this handover, plus today's unit tests as a guide to the cases).
4. **Basic and Scientific**, the display, keys, memory, copy and paste.
5. **History screen** and the **Switch to** picker.
6. **Converter** and currency.
7. **The existing tools.**
8. **Settings**, every page in §7.
9. **Data:** the takeover (§9), export and import both ways, Backups, Move.
10. **Shell:** widget, tile, shortcuts.
11. **Check against the inventory (§10)** with every check green, before any new tool.
12. **The new tools** (§6) and the three new settings.
13. **Release 0.21.0 (beta)** when every check passes. Release note: "Rewritten in Rust on Plenty Core. Everything is where it was, with eight new tools: Pay, Time maths, Power cost, Paint and materials, Speed, distance and time, Ratio and scaling, Statistics and Equations. Trip cost now does electric cars, and there's an option to round cash to 5c." Then the wrap-up, STATUS and the card.

## 14. Checks

- **Unit tests** for the engine and every tool (the examples in §6 and §8 as vectors), the takeover, and import and export (old files in, new files read by the old app's rules).
- **Build, screens** (all six: phone, small phone, tablet, sideways, large text, dim dark); read every screenshot, because this is a first release on Plenty Core.
- **The calc check**, extended: 200 + 10% shows 220 before equals; 0.1 + 0.2 = 0.3; carrying on reads "0.3 +"; 1 ÷ 0 says "Can't divide by 0"; History shows the sums; **sideways mid-sum the sum stays, the answer still shows and Equals and History are there; after Android closes the app the sum is back and first open doesn't show** (today's bug, §4 #7); Switch to opens and each tool opens from it.
- **Takeover test:** install 0.20.4, add history with pins, memory, saved and recent conversions, a changed GST rate, currency on, a widget sum and items in the bin; update to the new app; everything is there and the rates are fetched again.
- **No household check** (nothing syncs).
- **Accessibility:** every key and icon spoken; 48dp targets; contrast (the accent tint keys pass 4.5:1 in all three themes); largest text with nothing cut off.

## 15. Still open

- **Make it yours extras:** today's Style, Corners and Spacing aren't in the Standard or the layout sheet. Nothing is lost in a rewrite, so keep them unless Declan says to drop them. It's a Plenty Core call that covers every app: ask Declan when that work starts.
- **Paint covers default 16 m² a litre** and **Hours a week 38** are sensible starting points; Declan can change them.
- **Today's first-open bug (§4 #7):** hold it for Declan's go on a fix to the Kotlin app, or leave it to the rewrite.

## 16. Pictures and where the files go

**Declan puts these in the inbox:**
- This handover → `/srv/plenty-inbox/4-Apps/Calculator/Handovers/`
- The updated card (`README.md`) → `/srv/plenty-inbox/4-Apps/Calculator/README.md` (replacing the old one)
- The pictures → `/srv/plenty-inbox/4-Apps/Calculator/Designs/`
- `20261212 Plenty Calculator rewrite handover 1.1.0.md` → `/srv/plenty-inbox/9-Old/`

**The pictures** (390 px wide at 2×, true black theme):

| Picture | Shows |
|---|---|
| `20261213 Plenty Calculator Basic.png` | Basic, title without the icon, AC in the accent tint (§5.1) |
| `20261213 Plenty Calculator Scientific.png` | Scientific, portrait (§5.2) |
| `20261213 Plenty Calculator Switch to.png` | The new picker (§5.3) |
| `20261213 Plenty Calculator History.png` | History as a screen (§5.4) |
| `20261213 Plenty Calculator First open.png` | First open, one screen (§5.7) |
| `20261213 Plenty Calculator Settings main page.png` | The main page in its fixed order (§7.1) |
| `20261213 Plenty Calculator Settings Numbers and keys.png` | A sub-page: header card, values, switches, short lines (§7.2) |
| `20261213 Plenty Calculator Settings Tools.png` | Tools settings with the three new rows (§7.4) |
| `20261213 Plenty Calculator Time maths.png` | New tool (§6.2) |
| `20261213 Plenty Calculator Pay.png` | New tool, and the pattern every tool follows (§5.6, §6.1) |
| `20261213 Plenty Calculator Trip cost.png` | Trip cost, Electric (§6.4) |

The live design canvas these came from is Declan's, in Claude ("Plenty Calculator design").
