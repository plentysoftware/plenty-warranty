<p align="center">
  <img src="docs/icon.svg" width="112" alt="Plenty Warranty icon">
</p>

<h1 align="center">Plenty Warranty</h1>

<p align="center">
  <strong>Every warranty and receipt, with a reminder before it ends.</strong><br>
  Free and open source, for Android. Private by design: no account, no ads, no tracking.
</p>

<p align="center">
  <a href="https://github.com/plentysoftware/plenty-warranty/releases"><img alt="Beta version" src="https://img.shields.io/github/v/release/plentysoftware/plenty-warranty?include_prereleases&label=beta&color=ffcd00"></a>
  <img alt="Android 8.0 or newer" src="https://img.shields.io/badge/Android-8.0%2B-0B6E4F">
  <img alt="Licence: GPL-3.0" src="https://img.shields.io/badge/licence-GPL--3.0-0F1F3A">
  <img alt="No account, no ads, no tracking" src="https://img.shields.io/badge/no%20account%20·%20no%20ads%20·%20no%20tracking-grey">
</p>

<p align="center">
  <a href="https://github.com/plentysoftware/plenty-warranty/releases/latest"><img alt="Download the APK from GitHub" src="docs/badge-download-apk.svg" height="54"></a>
  <a href="https://plentysoftware.org/apps/warranty/#install"><img alt="Get it on F-Droid from the Plenty Apps repo" src="docs/badge-fdroid.svg" height="54"></a>
  <a href="https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/plentysoftware/plenty-warranty"><img alt="Get it on Obtainium" src="https://raw.githubusercontent.com/ImranR98/Obtainium/main/assets/graphics/badge_obtainium.png" height="62"></a>
</p>

<p align="center">
  <a href="#install">Get it</a> ·
  <a href="#what-it-does">What it does</a> ·
  <a href="#help">Help</a> ·
  <a href="#privacy">Privacy</a> ·
  <a href="SECURITY.md">Security</a> ·
  <a href="https://plentysoftware.org/apps/warranty/">Website</a> ·
  <a href="#part-of-plenty-apps">All Plenty apps</a>
</p>


<p align="center">
  <img src="https://plentysoftware.org/apps/warranty/shots/1.webp" width="200" alt="Plenty Warranty: main screen">
  <img src="https://plentysoftware.org/apps/warranty/shots/2.webp" width="200" alt="Plenty Warranty: Air fryer. Philips Essential XL. Ended. Ended 5 months ago">
  <img src="https://plentysoftware.org/apps/warranty/shots/3.webp" width="200" alt="Plenty Warranty: opened">
  <img src="https://plentysoftware.org/apps/warranty/shots/4.webp" width="200" alt="Plenty Warranty: main screen, dark">
</p>

Plenty Warranty keeps what you've bought, when, where from and how long it's covered, with the receipt, a photo and the manual, and reminds you before each warranty ends. Share them with the household through Plenty Connect, keep track of claims, and bring everything across from Warracker. Rebuilt in Rust from 0.21.0.

> **Beta.** Plenty Warranty is in beta (versions 0.x; the badge above shows the newest). It works and people use it every day, but expect the odd rough edge, and back up anything important. Releases are marked "(beta)".

## What it does

- **Warranties**: What it is, brand, model and serial numbers, where and when you bought it, the price, and how long it's covered (1 year to start with, the usual maker's warranty in Australia, or anything up to life). Ending soon, covered and ended, at a glance.
- **Find my product**: paste the shop's page for it (or share it from your browser) and the name, brand, model number, category, price, shop, picture and, when the page says, how long it's covered fill themselves in.
- **Scan a receipt**: take a photo with your camera app and Warranty finds the receipt's edges, straightens and cleans it, and keeps it as a picture or a PDF, several pages if you like. Or add the PDF from the email, photos, manuals and other documents.
- **Receipts on their own**: keep a receipt before you know which warranty it belongs to, see every receipt with its shop, date and price, and open photos and PDFs right in the app. Share a receipt to Plenty Warranty from any app.
- **Reminders**: 30 and 7 days before a warranty ends, and on the day, or whenever you like. Each warranty can have its own. The household's admins set everyone's starting point.
- **Claims**: When, the case number, how it's going and what happened, with its documents, a chase-up day with a nudge, and Add to calendar.
- **Widget, shortcuts and buttons**: an Ending soon widget, shortcuts for Add a warranty, Add a receipt and Find my product, and Start a claim or Add to calendar on a reminder.
- **Stats**: What's covered and what it's worth, what ends in the next 12 months, and by category, shop and whose.
- **Household sharing**: Keep one to yourself, share it with everyone, or with some people, each able to change it or only see it. Receipts come too.
- **Moves both ways**: From a Warracker server (with every file), Warracker's spreadsheet or any other, and out as a spreadsheet Warracker reads, a backup, or a list on paper (PDF). All of it in **Settings › Your data**.
- **Add to calendar**: the day a warranty ends. With Plenty Connect it goes straight onto your own calendar on your server, with a reminder before it; without it, into any calendar app on your phone.
- **Share with someone**: on Plenty Connect with the household or some people, or send a warranty with its receipts and claims to a phone nearby with a QR code (straight from phone to phone), or its details and files through any app.
- **Sync with your other phone**: no server needed. Pair two phones once with a QR code and your warranties, claims and every receipt stay in step over your Wi-Fi, encrypted, or through a folder you pick (Settings › Plenty Connect › Other ways to sync). Ones kept on "This phone only" stay out of it.
- **Plenty Connect**: sync and back up with your household's own server, over an encrypted link. Scan its QR code once and every Plenty app on the phone can join; an app installed later says Welcome back and joins with a tap. Syncs every 15 minutes (or as often as you pick) and a few seconds after you change something.
- **Your data**: choose what to export or import, with a tick box for each part (your settings too), or move everything to a new phone by QR code over Wi-Fi.
- **Make it yours** and **Accessibility**: its own colours or the Plenty Apps family colours, any colour from a wheel, corners, spacing, date format, light, dark or true black, text size, contrast and more.
- **Privacy and security**: App lock (fingerprint, PIN or pattern) and Hide from screenshots.
- **Send feedback**: email Plenty Software (no account needed) or report it on GitHub; the app and phone details go in only if you tick them.
- **For tinkerers**: export just your settings as a readable JSON file (**Settings › Your data › Choose what to export**), bring them into another phone, and see exactly what the app stores (**Your data › What's stored**).


> Paperless-ngx, for keeping receipts and manuals in your own Paperless-ngx, is coming in a later version.

## Install

| | |
|---|---|
| **F-Droid** (recommended) | Add the Plenty Apps repo: on your phone, open [https://plentysoftware.org/apps/warranty/](https://plentysoftware.org/apps/warranty/) and tap **Add the Plenty Apps repo**, or in F-Droid go to Settings → Repositories → + and paste the link below. Then search for Plenty Warranty. |
| **Obtainium** | [Add Plenty Warranty to Obtainium](https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/plentysoftware/plenty-warranty), or add `https://github.com/plentysoftware/plenty-warranty`. |
| **APK** | Download it from [Releases](https://github.com/plentysoftware/plenty-warranty/releases/latest). |

```
https://apps.plentysoftware.org/repo?fingerprint=DA44D65827E471D60B6237021C0DF362D208F990466E1C71A360FDCD469E2A87
```

Every Plenty app is signed with the same key, so all three give you exactly the same app. To check you have the
real thing (SHA-256):

- App signing certificate: `1A:5E:1A:45:D5:A3:11:F2:80:6E:65:D2:73:CE:D9:68:AE:A7:37:F7:D7:0C:9C:5C:8E:B4:BF:E6:2A:45:D8:3B`
- F-Droid repo key: `DA:44:D6:58:27:E4:71:D6:0B:62:37:02:1C:0D:F3:62:D2:08:F9:90:46:6E:1C:71:A3:60:FD:CD:46:9E:2A:87`

## Help

### Plenty Warranty

<details>
<summary><b>What's the quickest way to add a warranty?</b></summary>

Open the shop's page for it in your browser and share it to Plenty Warranty (or copy the link, tap **+** and **Paste link**). **Find my product** fills in the name, brand, model number, category, price, shop and a picture, and how long it's covered when the page says. Add the serial number and the receipt, check it over and save. No link? Type its name and tap **No link? Search the web for it**.

</details>

<details>
<summary><b>Find my product didn't fill everything in</b></summary>

It reads what the shop's page says about the product. Some shops say a lot, some very little, and a few only let a web browser in (then it says so). Anything it couldn't find stays empty for you to fill in, and it never writes over something you've typed. How long it's covered comes from the shop's page: check it against the box or the receipt. Only the page you give it (and its picture) is opened, from your phone.

</details>

<details>
<summary><b>Why does a new warranty start at 1 year?</b></summary>

That's the usual maker's warranty in Australia. Change it for everything new in **Settings › New warranties › Usual warranty**, or for one warranty on its own page. On a household server, an admin can set everyone's starting length (Settings › New warranties, or the server's web page); you can still pick your own.

</details>

<details>
<summary><b>How do I add a receipt or manual?</b></summary>

On a warranty, tap **+ receipt**, **+ photo** or **+ manual**: take a photo or pick a file (a PDF from an email, say). Or share it from any app to Plenty Warranty and pick which warranty it's for. Every file is on the **Receipts** tab.

</details>

<details>
<summary><b>When do reminders come?</b></summary>

30 and 7 days before a warranty ends, at 9 in the morning, to start with. Change them in **Settings › Notifications**, or for one warranty: open it and tap **Reminders**. If you're on a household server, its admins set everyone's starting point, and you can still pick your own.

</details>

<details>
<summary><b>How do I keep track of a claim?</b></summary>

Open the warranty and tap **Add a claim**: when you made it, the case number, what went wrong, and the emails or documents. Move it along (in progress, approved, resolved) as it goes. Open claims are on the **Claims** tab, and you get a nudge when one's been open a while.

</details>

<details>
<summary><b>How do I bring my warranties across from Warracker?</b></summary>

**Settings › Your data › From a Warracker server**: type its address and sign in, and every warranty comes across with its files and claims. The password is used once and never kept. A Warracker spreadsheet (or any other) works too: **A spreadsheet (.csv)**.

</details>

<details>
<summary><b>Where are import and export?</b></summary>

All together in **Settings › Your data**: Choose what to export and import, Move to a new phone, then bringing warranties in (Warracker, a spreadsheet, a backup) and saving them out (a spreadsheet, a backup, a PDF list).

</details>

<details>
<summary><b>Does the Australian Consumer Law cover me after the warranty ends?</b></summary>

It can. Under the Australian Consumer Law a product has to last a reasonable time for what it cost, which can be longer than the maker's warranty. Keep the receipt even after the warranty ends. This isn't legal advice: the ACCC's website explains it.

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

Still stuck? [Open an issue](https://github.com/plentysoftware/plenty-warranty/issues/new) or email [support@plentysoftware.org](mailto:support@plentysoftware.org).

## Build

Plenty Warranty is written in Rust on [Plenty Core](https://github.com/plentysoftware/plenty-core) (its screens in
[Slint](https://slint.dev)). GitHub Actions builds every APK (`.github/workflows/build.yml`); to build one yourself:

```
git clone --recurse-submodules https://github.com/plentysoftware/plenty-warranty
cd plenty-warranty
cargo test --workspace
(cd crates/app && cargo ndk --platform 26 -t arm64-v8a -o jniLibs build --release)
./gradlew -p android assembleDebug
```

## Credits

Built on [Warracker (what it does, written again)](https://github.com/sassanix/Warracker). Thank you to everyone who made them.

| Also uses | Licence |
|---|---|
| [Plenty Core](https://github.com/plentysoftware/plenty-core) | GPL-3.0 |
| [Slint](https://slint.dev/) | GPL-3.0 |

And the libraries in every Plenty app (Android Jetpack, Material Components, Glide, ZXing and more): [every one, with its licence](https://plentysoftware.org/apps/credits/).

## Privacy

No ads, no account, no analytics, no tracking. Your data stays on your phone, and on your own Plenty Connect server if you join one. Plenty Warranty only ever connects to: your Plenty Connect server (if you join one), your other phone on your own Wi-Fi (if you pair them), a phone nearby you send a warranty to, your Warracker server (once, when you bring warranties across), and for Find my product only the shop page you give it (and its picture), from your phone, the way a browser would, over https. It never goes to an address on your home network unless you typed it yourself.

## Part of Plenty Apps

<p align="center"><a href="https://plentysoftware.org/apps/"><img src="https://plentysoftware.org/apps/brand/plenty-apps-logo.svg" width="300" alt="Plenty Apps"></a></p>

<p align="center">A family of free, open-source, local-first Android apps. Private by design, open for anyone to
check, and built to keep working for years without anyone's cloud.</p>

<p align="center"><a href="https://plentysoftware.org/apps/talk/"><img src="https://plentysoftware.org/apps/brand/icons/talk.svg" width="52" alt="Plenty Talk" title="Plenty Talk"></a> <a href="https://plentysoftware.org/apps/phone/"><img src="https://plentysoftware.org/apps/brand/icons/phone.svg" width="52" alt="Plenty Phone" title="Plenty Phone"></a> <a href="https://plentysoftware.org/apps/messages/"><img src="https://plentysoftware.org/apps/brand/icons/messages.svg" width="52" alt="Plenty Messages" title="Plenty Messages"></a> <a href="https://plentysoftware.org/apps/contacts/"><img src="https://plentysoftware.org/apps/brand/icons/contacts.svg" width="52" alt="Plenty Contacts" title="Plenty Contacts"></a> <a href="https://plentysoftware.org/apps/calendar/"><img src="https://plentysoftware.org/apps/brand/icons/calendar.svg" width="52" alt="Plenty Calendar" title="Plenty Calendar"></a> <a href="https://plentysoftware.org/apps/notes/"><img src="https://plentysoftware.org/apps/brand/icons/notes.svg" width="52" alt="Plenty Notes" title="Plenty Notes"></a> <a href="https://plentysoftware.org/apps/to-do/"><img src="https://plentysoftware.org/apps/brand/icons/to-do.svg" width="52" alt="Plenty To Do" title="Plenty To Do"></a> <a href="https://plentysoftware.org/apps/clock/"><img src="https://plentysoftware.org/apps/brand/icons/clock.svg" width="52" alt="Plenty Clock" title="Plenty Clock"></a> <a href="https://plentysoftware.org/apps/calculator/"><img src="https://plentysoftware.org/apps/brand/icons/calculator.svg" width="52" alt="Plenty Calculator" title="Plenty Calculator"></a> <a href="https://plentysoftware.org/apps/voice-recorder/"><img src="https://plentysoftware.org/apps/brand/icons/voice-recorder.svg" width="52" alt="Plenty Voice Recorder" title="Plenty Voice Recorder"></a> <a href="https://plentysoftware.org/apps/wallet/"><img src="https://plentysoftware.org/apps/brand/icons/wallet.svg" width="52" alt="Plenty Wallet" title="Plenty Wallet"></a> <a href="https://plentysoftware.org/apps/music/"><img src="https://plentysoftware.org/apps/brand/icons/music.svg" width="52" alt="Plenty Music" title="Plenty Music"></a> <a href="https://plentysoftware.org/apps/recipes/"><img src="https://plentysoftware.org/apps/brand/icons/recipes.svg" width="52" alt="Plenty Recipes" title="Plenty Recipes"></a> <a href="https://plentysoftware.org/apps/files/"><img src="https://plentysoftware.org/apps/brand/icons/files.svg" width="52" alt="Plenty Files" title="Plenty Files"></a> <a href="https://plentysoftware.org/apps/weather/"><img src="https://plentysoftware.org/apps/brand/icons/weather.svg" width="52" alt="Plenty Weather" title="Plenty Weather"></a> <a href="https://plentysoftware.org/apps/gallery/"><img src="https://plentysoftware.org/apps/brand/icons/gallery.svg" width="52" alt="Plenty Gallery" title="Plenty Gallery"></a> <a href="https://plentysoftware.org/apps/mail/"><img src="https://plentysoftware.org/apps/brand/icons/mail.svg" width="52" alt="Plenty Mail" title="Plenty Mail"></a> <a href="https://plentysoftware.org/apps/maps/"><img src="https://plentysoftware.org/apps/brand/icons/maps.svg" width="52" alt="Plenty Maps" title="Plenty Maps"></a> <a href="https://plentysoftware.org/apps/plants/"><img src="https://plentysoftware.org/apps/brand/icons/plants.svg" width="52" alt="Plenty Plants" title="Plenty Plants"></a> <a href="https://plentysoftware.org/apps/camera/"><img src="https://plentysoftware.org/apps/brand/icons/camera.svg" width="52" alt="Plenty Camera" title="Plenty Camera"></a> <a href="https://plentysoftware.org/apps/budget/"><img src="https://plentysoftware.org/apps/brand/icons/budget.svg" width="52" alt="Plenty Budget" title="Plenty Budget"></a> <a href="https://plentysoftware.org/apps/connect/"><img src="https://plentysoftware.org/apps/brand/icons/connect.svg" width="52" alt="Plenty Connect" title="Plenty Connect"></a></p>

<p align="center"><a href="https://plentysoftware.org/apps/">See all the apps</a> · <a href="https://github.com/plentysoftware/plenty-apps">The shared code</a></p>

## Licence

GPL-3.0. See [LICENSE](LICENSE).
