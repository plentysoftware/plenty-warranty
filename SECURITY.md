# Security and privacy

Plenty Warranty is built on one rule: **your data is yours.** This page says exactly what that means, so you (or anyone)
can check it against the code.

## What it promises

- **No ads, no analytics, no tracking, no crash reporting, no account.** The app contains no advertising or
  analytics libraries and never talks to Plenty Apps or anyone else on its own.
- **Your data stays on the phone**, in the app's private storage, which other apps can't read.
- **No accidental cloud copies.** Android's cloud backup and device-to-device copy are switched off for the app
  (`allowBackup="false"` and `dataExtractionRules` excluding everything), so nothing ends up in Google's cloud.
  You move data yourself with *Move your data*, or through your own Plenty Connect server.
- **Encrypted when it leaves.** To a Plenty Connect server: every request is signed with a key made in the phone's
  hardware keystore (it can't be copied out), and the content is encrypted (P-256 key agreement, HKDF-SHA256,
  AES-256-GCM) to the server's key, which the phone checks against the fingerprint in the QR code. To another
  phone: encrypted with a one-time key that's only in the QR code, and only to a phone on the same Wi-Fi.
- **No plain http on the internet.** http:// is only used for addresses on your own network (192.168..., 10...,
  .local, Tailscale); anything going out to the internet must be https.
- **App lock**: fingerprint, PIN or pattern (Settings, Privacy and security). PINs and patterns are stored as a
  salted PBKDF2-SHA256 hash, not the PIN itself.
- **Hide from screenshots**: keeps the app out of screenshots, screen recordings and the recent-apps preview.
- **Only the permissions it needs**, each explained when it's asked for.
- **Settings files never hold secrets**: saving your settings to a file leaves out PINs, keys, tokens, passwords
  and server addresses.

## What it can't protect against

- Someone who has your unlocked phone, or a phone that's rooted or has malware with full access.
- What happens to data after you send it somewhere yourself (a file you share, an account you add).
- Your Plenty Connect server can read the household's data (that's how its web page shows it). It's encrypted on
  the server's disk, so a copied disk or backup can't be read without its key. See plenty-connect's SECURITY.md.

Receipts and other files are kept in the app's private storage; opening or sending one hands another app a copy from the cache, never the original. A Warracker password is used once to bring warranties across and never kept, and nothing on the Warracker server is changed.

**Find my product** opens only the shop page you give it (and its picture), over https: a plain http:// address on the
internet is made https://. It never goes to this phone or an address on your home network unless you typed or pasted
that address yourself, and then only to that one place: a page, a redirect or a picture can't send it anywhere else on
your network, and a link another app shares to Plenty Warranty is only read when it's out on the internet. Only web
addresses are read (never file:, content: and the like).

**Sync with your other phone** (Settings › Plenty Connect › Other ways to sync) goes only to the phone you paired with
a QR code, on your own Wi-Fi, encrypted; warranties kept on "This phone only" and ones other people share with you
never go. **Send to a phone nearby** sends one warranty to whoever scans its QR code, straight from phone to phone.
Files saved out from Your data (a spreadsheet, a backup, a PDF) aren't locked with your backup password: when one is
set, the app says so first (Choose what to export makes a locked file).

## Reporting a problem

Found a way to get at someone's data, or anything else that weakens the promises below? Please tell us privately
first: open a [security advisory](https://github.com/plentysoftware/plenty-warranty/security/advisories/new) on this repo
(only the maintainers can see it). Say what you found and how to repeat it. You'll get an answer within a week,
and credit in the release notes if you'd like it.

Please don't open a public issue for security problems until they're fixed.
