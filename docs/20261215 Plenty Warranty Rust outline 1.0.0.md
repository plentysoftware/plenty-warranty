20261215 · Plenty Warranty Rust outline · 1.0.0

# Plenty Warranty in Rust: the outline

**For:** Declan. **From:** the build session, 15 December 2026. **Built from:** `Handovers/20261214 Plenty Warranty design handover 1.2.0.md`, the Standard 3.2.0, the layout sheet 2.2.0, the family review answers 1.0.0, and the released Rust apps (Wallet is the closest shape). Declan said to keep flowing through apps when the answers already exist, so work started straight after this was written, on the family's earlier answers. Anything that truly works differently and couldn't be decided is under "Held" in the repo's `docs/STATUS.md`, with the answer that was built.

## What gets built

Plenty Warranty 0.21.0 (beta): everything 0.20.4 does, on Plenty Core, plus the seven new things in the handover §6 (scanner, viewer, receipts on their own, shop · date · price on tiles, notification buttons, the Ending soon widget with three shortcuts, a claim's chase-up day with Add to calendar). Same app ID, key, icon, colours and channel ids; VERSION_CODE above 7; one APK per processor.

## The crates

| Crate | Where | What |
|---|---|---|
| `warranty` (the engine) | `crates/warranty` | Records (warranty, claim, file, the new receipt) read and written as 0.20.4 writes them, unknown fields kept; end dates, status, "Ends in" words; reminders (marks, said once, late days, claim nudges, chase-up keys); dates and amounts as people type them; Find my product (page reading, safe hops, warranty words, categories); Plenty Connect's record shapes (collection `warranties`, `prefs`, `defaults`, ids, refusals in words); phone-to-phone records; Warracker's facts (columns, API paths, claim words) and its mapping; spreadsheet both ways; the backup zip both ways (with `receipts.json`); Send to a phone nearby; the list on paper's rows; stats; the lists, chips, sorts and searches; the takeover of 0.20.4's files; the words (0.20.4's strings exactly, plus the handover's new ones). No screens, no phone calls. |
| `warranty-logic` | `crates/logic` | What's kept (Plenty Core's store), the takeover into it, every change people make, reminders through the shell, sync rounds with files, Your data, the widget and shortcuts, tested on the computer through a `Phone` trait with a fake (as Wallet). |
| `app` | `crates/app` | Slint screens on `plenty-ui` (part 2). |
| `android/` | | The shell's manifest, stubs for 0.20.4's activity names, one APK per processor (part 2). |

**Plenty Core pieces first** (branch `warranty-core`, from 0.15.0): the receipt scanner (edges found in Rust, drag the corners, Turn, Whole photo, Add a page, Take again, straightened and cleaned, the four per-app settings so Plenty Budget uses the same one, a hook for Budget's reader), the camera photo pick in the shell (the phone's camera app, no camera screen of our own), writing PDFs (the scans and the list on paper), files kept by hash with a size cap and thumbnails kept once, the receipt tiles and the viewer, "Save your changes?" for forms, the twelve icons Core lacks, sample screens, docs. Everything else the handover §12 lists is already in Core 0.15.0 (FormScreen with its pinned Save, chooser, pictures, PDF pages, notification buttons, list widgets, shortcuts, calendar's chooser, the bin, chips, selecting, charts, the header card's icon, TopBar's lines).

**Other people's crates** (each `cargo deny`-checked, credited in About and the README):

| Job | Crate | Licence | Note |
|---|---|---|---|
| Dates | `jiff` | MIT or Unlicense | The family's |
| JSON | `serde`, `serde_json` | MIT or Apache-2.0 | |
| Product pages | `scraper` (html5ever) | ISC, MIT or Apache-2.0 | The family's HTML reader |
| Patterns in page words | `regex` | MIT or Apache-2.0 | Warranty lengths, model numbers |
| Backup zip | `zip`, `flate2` | MIT, MIT or Apache-2.0 | As Plenty Core and Wallet |
| Hashes | `sha2`, `base64` | MIT or Apache-2.0 | As Plenty Core |
| Pictures, scanner | `image` (in Core) | MIT or Apache-2.0 | Already in Core; edges and straightening are our own code on it, so `imageproc` isn't needed |
| Writing PDFs | `pdf-writer` (in Core) | MIT or Apache-2.0 | Pure Rust, small; see decisions |
| Showing PDFs | Android's `PdfRenderer` (the shell) | | The Standard's allowed PDF reader (Declan's yes, 14 Dec), not `hayro` |
| Money | none | | Whole cents as `i64` (the Standard, answer 50), not `rust_decimal` |

Nothing wraps C or C++. HEIC stays "open in another app".

## Order

1. This outline; branch `rust`; the build workflow on GitHub (engine tests run there).
2. The engine with its tests and vectors from 0.20.4 (dates, money, end dates, words, reminders, Find my product's cases, CSV, backup, Warracker's mapping).
3. Plenty Core pieces on `warranty-core`, with tests, sample screens and docs; Core's Check green.
4. `crates/logic` (what's kept, the takeover, the `Phone` trait with a fake).
5. Part 2: the app crate (every screen in §5 and §7), `android/`, workflows, GitHub's APK.
6. Part 3: Pixel 9a checks; Plenty Core released with Warranty's pieces; then 0.21.0 (beta).

## How long

Part 1 (outline, engine, Core pieces, logic): about a day. Part 2 (screens, Android, workflows): about a day and a half. Part 3 (phone checks, fixes, release): about half a day, plus Declan's click-test.

## Decisions taken from the family's earlier answers (recorded in STATUS)

- Money in whole cents (Standard §4.4, answer 50), written in records as 0.20.4 wrote prices (a JSON number).
- No delete questions (answer 36, Standard §6.5): Delete warranty and Delete claim go straight to the bin with "Moved to the bin · Undo"; the handover's dialogs are dropped.
- Leaving a form with changes asks "Save your changes?" · Save · Don't save (Standard §6.4).
- PDFs are shown with Android's `PdfRenderer` (Standard §4.3), and written with `pdf-writer` in Plenty Core.
- Backups: once a day, newest 7 (answer 20). Screenshots off by default with the one-time question (answer 23). "Device" in pairing words (Core's `replaces`).
- Receipts on their own reach the server's Download data only, nothing new on the web page (answer 53).
