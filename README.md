<p align="center">
  <img src="docs/icon.svg" width="112" alt="Plenty Calculator icon">
</p>

<h1 align="center">Plenty Calculator</h1>

<p align="center">
  <strong>Sums, conversions and currency.</strong><br>
  Free and open source, for Android. Private by design: no account, no ads, no tracking.
</p>

<p align="center">
  <a href="https://github.com/plentysoftware/plenty-calculator/releases"><img alt="Beta version" src="https://img.shields.io/github/v/release/plentysoftware/plenty-calculator?include_prereleases&label=beta&color=ffcd00"></a>
  <img alt="Android 8.0 or newer" src="https://img.shields.io/badge/Android-8.0%2B-0B6E4F">
  <img alt="Licence: GPL-3.0" src="https://img.shields.io/badge/licence-GPL--3.0-0F1F3A">
  <img alt="No account, no ads, no tracking" src="https://img.shields.io/badge/no%20account%20·%20no%20ads%20·%20no%20tracking-grey">
</p>

<p align="center">
  <a href="https://github.com/plentysoftware/plenty-calculator/releases/latest"><img alt="Download the APK from GitHub" src="docs/badge-download-apk.svg" height="54"></a>
  <a href="https://plentysoftware.org/apps/calculator/#install"><img alt="Get it on F-Droid from the Plenty Apps repo" src="docs/badge-fdroid.svg" height="54"></a>
  <a href="https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/plentysoftware/plenty-calculator"><img alt="Get it on Obtainium" src="https://raw.githubusercontent.com/ImranR98/Obtainium/main/assets/graphics/badge_obtainium.png" height="62"></a>
</p>

<p align="center">
  <a href="#install">Get it</a> ·
  <a href="#what-it-does">What it does</a> ·
  <a href="#build">Build it</a> ·
  <a href="#help">Help</a> ·
  <a href="#privacy">Privacy</a> ·
  <a href="SECURITY.md">Security</a> ·
  <a href="https://plentysoftware.org/apps/calculator/">Website</a> ·
  <a href="#part-of-plenty-apps">All Plenty apps</a>
</p>


<p align="center">
  <img src="https://plentysoftware.org/apps/calculator/shots/1.webp" width="200" alt="Plenty Calculator: main screen">
  <img src="https://plentysoftware.org/apps/calculator/shots/2.webp" width="200" alt="Plenty Calculator: Switch to, every mode and tool">
  <img src="https://plentysoftware.org/apps/calculator/shots/3.webp" width="200" alt="Plenty Calculator: History">
  <img src="https://plentysoftware.org/apps/calculator/shots/4.webp" width="200" alt="Plenty Calculator: the converter, with currency">
</p>

Plenty Calculator is a clean calculator that grows into a full toolkit: Basic and Scientific, a converter with 18 kinds of units (currency included), and 16 everyday tools, from GST, tip and split and loans to pay, time maths, power cost, paint and statistics. Everything works offline; only currency goes online, and only once you turn it on. Rebuilt in Rust from 0.21.0, with everything it did before.

> **Beta.** Plenty Calculator is in beta (versions 0.x; the badge above shows the newest). It works and people use it every day, but expect the odd rough edge, and back up anything important. Releases are marked "(beta)".

## What it does

- **Switch to**: tap the name in the top bar for every mode and tool in one place, in groups, with a search and your recent ones first.
- **Answers as you type**: See the answer before you press equals.
- **Scientific**: Trig in degrees or radians, powers, roots, logs, factorials, π and e, plus memory keys (MC, MR, M+, M−). Turn your phone on its side and every key shows at once.
- **Answers as fractions**: 0.75 as 3/4, 1.5 as 1 1/2, with the a/b key or in settings.
- **Converter**: currency, length, weight, temperature, volume (Australian cups and 20 mL tablespoons), area (squares and acres), speed, time, data, internet speed, fuel use, power, energy, pressure, angle, force, torque and frequency. Type in either box, swap, save the ones you use, and send an answer to the calculator.
- **Tools**: GST (rate changeable in settings), percent and discount, tip and split, date maths (days between dates, working days, add or take away), loan repayments and savings, unit price (which pack is cheaper), trip cost (fuel or electric), and number bases (decimal, hex, binary, octal).
- **New tools**: Pay (hourly to yearly), Time maths (shift length, add up the week, add or take away hours), Power cost, Paint and materials (with tiles and concrete), Speed, distance and time, Ratio and scaling, Statistics, and Equations. Round cash to 5c is an option.
- **History**: Your past sums on their own screen, searchable, with pins for the ones you keep coming back to. Hold to choose several, then pin, copy or delete them. Deleted sums go to the recycle bin for 30 days.
- **Copy and Paste**: Hold the sum to copy the answer, paste a number or sum from anywhere, or convert it.
- **Widget, tile and shortcuts**: a working calculator on your home screen, a Quick Settings tile, and icon shortcuts to the converter, GST and tip and split.
- **Percentages done properly**: 200 + 10% is 220.
- **Offline**: Only currency goes online, only once you turn it on, and only for public exchange rates. Plenty Calculator doesn't sync and never joins Plenty Connect: there's nothing to sync.
- **Your data**: choose what to export (history, memory and saved conversions, your settings) to a file, or transfer everything between devices by QR code over your own Wi-Fi.
- **Backups**: daily or weekly to a folder you choose, locked with a password if you like; the newest 8 are kept.
- **Numbers the way your region writes them**: 1,284.5 in Australia, 1.284,5 in Germany, 1 284,5 in France (Settings › Language and region). Money in the tools uses the currency in Settings › Format.
- **Make it yours** and **Accessibility**: its own colours or the Plenty Apps family colours, any colour from a wheel, corners, spacing, light, dark or true black, text size, contrast and more. Add the widget or the Quick Settings tile from Make it yours.
- **Privacy and security**: App lock (fingerprint, PIN or pattern) and Hide from screenshots.
- **For tinkerers**: export just your settings as a readable JSON file (Your data › Choose what to export), bring them into another phone, and see exactly what the app stores.
- **Send feedback**: email Plenty Software (no account needed) or report it on GitHub; the app and phone details go in only if you tick them.

## Install

| | |
|---|---|
| **F-Droid** (recommended) | Add the Plenty Apps repo: on your phone, open [https://plentysoftware.org/apps/calculator/](https://plentysoftware.org/apps/calculator/) and tap **Add the Plenty Apps repo**, or in F-Droid go to Settings → Repositories → + and paste the link below. Then search for Plenty Calculator. |
| **Obtainium** | [Add Plenty Calculator to Obtainium](https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/plentysoftware/plenty-calculator), or add `https://github.com/plentysoftware/plenty-calculator`. |
| **APK** | Download it from [Releases](https://github.com/plentysoftware/plenty-calculator/releases/latest). |

```
https://apps.plentysoftware.org/repo?fingerprint=DA44D65827E471D60B6237021C0DF362D208F990466E1C71A360FDCD469E2A87
```

Every Plenty app is signed with the same key, so all three give you exactly the same app. To check you have the
real thing (SHA-256):

- App signing certificate: `1A:5E:1A:45:D5:A3:11:F2:80:6E:65:D2:73:CE:D9:68:AE:A7:37:F7:D7:0C:9C:5C:8E:B4:BF:E6:2A:45:D8:3B`
- F-Droid repo key: `DA:44:D6:58:27:E4:71:D6:0B:62:37:02:1C:0D:F3:62:D2:08:F9:90:46:6E:1C:71:A3:60:FD:CD:46:9E:2A:87`

## Help

### Plenty Calculator

<details>
<summary><b>Why doesn't it sync or back up to my server?</b></summary>

There's nothing worth syncing in a calculator, so it never joins Plenty Connect and your sums never leave the phone. Use **Settings › Your data** to take your history, memory, saved conversions and settings to another phone: **Choose what to export** saves a file, and **Transfer between devices** sends everything straight to the other phone over your Wi-Fi. For copies on a schedule, use **Settings › Backups**.

</details>

<details>
<summary><b>Does it go online?</b></summary>

For the internet, only for currency, and only once you turn it on (the first time you open Currency it asks, with **Turn on** and **Keep off**). It then fetches public exchange rates from [Frankfurter](https://frankfurter.dev): one HTTPS request, no account, nothing about you or your sums in it. The rates are kept on the phone so currency works offline, and they update when they're more than 6 hours old and you open Currency, or when you tap the rates line. Turn currency off in Settings, Converter, and the kept rates are deleted. A settings file or Transfer between devices can turn currency off but never on: going online is only ever your choice on that phone. (**Transfer between devices** talks to your other phone over your own Wi-Fi, encrypted, never through the internet.)

</details>

<details>
<summary><b>How do I switch to the converter or a tool?</b></summary>

Tap the name in the top bar (Basic, with a ▾) to open **Switch to**: Basic and Scientific, the Converter and every tool, in groups, with a search and your recent ones at the top. Settings, Numbers and keys, **Open in** picks what shows when you open the app. You can also hold the app icon for the converter, GST and tip and split.

</details>

<details>
<summary><b>How does the converter work?</b></summary>

Pick a kind of unit from the row at the top, then tap a unit's name to change it. Tap either box to type in it; the other one follows. ⇄ swaps the units, **Save this conversion** keeps it in the row of chips, with your recent ones beside it. From the calculator, hold the sum and tap **Convert this**.

</details>

<details>
<summary><b>How do the memory keys work?</b></summary>

In Scientific (or turned sideways): **M+** adds the number on screen to memory, **M−** takes it away, **MR** puts what's in memory into the sum, and **MC** empties it. An **M** on the display means memory holds something.

</details>

<details>
<summary><b>Can I change the GST rate?</b></summary>

Yes: Settings, Tools, GST rate. It's 10% (Australia's) to start with; set it to anything from 0 to 100% for another country's GST or VAT.

</details>

<details>
<summary><b>How do percentages work?</b></summary>

The way you'd expect: 200 + 10% is 220 (10% of 200 added on).

</details>

<details>
<summary><b>Where are the scientific keys?</b></summary>

Tap the name in the top bar and pick **Scientific**, or turn the phone on its side to see every key at once. Degrees or radians: the **Deg** key, or settings.

</details>

<details>
<summary><b>How do I copy an answer or paste a number?</b></summary>

Hold the sum to copy the answer, or paste a number or a whole sum from anywhere.

</details>

<details>
<summary><b>How much history does it keep?</b></summary>

The last 200 sums, on the phone only, plus any you pin (pinned sums stay at the top and aren't cleared). Tap one to use it again. Hold one to choose it, tap others to choose them too, then **Pin to the top**, **Copy** or **Delete** from the top bar. You can search them, and turn history off in settings. A deleted sum, or a cleared history, goes to **Settings › Recycle bin** for 30 days, where you can put it back.

</details>

<details>
<summary><b>Can I change decimal places or number grouping?</b></summary>

Yes: **Auto** shows as many decimal places as the answer needs (up to 10), or pick a fixed number. Grouping shows 1,284,000 rather than 1284000.

</details>

<details>
<summary><b>Can it use a decimal comma?</b></summary>

Yes: numbers follow your region (**Settings › Language and region**). Where a region writes 1.284,5, the decimal key shows a comma and answers are written that way. You can still type a point on a keyboard that only has one, and pasting 1.284,50 or 1,284.50 both work.

</details>

<details>
<summary><b>How do backups work?</b></summary>

**Settings › Backups**: choose a folder (on the phone, an SD card or a cloud folder your phone shows), then **Back up** daily or weekly, or tap **Back up now**. Each backup is the whole Export everything file; the newest 8 are kept. Turn on **Password for backups** and every backup is locked with it (it's kept sealed by your phone's secure hardware; forget it and those backups can't be opened). Bring one back with **Your data › Import**, or **Bring back a backup** when you first open the app.

</details>

<details>
<summary><b>How do I add up my shifts for the week?</b></summary>

Open **Time maths** (Switch to), work out a shift with Start, Finish and the unpaid break, then tap **Add to the week**. The **This week** card lists each shift with its day (tap a day to change it, hold it to remove it) and the **Week total**. **Start a new week** clears it. The week stays on this phone.

</details>

### Every Plenty app

The same in every app, so you only learn it once. Also on [the help page](https://plentysoftware.org/apps/help/).

**Getting started**

<details>
<summary><b>Is it really free? What's the catch?</b></summary>

There isn't one. Every Plenty app is free and open source (GPL-3.0): no ads, no account, no analytics, no tracking and nothing to pay for. The code is all on GitHub for anyone to read and check.

</details>

<details>
<summary><b>Do I need a server or an account?</b></summary>

No. Every app works fully on its own phone, offline. **Plenty Connect** is an optional server you can run at home so your phones and your household stay in step and backed up. Two phones of your own can also stay in step with no server at all (**Settings › Plenty Connect › Other ways to sync**). Nobody needs an account anywhere.

</details>

<details>
<summary><b>Which Android do I need?</b></summary>

Android 8 or newer, on any phone or tablet. No Google Play services needed, so they run on GrapheneOS, CalyxOS, /e/OS and LineageOS too.

</details>

<details>
<summary><b>How do I get updates?</b></summary>

If you installed from the [Plenty F-Droid repo](https://plentysoftware.org/apps/#install), F-Droid updates them for you. If you installed by hand from GitHub, download the newest APK from the app's releases and open it: it installs over the old one and keeps everything.

</details>

<details>
<summary><b>Why is it called "beta"?</b></summary>

Versions starting with 0 (like 0.20.0) are beta releases: they work, and people use them every day, but expect the odd rough edge and keep a backup of anything important. Version 1.0 means the app is finished and checked on real phones.

</details>

<details>
<summary><b>Android says the app is from an unknown source, or blocks a setting</b></summary>

That's normal for apps not from the Play Store. Allow your app store (or browser) to install apps when Android asks. On Android 13 and newer, some settings (like being the default phone app, or reading notifications) are blocked for side-loaded apps until you allow them: open **Settings › Apps ›** the app, tap the three dots at the top right, then **Allow restricted settings**, and confirm with your screen lock.

</details>

<details>
<summary><b>I had the apps before December 2026, and now there are two of each</b></summary>

The apps moved to Plenty Software, so each one has a new app ID (`org.plentysoftware.…`; it was `family.plenty.…`) and Android treats it as a new app. Install the new one, bring your things across (join Plenty Connect again, or **Move your data** in the old app and bring it in on the new one), check everything is there, then uninstall the old one. If you used the F-Droid repo, remove the old repo and add the new one: the fingerprint is the same.

</details>

**Your data**

<details>
<summary><b>Where is my data kept? Is any of it sent anywhere?</b></summary>

On your phone. It only leaves when you send it: to your own Plenty Connect server, your other phone if you pair them, an account you added (like Nextcloud or Jellyfin), or a person you share with. There is no analytics, crash reporting or advertising ID in any Plenty app.

</details>

<details>
<summary><b>How do I back up?</b></summary>

Open **Settings › Your data › Choose what to export**: tick what goes in (your data, your settings, your Plenty Connect details) and save one file, locked with a password if you like. Keep it somewhere safe, like a USB stick or a cloud folder. **Settings › Backups** makes automatic backups to a folder you pick. With Plenty Connect, your things are on your server too, and the server backs itself up every night.

</details>

<details>
<summary><b>How do I move to a new phone?</b></summary>

**With Plenty Connect:** install the apps on the new phone and join (scan the QR code in the Plenty Connect app and tap **Join all my apps**, or answer **Use Plenty Connect?** when an app starts for the first time). Everything of yours comes straight down.

**Without a server:** on the old phone, open **Settings › Your data › Move to a new phone**, and follow the steps on both phones. Both phones need the same Wi-Fi (or one phone's hotspot). It's encrypted and goes straight from phone to phone. Or save a file with **Choose what to export** on the old phone and bring it in with **Choose what to import** on the new one.

</details>

<details>
<summary><b>Can my two phones stay the same without a server?</b></summary>

Yes. In **Settings › Plenty Connect › Other ways to sync**, choose **Sync with your other phone** on both phones and scan the code one shows with the other (check both show the same six numbers). After that they stay in step whenever they're on the same Wi-Fi, encrypted from phone to phone. The last change wins, and something deleted on one phone goes to the other's recycle bin. **Sync through a folder** does the same through a folder both phones can see (a USB stick, Syncthing, a cloud folder), locked with a password. Each app's page says what it keeps in step.

</details>

<details>
<summary><b>Does bringing something in replace what I have?</b></summary>

No. Bringing things in always adds: anything with the same name is kept twice rather than written over, and nothing you have is removed. With **Choose what to import**, you tick exactly what comes back.

</details>

<details>
<summary><b>I deleted something by mistake</b></summary>

Look in **Settings › Recycle bin** (some apps have it in their menu too): deleted things wait there for 30 days. With Plenty Connect, an admin can also put back anything deleted in the last 30 days from **Recently deleted** on the server's web page or in the Plenty Connect app, and it comes back on every phone it was on.

</details>

<details>
<summary><b>What does the backup password do? I forgot it.</b></summary>

It locks every automatic backup (in **Settings › Backups**), so a copied backup is no use to anyone else. It's kept sealed by your phone's secure hardware. If you forget it, backups made with it can't be opened: nobody (us included) can get it back. Set a new one and make a fresh backup straight away.

</details>

**Plenty Connect (optional)**

<details>
<summary><b>How do I join my household's server?</b></summary>

Easiest: install the **Plenty Connect** app, scan the QR code from the server's web page (**Add a device**), then tap **Join all my apps**. Every Plenty app on the phone joins as you. Apps installed later ask **Use Plenty Connect?** when they start, or say **Welcome back**: one tap and they're in. You can also join one app on its own from its **Settings › Plenty Connect › Scan the QR code**.

</details>

<details>
<summary><b>How do I share something with my family?</b></summary>

Join Plenty Connect first. Then open the list, calendar, note, card or recipe and tap **Share** (**Who sees it**), and choose **Shared with family**: **Everyone in the household** or the people you pick, each able to edit or view only. (**On your account** keeps it to yourself on all your phones; **This phone only** keeps it off the server altogether.) You stay the owner: only you can change who it's shared with, or delete it. Taking a share away takes it off their phones. Without a server, **Share with someone** sends one thing to a phone nearby with a QR code, or through any app.

</details>

<details>
<summary><b>Something shared with me says "View only"</b></summary>

Whoever shared it chose view only. Ask them to change you to **Can edit**.

</details>

<details>
<summary><b>How do I stop syncing, or leave the server?</b></summary>

In the app's **Settings › Plenty Connect**: **Disconnect this app** stops only that app (your data stays on the server). **Leave the server** takes you off on every phone: choose to keep your data on the server, or have it deleted in 30 days. What's on your phones stays on your phones either way.

</details>

<details>
<summary><b>An app asks me to join again</b></summary>

From version 0.20.0 the link between phone and server must be encrypted, and phones that joined before Plenty Connect 0.2.0 can't do that. Scan a new code (the server's **Add a device**, or **Join all my apps** in the Plenty Connect app) and everything carries on: nothing on the phone or the server is lost.

</details>

<details>
<summary><b>Is it safe? Who can see my things on the server?</b></summary>

Only you, and the people you share with. The link between phone and server is encrypted (even at home), the data is encrypted on the server's disk, and each app signs every request with its own key. Admins run the server, but each person has their own space.

</details>

<details>
<summary><b>Where do I find the full guide?</b></summary>

The [Plenty Connect guide](https://github.com/plentysoftware/plenty-connect/blob/main/docs/guide.md) covers setting the server up, people and admins, passphrases, phones, sharing, backups, updates, Home Assistant and getting to it away from home.

</details>

**Settings and privacy**

<details>
<summary><b>Every app's settings are in the same order</b></summary>

On purpose: **Plenty Connect** (with **Other ways to sync**), **Your data**, **Backups** and the **Recycle bin**, then the app's own settings, **Notifications**, **Permissions**, **Make it yours**, **Accessibility**, **Language and region**, **Format**, **Privacy and security**, and **Help**, **Send feedback** and **About**. An app with real technical settings has **Advanced** just before Help; rows an app has nothing for aren't there (Plenty Calculator has no Plenty Connect). **Search settings** at the top finds any setting.

</details>

<details>
<summary><b>How do I lock the app?</b></summary>

Open **Settings › Privacy and security › App lock** and choose fingerprint or face, a PIN or a pattern, and how long it stays unlocked after you leave it. The PIN and pattern are kept on the phone as a salted hash. Turn on **Hide from screenshots** there too: it also blanks the app's preview in your recent apps.

</details>

<details>
<summary><b>What does the Permissions page show?</b></summary>

**Settings › Permissions** lists every permission the app uses, what it's for in plain words and whether it's allowed. Tap one to allow it, or to open Android's page for it. **App permissions** at the bottom opens all of them in Android's settings.

</details>

<details>
<summary><b>Where are units, dates and the 12 or 24-hour clock?</b></summary>

**Settings › Format**: units and measurements, currency, how dates are written, 12 or 24-hour time and the first day of the week. Each starts from your region (**Settings › Language and region**), and you can change any of them. They're the same setting in every Plenty app.

</details>

<details>
<summary><b>Can I copy my look and settings to another app or phone?</b></summary>

Yes: **Settings › Your data › Choose what to export**, tick only **Settings**, then bring the file in on the other phone with **Choose what to import**. It holds settings only (colours, layout, accessibility), never your data or anything secret. **Reset all settings** (**Your data › On this phone**) puts every setting back without touching your data or app lock.

</details>

<details>
<summary><b>Reminders or notifications come late, or not at all</b></summary>

Some phones close apps in the background to save battery. In the app's **Settings › Permissions**, allow notifications and **Alarms and reminders** if it lists them, and set battery use to **Unrestricted**. [dontkillmyapp.com](https://dontkillmyapp.com/) has steps for each phone brand.

</details>

**Problems and ideas**

<details>
<summary><b>The app closed unexpectedly</b></summary>

Sorry about that. The next time you open it, it says so and offers **Copy details**. Those details stay on your phone: nothing is sent anywhere. Paste them into **Settings › Send feedback** (email Plenty Software, or report it on GitHub) and we'll fix it.

</details>

<details>
<summary><b>How do I report a problem or suggest something?</b></summary>

**Settings › Send feedback**: **Email Plenty Software** (no account needed; tick the box to add the app and Android versions and the phone's model, and it shows exactly what goes in), or **Report on GitHub** (needs a GitHub account; everyone can see it). Or email [support@plentysoftware.org](mailto:support@plentysoftware.org) yourself. Security problems: please follow the app's **SECURITY.md** instead of a public issue.

</details>

<details>
<summary><b>Can I help?</b></summary>

Yes: report bugs, suggest ideas, or send a pull request. Every app builds with Android Studio from its GitHub repo (see **Build** on its page).

</details>

Still stuck? [Open an issue](https://github.com/plentysoftware/plenty-calculator/issues/new) or email [support@plentysoftware.org](mailto:support@plentysoftware.org).

## Build

All in Rust since 0.21.0 (`crates/calc`, the maths; `crates/app`, the screens on
[Plenty Core](https://github.com/plentysoftware/plenty-core)); `android/` only wraps it for Android. Raising `VERSION_NAME`
in `gradle.properties` on `main` makes a release.

```
git clone --recurse-submodules https://github.com/plentysoftware/plenty-calculator
cd plenty-calculator
cargo test                                   # the maths and its tests
cd crates/app && cargo ndk --platform 26 -t arm64-v8a -o jniLibs build --release && cd ../..
./gradlew -p android assembleDebug           # the app
```

Building the app needs Rust, cargo-ndk, the Android NDK and Slint's screen-reader branch (see
`.github/workflows/build.yml` for the exact steps).

## Credits

Built on [Fossify Commons](https://github.com/FossifyOrg/Commons) (GPL-3.0). Thank you to the Fossify team and everyone who worked on Simple Mobile Tools before them.

Currency rates from [Frankfurter](https://frankfurter.dev), an open-source service gathering central banks' reference rates.

And the libraries in every Plenty app (Android Jetpack, Material Components, Glide, ZXing and more): [every one, with its licence](https://plentysoftware.org/apps/credits/).

## Privacy

No ads, no account, no analytics, no tracking, and no Plenty Connect: Plenty Calculator sends nothing about you anywhere, and your sums stay on your phone. The only time it uses the internet is to fetch public currency rates from Frankfurter, and only once you turn currency on. **Transfer between devices** goes straight to your other phone over your own Wi-Fi, encrypted. The camera is only used to scan the other phone's code when you transfer between devices.

## Part of Plenty Apps

<p align="center"><a href="https://plentysoftware.org/apps/"><img src="https://plentysoftware.org/apps/brand/plenty-apps-logo.svg" width="300" alt="Plenty Apps"></a></p>

<p align="center">A family of free, open-source, local-first Android apps. Private by design, open for anyone to
check, and built to keep working for years without anyone's cloud.</p>

<p align="center"><a href="https://plentysoftware.org/apps/talk/"><img src="https://plentysoftware.org/apps/brand/icons/talk.svg" width="52" alt="Plenty Talk" title="Plenty Talk"></a> <a href="https://plentysoftware.org/apps/phone/"><img src="https://plentysoftware.org/apps/brand/icons/phone.svg" width="52" alt="Plenty Phone" title="Plenty Phone"></a> <a href="https://plentysoftware.org/apps/messages/"><img src="https://plentysoftware.org/apps/brand/icons/messages.svg" width="52" alt="Plenty Messages" title="Plenty Messages"></a> <a href="https://plentysoftware.org/apps/contacts/"><img src="https://plentysoftware.org/apps/brand/icons/contacts.svg" width="52" alt="Plenty Contacts" title="Plenty Contacts"></a> <a href="https://plentysoftware.org/apps/calendar/"><img src="https://plentysoftware.org/apps/brand/icons/calendar.svg" width="52" alt="Plenty Calendar" title="Plenty Calendar"></a> <a href="https://plentysoftware.org/apps/notes/"><img src="https://plentysoftware.org/apps/brand/icons/notes.svg" width="52" alt="Plenty Notes" title="Plenty Notes"></a> <a href="https://plentysoftware.org/apps/to-do/"><img src="https://plentysoftware.org/apps/brand/icons/to-do.svg" width="52" alt="Plenty To Do" title="Plenty To Do"></a> <a href="https://plentysoftware.org/apps/clock/"><img src="https://plentysoftware.org/apps/brand/icons/clock.svg" width="52" alt="Plenty Clock" title="Plenty Clock"></a> <a href="https://plentysoftware.org/apps/voice-recorder/"><img src="https://plentysoftware.org/apps/brand/icons/voice-recorder.svg" width="52" alt="Plenty Voice Recorder" title="Plenty Voice Recorder"></a> <a href="https://plentysoftware.org/apps/wallet/"><img src="https://plentysoftware.org/apps/brand/icons/wallet.svg" width="52" alt="Plenty Wallet" title="Plenty Wallet"></a> <a href="https://plentysoftware.org/apps/music/"><img src="https://plentysoftware.org/apps/brand/icons/music.svg" width="52" alt="Plenty Music" title="Plenty Music"></a> <a href="https://plentysoftware.org/apps/recipes/"><img src="https://plentysoftware.org/apps/brand/icons/recipes.svg" width="52" alt="Plenty Recipes" title="Plenty Recipes"></a> <a href="https://plentysoftware.org/apps/files/"><img src="https://plentysoftware.org/apps/brand/icons/files.svg" width="52" alt="Plenty Files" title="Plenty Files"></a> <a href="https://plentysoftware.org/apps/weather/"><img src="https://plentysoftware.org/apps/brand/icons/weather.svg" width="52" alt="Plenty Weather" title="Plenty Weather"></a> <a href="https://plentysoftware.org/apps/warranty/"><img src="https://plentysoftware.org/apps/brand/icons/warranty.svg" width="52" alt="Plenty Warranty" title="Plenty Warranty"></a> <a href="https://plentysoftware.org/apps/gallery/"><img src="https://plentysoftware.org/apps/brand/icons/gallery.svg" width="52" alt="Plenty Gallery" title="Plenty Gallery"></a> <a href="https://plentysoftware.org/apps/mail/"><img src="https://plentysoftware.org/apps/brand/icons/mail.svg" width="52" alt="Plenty Mail" title="Plenty Mail"></a> <a href="https://plentysoftware.org/apps/maps/"><img src="https://plentysoftware.org/apps/brand/icons/maps.svg" width="52" alt="Plenty Maps" title="Plenty Maps"></a> <a href="https://plentysoftware.org/apps/plants/"><img src="https://plentysoftware.org/apps/brand/icons/plants.svg" width="52" alt="Plenty Plants" title="Plenty Plants"></a> <a href="https://plentysoftware.org/apps/camera/"><img src="https://plentysoftware.org/apps/brand/icons/camera.svg" width="52" alt="Plenty Camera" title="Plenty Camera"></a> <a href="https://plentysoftware.org/apps/budget/"><img src="https://plentysoftware.org/apps/brand/icons/budget.svg" width="52" alt="Plenty Budget" title="Plenty Budget"></a> <a href="https://plentysoftware.org/apps/connect/"><img src="https://plentysoftware.org/apps/brand/icons/connect.svg" width="52" alt="Plenty Connect" title="Plenty Connect"></a></p>

<p align="center"><a href="https://plentysoftware.org/apps/">See all the apps</a> · <a href="https://github.com/plentysoftware/plenty-apps">The shared code</a></p>

## Licence

GPL-3.0. See [LICENSE](LICENSE).
