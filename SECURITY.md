# Security and privacy

Plenty Calculator is built on one rule: **your data is yours.** This page says exactly what that means, so you (or anyone)
can check it against the code.

## What it promises

- **No ads, no analytics, no tracking, no crash reporting, no account.** The app contains no advertising or
  analytics libraries and never talks to Plenty Apps or anyone else on its own.
- **Online only for currency, and only once you turn it on.** Plenty Calculator has the internet permission
  for one thing: fetching public exchange rates from `https://api.frankfurter.dev` (see `CalcRates.kt`). It isn't
  used until you tap **Turn on** in Currency. The request carries no account, no app name or version, and nothing
  about you or your sums; the answer is size-limited and checked before it's kept. Turning currency off deletes
  the kept rates, and a settings file or Move to a new phone can turn currency off but never on. The calculator
  never joins Plenty Connect, even if you scan a server's code in it, and other Plenty apps can't ask it to (its
  join-once and pair-once providers are left out of the app).
- **Your data stays on the phone**, in the app's private storage, which other apps can't read.
- **No accidental cloud copies.** Android's cloud backup and device-to-device copy are switched off for the app
  (`allowBackup="false"` and `dataExtractionRules` excluding everything), so nothing ends up in Google's cloud.
  You move data yourself with *Your data*.
- **Encrypted when it leaves.** Sent to another phone, your data is encrypted with a one-time key that's only in
  the QR code, and only goes to a phone on the same Wi-Fi.
- **No plain http on the internet.** http:// is only used for addresses on your own network (192.168..., 10...,
  .local, Tailscale); anything going out to the internet must be https.
- **App lock**: fingerprint, PIN or pattern (Settings, Privacy and security). PINs and patterns are stored as a
  salted PBKDF2-SHA256 hash, not the PIN itself.
- **Hide from screenshots**: keeps the app out of screenshots, screen recordings and the recent-apps preview.
- **Only the permissions it needs**, each explained when it's asked for: the internet (currency rates, and reaching
  your other phone on your own Wi-Fi in Move to a new phone), the camera (only to scan the other phone's code in Move
  to a new phone), vibration (key taps), and fingerprint or face for App lock. The Wi-Fi state and multicast
  permissions other Plenty apps use for Other ways to sync are taken out: the calculator has nothing to sync.
- **Settings files never hold secrets**: saving your settings to a file leaves out PINs, keys, tokens, passwords
  and server addresses.

## What it can't protect against

- Someone who has your unlocked phone, or a phone that's rooted or has malware with full access.
- What happens to data after you send it somewhere yourself (a file you share, an account you add).
- Frankfurter (or anyone between you and it) can see that your phone asked for exchange rates, and when. That's
  all it can see; it's the same request from every phone.

## Reporting a problem

Found a way to get at someone's data, or anything else that weakens the promises below? Please tell us privately
first: open a [security advisory](https://github.com/plentysoftware/plenty-calculator/security/advisories/new) on this repo
(only the maintainers can see it). Say what you found and how to repeat it. You'll get an answer within a week,
and credit in the release notes if you'd like it.

Please don't open a public issue for security problems until they're fixed.
