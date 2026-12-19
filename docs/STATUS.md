# Plenty Warranty: status

## 0.22.0 released (19 Dec 2026)

- **Released:** https://github.com/plentysoftware/plenty-warranty/releases/tag/v0.22.0 (pre-release, beta), from `main` e2fc3e3, Release run 50452826863, on Plenty Core 0.33.0 (b75dbcd).
- **Signing:** all three APKs (arm64, armv7, x86_64) checked with `apksigner verify --print-certs`: SHA-256 `1a5e1a45d5a311f2806e65d273ced968aea737f7d70c9c5c8eb4bfe62a45d83b`, the family key.
- **F-Droid:** plenty-fdroid repo.yml 50454020857 green; https://apps.plentysoftware.org/repo/index-v1.json lists 0.22.0.
- **Website:** plentysoftware.org deploy.yml 50455720270 green; plentysoftware.org/apps/warranty/ shows 0.22.0.
- **Old releases:** 0.21.0 deleted; 0.21.1 kept as the fallback. Tags kept.

## Version

Released: **0.22.0 (beta)** (19 Dec 2026, `v0.22.0 at e2fc3e3`), on Plenty Core 0.33.0 (above). Before it: **0.21.1 (beta)** (15 Dec 2026, `v0.21.1 at 9c5f4e2`), VERSION_CODE 9 (APKs 91, 92, 93), on Plenty Core 0.16.1 (b3b67c8): four words that showed as their code names (Permissions, Allow notifications, a Your data line, Back) now use Plenty Core's words. Before it: **0.21.0 (beta), rewritten in Rust** (`v0.21.0 at 8326969`), on Plenty Core 0.16.0. Before it: 0.20.4 (beta), Kotlin.

## The Rust rewrite (branch `rust`)

- **15 Dec:** the outline (`docs/20261215 Plenty Warranty Rust outline 1.0.0.md`, also in the inbox) was written, and work went straight ahead on the family's earlier answers (Declan asleep, "keep flowing when the answers exist").
- **Part 1 (15 Dec, done):** the engine (`crates/warranty`, 111 tests), Plenty Core's pieces (branch `warranty-core`), the app logic (`crates/logic`: what's kept, the takeover, the changes with the bin, the daily check; 7 tests through a fake phone).
- **Part 2 (15 Dec, done):** Plenty Core's last pieces on `warranty-core` (`fetch_hop` for Find my product, `Pick::OpenMany`, `share_files`, `open_file`; Check now compiles the shell's Java); `crates/logic` finished (Plenty Connect's round, Your data and Backups, Other ways to sync, Warranty's Settings pages, the widget and shortcuts); `crates/app` with every screen of handover §5 to §7; `android/` (0.20.4's names, one APK per processor, 0.21.0 code 8); Build and Release as Wallet's; GitHub's Build green with three debug APKs.
- **Part 3 (15 Dec, the Pixel 9a check, done):** GitHub's debug APK checked on the Pixel (below); 14 things fixed, on `rust` and on Plenty Core's `warranty-core` (dcb3757, Check green; the submodule points at it). Screenshots (made-up data only) in `/srv/plenty-inbox/4-Apps/Warranty/20261215 Warranty 0.21.0 Pixel screenshots/`.
- **Done:** `warranty-core` merged and released as Plenty Core 0.16.0, the submodule moved to it, then Warranty 0.21.0 released (and 0.21.1 on Core 0.16.1).
- `docs/REWRITE.md` is the inventory (handover §10) with ticks.

## 0.22.0 (the alignment round, 18 Dec): on branch `rust`, not released

- **0.22.0 green (19 Dec):** release sha e2fc3e3 on Plenty Core v0.33.0 (b75dbcd), VERSION_CODE 10: Build 50425294144 and Screens 50425293813 (all six) on 9b0b92b, its code (e2fc3e3 adds a STATUS line only), Household 50446566818 (debug and release) on e2fc3e3. Sent to the coordinator to release.

- **0.22.0 ready:** (runs below).
- **Plenty Core v0.33.0 (19 Dec, e36211f, 8d2aaa5, 468f8c9):** the submodule at v0.33.0 (b75dbcd). Join Plenty Connect through Core's one flow (`join_glue!`, `ShellJoin`, `open_join` from first open and `Tapped::Join`; Warranty's own Use Plenty Connect? screen, paste dialog and join scanning deleted, Transfer's scan kept; a link from outside read with `JoinLink::read`); Help (`HelpScreen`) and Send feedback (`FeedbackScreen`); two columns on a tablet or sideways (a warranty beside the list); the window takes Back's focus back on every screen change; the privacy round through `plenty_shell::privacy_round` (Share privately and plain names now in Core's `share_files`); "Bringing them in…" and "Getting it ready…" before a bring-in and a send nearby; `ChoiceDialog`; debug builds signed with the family's debug key in the repo. Screens of 18 Dec stopped at Your data (What's stored, then Back) and called Transfer's Save to a folder "did nothing" (Warranty's password question, "No password"/"Protect it"): both are walker fixes in v0.33.0, noted and not worked round. Warranty has no Quick Settings tile (0.20.4 had none).
- **Plenty Core 0.32.0's list:** `Tapped::Move` and `Tapped::Open`; `sync_restoring`: Warranty keeps its own round, which already ran `client.restore` first; `tools/slint.sh` (Build, Release, Screens, `tools/build-rust.sh`); `GPL-3.0-only`; Choose a photo through `files::Pick::Image` (new beside Take a photo and Choose a file); `settings::App.export` (a password, no Plenty Connect details). The privacy round: Share privately and plain names on every file shared (`going_out`, at the one place files leave), offline mode, a proxy for Find my product and the Warracker lookup, What this app sent, Is this app genuine?
- **Phone click-through fixed:** Add a warranty asks What is it? first with "Only a name is needed" under it, then Find my product; no notification question straight after Save (Reminders says "Allow notifications so they reach you" and a tap asks); + Receipt, + Photo, + Manual, + Document are buttons, not switch-like chips. Left: the defaults a new warranty starts with (1 year, the usual reminders) are 0.20.4's and the Standard's, so they stay; the browser chooser seen once after Back then Claims wasn't seen again and no code path opens a link from the Claims tab (a warranty's web page now opens only from its own row); the picture's screen-reader name is the warranty's (it needs one); Join waits for Core 0.33.0.
- **Alignment findings (part 1 §0 and §6) fixed:** Help, Plenty Software, rows with lines, the dark icons' tint, Privacy last, Going online's words and wrapped rows (Core 0.32.0); the walk that stopped at What's stored (Core 0.31.2's walk) and a whole walk's time; STATUS's workflow line. Left: Choose what to export's Settings and Plenty Connect ticks stay held (below); `csv.rs` onto `plenty_backup::csv` is an idea for round 2 (Warranty's own guard is tested).

## Feature parity (0.22.0)

Against 0.20.4 (`v0.20.4`), the design handover and REWRITE.md.

- [x] Warranties: chips, search, five orders, groups, selecting (Archive, Share, Delete with Undo)
- [x] A warranty: its card, details, Reminders, receipts and files, claims, ⋮ (Archive, Add to calendar, Make a copy, Delete), Share (Plenty Connect, a phone nearby, details, files)
- [x] The web page in its details opens with a tap (0.20.4's `openUrl`; back in 0.22.0)
- [x] Add / Change warranty: every field, Find my product (paste, a shared link, a safe fetch, its picture), Search the web (now with the link box's words, and the way back said: back in 0.22.0)
- [x] Claims, the claim form, chase-up day, Add to calendar
- [x] Receipts and files: Scan a receipt, Take a photo, Choose a photo (new), Choose files, the viewer, files shared in
- [x] Stats; reminders and their notification buttons; the Ending soon widget and three shortcuts (new)
- [x] Import and export: a Warracker server, the spreadsheet both ways, the backup (with the bin), the list on paper, Transfer between devices; Plenty Connect; sync with another device; sync through a folder
- [x] Progress words for long jobs ("Bringing them in…", "Getting it ready…", 0.20.4's): said first, the work right after
- [x] Join Plenty Connect, Help and Send feedback (Core 0.33.0); a warranty beside the list on a tablet or sideways
- [ ] Your data's "saves everything as one file too, with your settings" note: left out while the export carries no settings (held below), as the note would promise what isn't there
- [ ] Choose what to export's Settings and Plenty Connect details ticks: needs Declan (held since 15 Dec; suggested: as Budget's, settings through Plenty Core's settings copy)
- Changed on purpose: Delete goes to the bin with Undo, no question (Standard, answer 36); the credits list each crate (handover §4 #16).

## Decisions made for Declan

- 15 Dec: workspace as Wallet's (0.21.0, GPL-3.0-or-later, `crates/warranty`, Plenty Core as a submodule). Engine crates: `jiff`, `serde_json`, `scraper`, `regex`, `zip` + `flate2` (pure Rust), `sha2`, `base64`. Reason: the outline; the family's choices (Standard §4.4).
- 15 Dec: prices are whole cents (`i64`), not `rust_decimal`. Reason: Standard §4.4 and the family answer 50. Records still hold a JSON number of dollars as 0.20.4 wrote them (`1149`, `1149.5`); amounts past the cent are rounded half up.
- 15 Dec (people may notice): no "Delete …?" questions: Delete (a warranty) and Delete claim go straight to the bin with "Moved to the bin · Undo", shared ones too (Plenty holds them). Reason: family answer 36, Standard §6.5; the handover's dialogs predate it.
- 15 Dec: leaving a form with changes asks "Save your changes?" · Save · Don't save (0.20.4 said "Save the changes?"). Reason: Standard §6.4 and handover §4 #7.
- 15 Dec: PDFs are shown with Android's `PdfRenderer` (the shell), not `hayro`; written with `pdf-writer` in Plenty Core. Reason: Standard §4.3 (Declan's yes); see Plenty Core's STATUS for the writer.
- 15 Dec: the claim nudge setting "Never" also silences chase-up day nudges (handover §8.2 "Never when N is 0"). A chase-up reminder's key is `<warranty id>:claim:<claim id>:follow:<date>`, and later rounds add `:<round>`.
- 15 Dec: a reminder's notification says the end day as "24 December" (handover §6.5), not with the year.
- 15 Dec: records are written with plain `/` (0.20.4's Android JSON wrote `\/`); every reader takes both. Reason: same data, no reader cares.
- 15 Dec: status colours lightened for true black (green #4CAF7A, amber #E0A030, red #F07060, blue #6FA8E8, grey #A0A0A0), each with its words. Reason: handover §5.1, Standard §5.2.
- 15 Dec: Plenty Core is pinned (submodule) at `warranty-core` ba9bec8, not a release, so the app logic can use the new pieces (files kept by hash, the scanner). It moves to the Plenty Core release that carries them before 0.21.0 goes out.
- 15 Dec: what's kept lives in Plenty Core's store (handover §9.1): collection `warranties`, each record's data in 0.20.4's shape with where it lives; claims and files in the bin in a collection of their own kept on this phone only (`warranty_bin`); settings, server state, reminders said, deletes and uploads in `warranty-app.json` beside the store. Records reach Plenty Connect through the engine's `sync` shapes, never the store's own sync source. Reason: 0.20.4's shapes on the server unchanged (protocol v1).
- 15 Dec: the takeover clears each file's old folder name once its file is in the store (the store knows it by hash); a file named but not on the phone keeps its hash and is fetched by the next sync. The old files stay untouched.
- 15 Dec (people may notice): a claim or file brought back from the bin brings its warranty back too when that's in the bin; a file whose warranty is gone for good comes back as a receipt on its own (handover §4 #9).
- 15 Dec: the backup file is named `plenty-warranty-YYYY-MM-DD.zip` (handover §9.4; 0.20.4 added the time).

- 15 Dec (part 2): what's kept lives in `files/warranty` (the store and `warranty-app.json`), beside 0.20.4's files, which stay untouched.
- 15 Dec (part 2, people may notice): the Ending soon widget is a new receiver, `EndingSoonWidget` (0.20.x had no widget); 0.20.4's `MainActivity` and `.SettingsEntry` names stay for the icon and Android's app-settings link.
- 15 Dec (part 2, people may notice): a reminder's Add to calendar button opens the app at the warranty and adds it there (Android's calendar chooser needs the app on screen); Archive is done in the notification without opening the app, as §6.5 says.
- 15 Dec (part 2): the daily check runs when the app opens and from an hourly background job; it only says anything after the hour chosen, each reminder once (0.20.4's keys).
- 15 Dec (part 2): What this app sends on Plenty Connect's page has two switches, "Warranties with their receipts, photos and claims" and "Reminders" (your reminder settings); both start on, as 0.20.4 sent both.
- 15 Dec (part 2): an admin is known from the server's `hello` (`you.person.admin`), as 0.20.4; the household's starting point is sent the moment an admin changes it ("Saving for the household…").
- 15 Dec (part 2): Find my product fetches through Plenty Core's `fetch_hop`; plain http only to the home address the person typed, every hop checked by the engine's rules. Its picture is kept as a Photo and the warranty's picture.
- 15 Dec (part 2): From a Warracker server fetches each warranty's claims too, and every file; the password is never kept (only the address and name, as 0.20.4).
- 15 Dec (part 2, people may notice): dates on cards, tiles and reminders read "24 December 2026" (the engine's words, as 0.20.4); dates in forms follow Language and region's format.
- 15 Dec (part 2): Send its files and sharing selected receipts use Plenty Core's new `share_files` (one share sheet); Open in another app uses `open_file`. PDFs in the viewer are drawn by Android's `PdfRenderer` from a copy in the app's cache.

- 15 Dec (part 3, people may notice): Choose what to export asks which kind of file (Backup, Spreadsheet, A list on paper), then goes on as that Save out row. Its Settings and Plenty Connect details ticks are held (below).
- 15 Dec (part 3, people may notice): a claim opened from the Claims tab goes back there after Back or Save (it went to its warranty); from a warranty it goes back to the warranty.
- 15 Dec (part 3, people may notice): a receipt on its own with no shop is titled with its file's name ("Receipt" was on every tile, the same as its badge).
- 15 Dec (part 3): Scan this photo keeps the photo and adds the scan beside it as a new receipt (nothing is lost; Remove the photo if it isn't wanted).
- 15 Dec (part 3): a PDF tile shows the PDF's first page, drawn once by Android's PdfRenderer from the kept file and kept by hash (handover §6.4).
- 15 Dec (part 3): Privacy's Going online lists the three places the app reaches (your Plenty Connect server, the shop page you give Find my product, the Warracker address you type), as notes: none of them can be switched off on its own. Plenty Core's line above them still says "Switch off any you don't want" (for the Plenty Core chat).
- 15 Dec (part 3): the app's screen is now plenty-shell's `PlentyActivity` (the manifest), which keeps a page or receipts shared while Warranty is already open; plain NativeActivity dropped them.
- 15 Dec (part 3, as every Rust app): About follows Plenty Core's family order (Version, Made by, Privacy, Licence, Source code, What's new, Credits), not the handover's "Privacy last"; the bottom bar's chosen tab has Plenty Core's light pill (Standard 3.1.0 look), not an accent-filled one.
- 17 Dec: the old Kotlin app/ removed on rust; main gets it at the next release. Screens now checks the Rust app with Plenty Core's screens check on the six screens, as Calendar and Camera do. Before the first start, tools/screens-before.sh has the made-up person allow screenshots (shared_prefs/Prefs.xml, taken over at the first start): until that's answered the app hides itself, so every picture was black (Price Tracker's find, 17 Dec); a broken step fails the check, and it adds the test data as before (tools/screens_seed.sh). The screens seed sets the Rust app's store (files/warranty) aside before writing 0.20.4's warranties.json, so the start takes the sample warranties over. Household keeps plenty-apps' shared check (its scenarios and the release build), whose one Gradle task, android/'s :app:checkDebug or :app:checkRelease, builds the Rust library for the emulator first (tools/build-rust.sh), as Files and Music do; its pictures are still black (it has no step before the first start). The root settings.gradle.kts, build.gradle.kts and gradle/libs.versions.toml went with app/ (the Rust build uses android/'s own); gradlew, gradle/wrapper and gradle.properties stay. tools/words.py read app/'s strings once; to run it again, take them from the old tag.
- 17 Dec, Declan ("all yes"): **every app's backup carries the bin.** The backup zip's `warranties.json` gets a `bin` list (each binned warranty, receipt, claim and file with the time it went in; 0.20.4 and older Rust builds ignore it) and the files only binned things name go under `files/bin/`; bringing a backup in puts them back in the bin with their times (a claim or file onto the warranty as it came back), never live, skipping ids already here and anything binned 30 days or more. Also: Screens pictures keep showing the app already set up for first open; the privacy round's design calls are accepted as in Plenty Core's STATUS.

## Checked on the Pixel 9a (15 Dec, part 3)

- **Works:** first open (one screen; Use Plenty Connect? not shown as Connect isn't joined for a debug build), Hide from screenshots on by default (shots black) and off; Settings in the family order ending Help, Send feedback (the phone's email chooser, cancelled), About and Plenty Software; Add a warranty with the pinned Save, Find my product on The Good Guys (typed and shared from another app: name, brand, model, category, shop, price, length, kind, picture as a Photo, web page); a warranty (top card, details, Reminders, tiles, claims, foot line, ⋮, Share's three ways); Claims with Open · Closed · All, a claim's chase-up day, its ⋮ Add to calendar (Android's chooser, cancelled), "Save your changes?" (Don't save · Cancel · Save); Receipts with its chips, Not on a warranty yet, Choose a file with two files and Which warranty?; Stats (tiles, still covered, 12 months, bars, archived foot); delete to the bin with Undo, Bring it back from the Recycle bin; Bring in a 0.20.4-shaped backup (7 warranties, files, claims) and a Warracker spreadsheet (3); A list on paper (PDF) saved and read.
- **Camera and scanner:** the camera app opens (after Allow too), a shot of a plain grey surface, edges found, a corner dragged, Turn, Whole photo, Add a page (camera again, Page 2 of 2), Take again (cancelled, pages kept), Keep: one straightened two-page PDF; a test receipt picture through Choose a file (kept as it is) then Scan this photo: its edges found exactly.
- **Viewer and sharing:** a photo, a PDF (Page 1 of 2 · pinch to zoom, from a file:// copy in the cache), a Word file (its card, Open in another app: Android's Open with, cancelled); share_files with one and three files (Android's share sheet, cancelled).
- **Reminders:** with At about 6:00 am, the daily check showed "Washing machine: warranty ends in 9 days" and the Television's, each with Start a claim and Add to calendar; those buttons' intents open a new claim on it, and the warranty with Android's calendar chooser. The three shortcuts (add, receipt, find) are set with their icons and each opens its place.
- **Fixed (on `rust` 59f3e8d and a7b0fdf, Plenty Core `warranty-core` 35f7aa2, f99b153, dcb3757):** Your data's two-line rows (Bring in ×3, Save out ×3) did nothing (Core's `Nav::tap`); a settings page opened scrolled to where the last one was (Core); a pasted link widened Add a warranty, which then scrolled sideways (Core's one-line `TextBox`); a gap in a dialog that's only its question (Core); a page shared to the open app was lost (Core's `PlentyActivity`, the app's manifest); Claims and Receipts chips all said "All"; PDF tiles had no first page; the camera app didn't open after Allow; Choose what to export went straight to a backup; a claim from the Claims tab went back to its warranty; date pickers started on yesterday before 10 am (UTC on Android); Going online showed the Add form's note; receipts on their own all titled "Receipt"; the warranty's top card squeezed to its pill's width.
- **Not checked, and why:** the update over 0.20.4 (a 0.20.4 debug build can't go beside Declan's real apps: it declares `org.plentysoftware.permission.FAMILY` and `SHARE_PAIR`, and each GitHub debug build has its own key, so 0.21.0's debug can't update over it; the takeover is covered by `crates/logic`'s tests). Archive from an ended reminder (its receiver isn't reachable from adb; `remind::button` is tested). The widget (Declan's home screen is off limits; its rows are tested). Plenty Connect (sync, Share on Plenty Connect, household admins), phone to phone, folder sync and From a Warracker server (no server or second phone for a debug build). JB Hi-Fi answered 429 (too many requests, from this laptop's own checks), Officeworks 404 (an old product): both shown in 0.20.4's words.
- `screens.yml` builds the Rust app (11ad463) and `household.yml` builds it through android/'s `:app:checkDebug` and `:app:checkRelease` (tools/build-rust.sh).

## Held (waiting for Declan's go)

- Choose what to export's **Settings** and **Plenty Connect details** ticks (handover §7.5): Warranty's exports (and Transfer between devices) carry the warranties, receipts and claims only, as 0.20.4's backup did; a settings file in them is new work.

## Open questions

- None.

## For the Plenty Core chat

- Part 3's fixes on `warranty-core` (dcb3757) are family-wide: two-line Settings rows act, settings pages open at their top, one-line text boxes never widen a form, title-only dialogs have no gap, and `PlentyActivity` keeps a new intent (`widget::took_new_intent`). Other Rust apps get them with the Plenty Core release; an app reads things shared while it's open only once its manifest names `org.plentysoftware.shell.PlentyActivity` and it asks `took_new_intent` on Resume (Wallet's manifest still names NativeActivity).
- Privacy's Going online intro says "Switch off any you don't want", but an app with notes only (Warranty, Wallet) has nothing to switch off.

- `warranty-core` released as Plenty Core 0.16.0 (dc95225); Warranty is on it.
- Part 2 will need from Plenty Core: a fetch step that may use plain http to the one home address the person typed and hands back the answer's content type (Find my product; `http::fetch_step` is https only), and a picker for several files at once (Choose a file, handover §3). Both go on `warranty-core` first.

## For the Plenty Connect chat

- Handover §12 (server): receipts in Download data as `receipts.json` (answer 53: nothing new on the web page), a claim's `followUp` where claims show. No protocol change.
