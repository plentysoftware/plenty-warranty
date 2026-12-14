# Plenty Warranty: status

## Version

Released: **0.20.4 (beta)**, Kotlin, on `main`. In the works: **0.21.0 (beta), rewritten in Rust** on branch `rust`.

## The Rust rewrite (branch `rust`)

- **15 Dec:** the outline (`docs/20261215 Plenty Warranty Rust outline 1.0.0.md`, also in the inbox) was written, and work went straight ahead on the family's earlier answers (Declan asleep, "keep flowing when the answers exist").
- **Part 1 (15 Dec, done):** the engine (`crates/warranty`, 111 tests), Plenty Core's pieces (branch `warranty-core`), the app logic (`crates/logic`: what's kept, the takeover, the changes with the bin, the daily check; 7 tests through a fake phone).
- **Part 2 (15 Dec, done):** Plenty Core's last pieces on `warranty-core` (`fetch_hop` for Find my product, `Pick::OpenMany`, `share_files`, `open_file`; Check now compiles the shell's Java); `crates/logic` finished (Plenty Connect's round, Your data and Backups, Other ways to sync, Warranty's Settings pages, the widget and shortcuts); `crates/app` with every screen of handover §5 to §7; `android/` (0.20.4's names, one APK per processor, 0.21.0 code 8); Build and Release as Wallet's; GitHub's Build green with three debug APKs.
- **Part 3:** Pixel 9a checks (see "Check first" below), Plenty Core released with Warranty's pieces and the submodule moved to it, then the release.
- `docs/REWRITE.md` is the inventory (handover §10) with ticks.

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

## Held (waiting for Declan's go)

- Nothing new: every part works as the family's earlier answers say.

## Check first (part 3, on the Pixel)

- The update over 0.20.4 with real data: warranties, files, claims, settings, App lock and the join all there; Sync now sends nothing twice.
- Scan a receipt (camera app → edges → Keep), Take a photo, Choose a file with several; the viewer (photo, PDF, a Word file → Open in another app).
- A reminder's buttons (Archive in place; Start a claim; Add to calendar), the widget (add, rows, +), the three shortcuts.
- Find my product on a few real shops; From a Warracker server; Bring in a backup made by 0.20.4.
- `screens.yml` and `household.yml` (main and `p*` branches only) still build the Kotlin app at the root, as Wallet's do: the shared workflows in plenty-apps don't take the Rust app yet.

## Open questions

- None.

## For the Plenty Core chat

- The pieces on `warranty-core` (see its STATUS) need a Plenty Core release before Warranty's app moves to it.
- Part 2 will need from Plenty Core: a fetch step that may use plain http to the one home address the person typed and hands back the answer's content type (Find my product; `http::fetch_step` is https only), and a picker for several files at once (Choose a file, handover §3). Both go on `warranty-core` first.

## For the Plenty Connect chat

- Handover §12 (server): receipts in Download data as `receipts.json` (answer 53: nothing new on the web page), a claim's `followUp` where claims show. No protocol change.
