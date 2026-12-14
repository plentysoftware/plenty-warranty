# Plenty Warranty: status

## Version

Released: **0.20.4 (beta)**, Kotlin, on `main`. In the works: **0.21.0 (beta), rewritten in Rust** on branch `rust`.

## The Rust rewrite (branch `rust`)

- **15 Dec:** the outline (`docs/20261215 Plenty Warranty Rust outline 1.0.0.md`, also in the inbox) was written, and work went straight ahead on the family's earlier answers (Declan asleep, "keep flowing when the answers exist").
- **Part 1 (15 Dec):** the engine (`crates/warranty`), Plenty Core's pieces (branch `warranty-core`), the app logic (`crates/logic`).
- **Part 2:** the app crate (`crates/app`), `android/`, the workflows, GitHub's APK. **Part 3:** Pixel 9a checks, then the release.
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

## Held (waiting for Declan's go)

- Nothing new: every part works as the family's earlier answers say.

## Open questions

- None.

## For the Plenty Core chat

- The pieces on `warranty-core` (see its STATUS) need a Plenty Core release before Warranty's app moves to it.

## For the Plenty Connect chat

- Handover §12 (server): receipts in Download data as `receipts.json` (answer 53: nothing new on the web page), a claim's `followUp` where claims show. No protocol change.
