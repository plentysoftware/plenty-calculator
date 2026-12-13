<p align="center">
  <img src="docs/icon.svg" width="112" alt="Plenty Calculator icon">
</p>

<h1 align="center">Plenty Calculator</h1>

<p align="center">
  <strong>Sums, simply.</strong><br>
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
  <a href="https://apps.plentysoftware.org/calculator/#install"><img alt="Get it on F-Droid from the Plenty Apps repo" src="docs/badge-fdroid.svg" height="54"></a>
  <a href="https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/plentysoftware/plenty-calculator"><img alt="Get it on Obtainium" src="https://raw.githubusercontent.com/ImranR98/Obtainium/main/assets/graphics/badge_obtainium.png" height="62"></a>
</p>

<p align="center">
  <a href="#install">Get it</a> ·
  <a href="#what-it-does">What it does</a> ·
  <a href="#build">Build it</a> ·
  <a href="#help">Help</a> ·
  <a href="#privacy">Privacy</a> ·
  <a href="SECURITY.md">Security</a> ·
  <a href="https://apps.plentysoftware.org/calculator/">Website</a> ·
  <a href="#part-of-plenty-apps">All Plenty apps</a>
</p>


<p align="center">
  <img src="docs/screenshots/1-basic.png" width="200" alt="Plenty Calculator: The calculator">
  <img src="docs/screenshots/2-switch-to.png" width="200" alt="Plenty Calculator: Switch to: every mode and tool">
  <img src="docs/screenshots/3-history.png" width="200" alt="Plenty Calculator: History">
  <img src="docs/screenshots/4-converter.png" width="200" alt="Plenty Calculator: The converter, with currency">
  <img src="docs/screenshots/5-pay.png" width="200" alt="Plenty Calculator: Pay, one of the new tools">
  <img src="docs/screenshots/6-settings.png" width="200" alt="Plenty Calculator: Settings">
  <img src="docs/screenshots/7-make-it-yours.png" width="200" alt="Plenty Calculator: Make it yours">
</p>

Plenty Calculator is a clean calculator that grows into a full toolkit: Basic and Scientific, a converter with 18 kinds of units (currency included), and sixteen everyday tools, from GST, tip and split and loans to pay, time sheets, power costs, paint and statistics. Everything works offline; only currency goes online, and only once you turn it on.

Since 0.21.0 it's written in Rust on [Plenty Core](https://github.com/plentysoftware/plenty-core), the shared base every Plenty app is moving to. Everything is where it was, with your history, settings and widget carried across.

> **Beta.** Plenty Calculator is in beta (versions 0.x; the badge above shows the newest). It works and is used every day, but expect the odd rough edge, and back up anything important.

## What it does

- **Switch to**: tap the name in the top bar for a full-screen picker of Basic, Scientific, the Converter and every tool, with search and your recent ones.
- **Answers as you type**: See the answer before you press equals.
- **Scientific**: Trig in degrees or radians, powers, roots, logs, factorials, π and e, plus memory keys (MC, MR, M+, M−). Turn your phone on its side and every key shows at once.
- **Answers as fractions**: 0.75 as 3/4, 1.5 as 1 1/2, with the a/b key or in settings.
- **Converter**: currency, length, weight, temperature, volume (Australian cups and 20 mL tablespoons), area (squares and acres), speed, time, data, internet speed, fuel use, power, energy, pressure, angle, force, torque and frequency. Type in either box, swap, save the ones you use, and send an answer to the calculator.
- **Tools**: GST (rate changeable in settings), percent and discount, tip and split, date maths (days between dates, working days, add or take away), loan repayments and savings, unit price (which pack is cheaper), trip cost (petrol, diesel or electric), and number bases (decimal, hex, binary, octal).
- **New in 0.21.0**: Pay (hourly to yearly), Time maths (shift lengths, adding hours), Power cost, Paint and materials (paint, tiles, concrete), Speed, distance and time, Ratio and scaling, Statistics and Equations; and Round cash to 5c for GST and tip and split.
- **History**: Your past sums, searchable, with pins for the ones you keep coming back to. Deleted sums go to the recycle bin for 30 days.
- **Copy and Paste**: Hold the sum to copy the answer, paste a number or sum from anywhere, or convert it.
- **Widget, tile and shortcuts**: a working calculator on your home screen, a Quick Settings tile, and icon shortcuts to the converter, GST and tip and split.
- **Percentages done properly**: 200 + 10% is 220.
- **Offline**: Only currency goes online, only once you turn it on, and only for public exchange rates. Plenty Calculator doesn't sync and never joins Plenty Connect: there's nothing to sync.
- **Your data**: save your history, memory and conversions as a file (it opens in older versions too) and bring one back in, or transfer everything between devices by QR code over your own Wi-Fi.
- **Numbers the way your region writes them**: 1,284.5 in Australia, 1.284,5 in Germany, 1 284,5 in France (Settings › Language and region). Money in the tools uses the currency in Settings › Format.
- **Make it yours** and **Accessibility**: its own colours or the Plenty Apps family colours, any colour from a wheel, corners, spacing, light, dark or true black, text size, contrast and more. Add the widget or the Quick Settings tile from Make it yours.
- **Privacy and security**: App lock (fingerprint, PIN or pattern) and Hide from screenshots.
- **For tinkerers**: export just your settings as a readable JSON file (Your data › Choose what to export), bring them into another phone, and see exactly what the app stores.

## Install

| | |
|---|---|
| **F-Droid** (recommended) | Add the Plenty Apps repo: on your phone, open [https://apps.plentysoftware.org/calculator/](https://apps.plentysoftware.org/calculator/) and tap **Add the Plenty Apps repo**, or in F-Droid go to Settings → Repositories → + and paste the link below. Then search for Plenty Calculator. |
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

There's nothing worth syncing in a calculator, so it never joins Plenty Connect and your sums never leave the phone. Use **Settings › Your data** to take your history, memory, saved conversions and settings to another phone: **Choose what to export** saves a file, and **Move to a new phone** sends everything straight to the other phone over your Wi-Fi.

</details>

<details>
<summary><b>Does it go online?</b></summary>

For the internet, only for currency, and only once you turn it on (the first time you open Currency it asks, with **Turn on** and **Keep off**). It then fetches public exchange rates from [Frankfurter](https://frankfurter.dev): one HTTPS request, no account, nothing about you or your sums in it. The rates are kept on the phone so currency works offline, and they update when they're more than 6 hours old and you open Currency, or when you tap the rates line. Turn currency off in Settings, Converter, and the kept rates are deleted. A settings file or Move to a new phone can turn currency off but never on: going online is only ever your choice on that phone. (**Move to a new phone** talks to your other phone over your own Wi-Fi, encrypted, never through the internet.)

</details>

<details>
<summary><b>How do I switch to the converter or a tool?</b></summary>

Tap the name in the top bar (Basic, with a ▾). The menu lists Basic and Scientific, the Converter, then the tools. Settings, Numbers and keys, **Open in** picks what shows when you open the app. You can also hold the app icon for the converter, GST and tip and split.

</details>

<details>
<summary><b>How does the converter work?</b></summary>

Pick a kind of unit from the row at the top, then tap a unit's name to change it. Tap either box to type in it; the other one follows. ⇅ swaps the units, ☆ saves the conversion to the row at the top, and **Use in calculator** puts the answer into a sum. From the calculator, hold the sum and tap **Convert this**.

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

The last 200 sums, on the phone only, plus any you pin (pinned sums stay at the top and aren't cleared). Tap one to use it again; hold it to pin, copy or delete it. You can search them, and turn history off in settings. A deleted sum, or a cleared history, goes to **Settings › Recycle bin** for 30 days, where you can put it back.

</details>

<details>
<summary><b>Can I change decimal places or number grouping?</b></summary>

Yes: **Auto** shows as many decimal places as the answer needs (up to 10), or pick a fixed number. Grouping shows 1,284,000 rather than 1284000.

</details>

<details>
<summary><b>Can it use a decimal comma?</b></summary>

Yes: numbers follow your region (**Settings › Language and region**). Where a region writes 1.284,5, the decimal key shows a comma and answers are written that way. You can still type a point on a keyboard that only has one, and pasting 1.284,50 or 1,284.50 both work.

</details>

### Every Plenty app

The same in every app, so you only learn it once. Also on [the help page](https://apps.plentysoftware.org/help/).

**Getting started**

<details>
<summary><b>Is it really free? What's the catch?</b></summary>

There isn't one. Every Plenty app is free and open source (GPL-3.0): no ads, no account, no analytics, no tracking and nothing to pay for. The code is all on GitHub for anyone to read and check.

</details>

<details>
<summary><b>Do I need a server or an account?</b></summary>

No. Every app works fully on its own phone, offline. **Plenty Connect** is an optional server you can run at home so your phones and your household stay in step and backed up. Nobody needs an account anywhere.

</details>

<details>
<summary><b>Which Android do I need?</b></summary>

Android 8 or newer, on any phone or tablet. No Google Play services needed, so they run on GrapheneOS, CalyxOS, /e/OS and LineageOS too.

</details>

<details>
<summary><b>How do I get updates?</b></summary>

If you installed from the [Plenty F-Droid repo](https://apps.plentysoftware.org/), F-Droid (or Droid-ify, Neo Store) updates them for you. With Obtainium, use the **Add to Obtainium** button on each app's page. From GitHub, download the newest APK from the app's releases and open it: it installs over the old one and keeps everything.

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

On your phone. It only leaves when you send it: to your own Plenty Connect server, an account you added (like Nextcloud or Jellyfin), or a person you share with. There is no analytics, crash reporting or advertising ID in any Plenty app.

</details>

<details>
<summary><b>How do I back up?</b></summary>

Open **Settings › Your data**. **Choose what to export** saves one file with the parts you tick (your data, your settings and look), locked with a password if you like: keep it somewhere safe, like a USB stick or a cloud folder. Some apps (Notes, To Do and others) also make automatic backups to a folder you pick. With Plenty Connect, your things are on your server too, and the server backs itself up every night.

</details>

<details>
<summary><b>How do I move to a new phone?</b></summary>

**With Plenty Connect:** install the apps on the new phone and join (scan the QR code in the Plenty Connect app and tap **Join all my apps**, or answer **Use Plenty Connect?** when an app starts for the first time). Everything of yours comes straight down.

**Without a server:** on the old phone, open **Settings › Your data › Move to a new phone**. On the new phone, open the same app and do the same, then scan the old phone's code. Both phones need the same Wi-Fi (or one phone's hotspot). It's encrypted and goes straight from phone to phone. Or save a file on the old phone and bring it in on the new one.

</details>

<details>
<summary><b>Does bringing something in replace what I have?</b></summary>

No. Bringing things in always adds: anything with the same name is kept twice rather than written over, and nothing you have is removed. With **Export everything**, you tick exactly what comes back.

</details>

<details>
<summary><b>I deleted something by mistake</b></summary>

Look in the app's **Recycle bin** (in Settings, or the app's menu): deleted things wait there for 30 days. With Plenty Connect, an admin can also put back anything deleted in the last 30 days from **Recently deleted** on the server's web page or in the Plenty Connect app, and it comes back on every phone it was on.

</details>

<details>
<summary><b>What does the backup password do? I forgot it.</b></summary>

It locks every automatic backup, so a copied backup is no use to anyone else. It's kept sealed by your phone's secure hardware. If you forget it, backups made with it can't be opened: nobody (us included) can get it back. Set a new one and make a fresh backup straight away.

</details>

**Plenty Connect (optional)**

<details>
<summary><b>How do I join my household's server?</b></summary>

Easiest: install the **Plenty Connect** app, scan the QR code from the server's web page (**Add a device**), then tap **Join all my apps**. Every Plenty app on the phone joins as you. Apps installed later ask **Use Plenty Connect?** when they start, or say **Welcome back**: one tap and they're in. You can also join one app on its own from its **Settings › Plenty Connect › Scan the QR code**.

</details>

<details>
<summary><b>How do I share something with my family?</b></summary>

Join Plenty Connect first. Then open the list, calendar, note, card or recipe and tap **Share** (**Who sees it**), and choose **Shared with family**: **Everyone in the household** or the people you pick, each able to edit or view only. (**On your account** keeps it to yourself on all your phones; **This phone only** keeps it off the server altogether.) You stay the owner: only you can change who it's shared with, or delete it. Taking a share away takes it off their phones. Without a server, you can still send one thing to a phone nearby with a QR code.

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
<summary><b>Is it safe? Who can see my things on the server?</b></summary>

Only you, and the people you share with. The link between phone and server is encrypted (even at home), the data is encrypted on the server's disk, and each app signs every request with its own key. Admins run the server, but each person has their own space.

</details>

<details>
<summary><b>Where do I find the full guide?</b></summary>

The [Plenty Connect guide](https://github.com/plentysoftware/plenty-connect/blob/main/docs/guide.md) covers setting the server up, people and admins, passphrases, phones, sharing, backups, updates, Home Assistant and getting to it away from home.

</details>

**Settings and privacy**

<details>
<summary><b>How do I lock the app?</b></summary>

Open **Settings › Privacy and security › App lock** and choose fingerprint or face, a PIN or a pattern, and how long it stays unlocked after you leave it. The PIN and pattern are kept on the phone as a salted hash. Turn on **Hide from screenshots** there too: it also blanks the app's preview in your recent apps.

</details>

<details>
<summary><b>Every app's settings are in the same order</b></summary>

On purpose, in the same order in every app: **Plenty Connect** (apps that sync), **Your data**, **Backups** and **Recycle bin**, the app's own settings, **Notifications**, **Permissions**, **Make it yours**, **Accessibility**, **Language and region** and **Format**, **Privacy and security**, then **Help**, **Send feedback** and **About**. Rows an app has nothing for aren't there (Plenty Calculator has no Plenty Connect, Backups or Notifications). **Search settings** at the top finds any setting.

</details>

<details>
<summary><b>Can I copy my look and settings to another app or phone?</b></summary>

Yes: **Settings › Your data › Choose what to export**, tick only **Settings**, then bring the file in on the other phone (**Choose what to import**). It holds settings only (colours, layout, accessibility), never your data or anything secret. **Reset all settings** (Your data, at the bottom) puts every setting back without touching your data or app lock.

</details>

<details>
<summary><b>Reminders or notifications come late, or not at all</b></summary>

Some phones close apps in the background to save battery. In the app's settings, allow **Alarms and reminders** if it asks, turn notifications on, and set the app's battery use to **Unrestricted** (**Settings › Apps ›** the app **› Battery**). [dontkillmyapp.com](https://dontkillmyapp.com/) has steps for each phone brand.

</details>

**Problems and ideas**

<details>
<summary><b>The app closed unexpectedly</b></summary>

Sorry about that. The next time you open it, it says so and offers **Copy details**. Those details stay on your phone: nothing is sent anywhere. Paste them into **Settings › Send feedback** (email Plenty Software, or report it on GitHub) and we'll fix it.

</details>

<details>
<summary><b>How do I report a problem or suggest something?</b></summary>

Open an issue on the app's GitHub page (**Issues › New issue**): say what you did, what you expected and what happened, with your app and Android versions. Or email [support@plentysoftware.org](mailto:support@plentysoftware.org). Security problems: please follow the app's **SECURITY.md** instead of a public issue.

</details>

<details>
<summary><b>Can I help?</b></summary>

Yes: report bugs, suggest ideas, or send a pull request. Every app builds with Android Studio from its GitHub repo (see **Build** on its page).

</details>

Still stuck? [Open an issue](https://github.com/plentysoftware/plenty-calculator/issues/new) or email [support@plentysoftware.org](mailto:support@plentysoftware.org).

## Build

All in Rust (`crates/calc`, the maths; `crates/app`, the screens on Plenty Core); `android/` only wraps it for Android.

```
git clone --recurse-submodules https://github.com/plentysoftware/plenty-calculator
cd plenty-calculator
cargo test                                   # the maths and its tests
cd crates/app && cargo ndk -t arm64-v8a -o jniLibs build --release && cd ../..
./gradlew -p android assembleDebug           # the app
```

Building the app needs Rust, cargo-ndk, the Android NDK and Slint's screen-reader branch (see `.github/workflows/build.yml` for the exact steps).

## Credits

Built in Rust on [Plenty Core](https://github.com/plentysoftware/plenty-core), with [Slint](https://slint.dev) for the screens, [rust_decimal](https://github.com/paupino/rust-decimal) for exact sums, [jiff](https://github.com/BurntSushi/jiff) for dates, and [serde_json](https://github.com/serde-rs/json). Versions before 0.21.0 were built on Fossify Commons: thank you to the Fossify team and everyone who worked on Simple Mobile Tools before them.

Currency rates from [Frankfurter](https://frankfurter.dev), an open-source service gathering central banks' reference rates.

And the libraries in Plenty Core: [every one, with its licence](https://github.com/plentysoftware/plenty-core#thanks).

## Privacy

No ads, no account, no analytics, no tracking, and no Plenty Connect: Plenty Calculator sends nothing about you anywhere, and your sums stay on your phone. The only time it uses the internet is to fetch public currency rates from Frankfurter, and only once you turn currency on. **Transfer between devices** goes straight to your other device over your own Wi-Fi, encrypted. The camera is only used to scan the other phone's code when you move to a new phone.

## Part of Plenty Apps

<p align="center"><a href="https://apps.plentysoftware.org/"><img src="https://apps.plentysoftware.org/brand/plenty-apps-logo.svg" width="300" alt="Plenty Apps"></a></p>

<p align="center">A family of free, open-source, local-first Android apps. Private by design, open for anyone to
check, and built to keep working for years without anyone's cloud.</p>

<p align="center"><a href="https://apps.plentysoftware.org/talk/"><img src="https://apps.plentysoftware.org/brand/icons/talk.svg" width="52" alt="Plenty Talk" title="Plenty Talk"></a> <a href="https://apps.plentysoftware.org/phone/"><img src="https://apps.plentysoftware.org/brand/icons/phone.svg" width="52" alt="Plenty Phone" title="Plenty Phone"></a> <a href="https://apps.plentysoftware.org/messages/"><img src="https://apps.plentysoftware.org/brand/icons/messages.svg" width="52" alt="Plenty Messages" title="Plenty Messages"></a> <a href="https://apps.plentysoftware.org/contacts/"><img src="https://apps.plentysoftware.org/brand/icons/contacts.svg" width="52" alt="Plenty Contacts" title="Plenty Contacts"></a> <a href="https://apps.plentysoftware.org/calendar/"><img src="https://apps.plentysoftware.org/brand/icons/calendar.svg" width="52" alt="Plenty Calendar" title="Plenty Calendar"></a> <a href="https://apps.plentysoftware.org/notes/"><img src="https://apps.plentysoftware.org/brand/icons/notes.svg" width="52" alt="Plenty Notes" title="Plenty Notes"></a> <a href="https://apps.plentysoftware.org/to-do/"><img src="https://apps.plentysoftware.org/brand/icons/to-do.svg" width="52" alt="Plenty To Do" title="Plenty To Do"></a> <a href="https://apps.plentysoftware.org/clock/"><img src="https://apps.plentysoftware.org/brand/icons/clock.svg" width="52" alt="Plenty Clock" title="Plenty Clock"></a> <a href="https://apps.plentysoftware.org/voice-recorder/"><img src="https://apps.plentysoftware.org/brand/icons/voice-recorder.svg" width="52" alt="Plenty Voice Recorder" title="Plenty Voice Recorder"></a> <a href="https://apps.plentysoftware.org/wallet/"><img src="https://apps.plentysoftware.org/brand/icons/wallet.svg" width="52" alt="Plenty Wallet" title="Plenty Wallet"></a> <a href="https://apps.plentysoftware.org/music/"><img src="https://apps.plentysoftware.org/brand/icons/music.svg" width="52" alt="Plenty Music" title="Plenty Music"></a> <a href="https://apps.plentysoftware.org/recipes/"><img src="https://apps.plentysoftware.org/brand/icons/recipes.svg" width="52" alt="Plenty Recipes" title="Plenty Recipes"></a> <a href="https://apps.plentysoftware.org/files/"><img src="https://apps.plentysoftware.org/brand/icons/files.svg" width="52" alt="Plenty Files" title="Plenty Files"></a> <a href="https://apps.plentysoftware.org/weather/"><img src="https://apps.plentysoftware.org/brand/icons/weather.svg" width="52" alt="Plenty Weather" title="Plenty Weather"></a> <a href="https://apps.plentysoftware.org/warranty/"><img src="https://apps.plentysoftware.org/brand/icons/warranty.svg" width="52" alt="Plenty Warranty" title="Plenty Warranty"></a> <a href="https://apps.plentysoftware.org/gallery/"><img src="https://apps.plentysoftware.org/brand/icons/gallery.svg" width="52" alt="Plenty Gallery" title="Plenty Gallery"></a> <a href="https://apps.plentysoftware.org/mail/"><img src="https://apps.plentysoftware.org/brand/icons/mail.svg" width="52" alt="Plenty Mail" title="Plenty Mail"></a> <a href="https://apps.plentysoftware.org/maps/"><img src="https://apps.plentysoftware.org/brand/icons/maps.svg" width="52" alt="Plenty Maps" title="Plenty Maps"></a> <a href="https://apps.plentysoftware.org/plants/"><img src="https://apps.plentysoftware.org/brand/icons/plants.svg" width="52" alt="Plenty Plants" title="Plenty Plants"></a> <a href="https://apps.plentysoftware.org/connect/"><img src="https://apps.plentysoftware.org/brand/icons/connect.svg" width="52" alt="Plenty Connect" title="Plenty Connect"></a></p>

<p align="center"><a href="https://apps.plentysoftware.org/">See all the apps</a> · <a href="https://github.com/plentysoftware/plenty-apps">The shared code</a></p>

## Licence

GPL-3.0. See [LICENSE](LICENSE).
