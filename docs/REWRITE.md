# Plenty Warranty in Rust: the definition of done

Copied from `docs/handovers/20261214 Plenty Warranty design handover 1.2.0.md` §10. Tick each one off against the
new app. A line is ticked only when the whole of it works in the new app; what the engine (`crates/warranty`) already
does for a line is noted under it as "Engine:", and Plenty Core's part as "Core:". The engine is the rules and data
only: no screens, no phone calls, no Plenty Core.

**Part 2 (15 December 2026):** every screen and feature below is built in the app (`crates/app`, `crates/logic`) and
GitHub builds the APKs; a line is ticked once the Pixel 9a check in part 3 shows the whole of it working. What part 2
built for a line is noted under it as "App:".

**Part 3 (15 December 2026):** the Pixel 9a check of GitHub's debug APK. What it showed is noted under each screen as "Pixel:"; a line is ticked when all of it was seen working. 14 problems found were fixed (docs/STATUS.md).

## Screens

- [ ] Warranties (grouped, chips, sort, search, empty, no match)
  - Pixel (15 Dec): grouped, chips, count, empty, cards with colours, whose and open claims, delete with Undo. Sort, search and no match not tried on the phone.
  - App: `screens::show_main` tab 0, long-press selecting (Archive, Share, Delete with Undo)
  - Engine: [x] chips, search, the five orders, Ending soon / Covered / Ended groups on All with no search, "5 warranties", empty and no match (`views::warranty_list`) · [x] cards with time left, whose, open claims, Archived, spoken (`views::card`)
- [ ] A warranty (with its ⋮, Share and Reminders pickers)
  - Pixel (15 Dec): top card, details, Reminders row, tiles, claims, foot, ⋮ (Add to calendar's chooser, Delete), Share's three ways (not joined). Reminders picker and Make a copy not tried.
  - App: `screens::show_warranty`, ⋮ (Archive, Add to calendar, Make a copy, Delete), Share (Plenty Connect, a phone nearby, details, files), Reminders picker
  - Engine: [x] top card words, "Covered for life" (`say::top_card`) · [x] details, only the filled ones (`views::details`) · [x] whose · view only line (`views::top_line`) · [x] foot line (`views::foot`) · [x] Reminders row and choices (`remind::row`, `OWN_CHOICES`) · [x] Make a copy (`Warranty::copy_of`) · [x] Send its details (`share::details`)
- [ ] Add a warranty and Change warranty (Find my product open and folded)
  - Pixel (15 Dec): Add with Find my product open (typed and shared links), pinned Save, Save your changes?. Change warranty's folded card not tried.
  - App: `forms` (pinned Save, Save your changes?, Find my product through Plenty Core's `fetch_hop`, Paste link, Search the web, length chips, Where it's kept)
  - Engine: [x] Find my product (`find`) · [x] usual length (`settings::pick_months`, `say::months`) · [x] categories and kinds (`categories`) · [x] the length line (`say`)
- [ ] Claims · A claim (new, open, closed, view only)
  - Pixel (15 Dec): Claims with its chips, a claim with chase-up day, ⋮ Add to calendar (chooser), Save your changes?. View only not tried (needs Plenty Connect).
  - App: Claims tab, `forms::show_claim` (chase-up day, ⋮ Add to calendar and Delete claim, view only read-only)
  - Engine: [x] rows open first, newest first, chase-up line, search (`views::claim_rows`) · [x] Warracker's six statuses, words and colours (`record`, `say`)
- [x] Receipts (with Not on a warranty yet) · Viewer (photo, PDF, other) · Scan a receipt
  - Pixel (15 Dec): all of it: tiles, Not on a warranty yet, the viewer (photo, PDF, Word file), the scanner from the camera app and from Scan this photo.
  - App: Receipts tab, `files` (viewer with ⋮, the scanner, Which warranty?, Put it on a warranty)
  - Engine: [x] tiles with shop · date · price, claim lines, spoken words, chips, receipts on their own first (`views::receipt_tiles`, `views::tile`) · [x] receipt record (`record::Receipt`)
  - Core: scanner, viewer and tiles on `warranty-core` (see Plenty Core's STATUS)
- [ ] Stats · First open (and "Use Plenty Connect?")
  - Pixel (15 Dec): Stats whole; first open's one screen. Use Plenty Connect? not shown (a debug build isn't joined).
  - App: Stats tab (tiles, worth, 12 months, bars), first open and Use Plenty Connect? from Plenty Core
  - Engine: [x] four tiles, worth per currency, next 12 months with spoken words, bars top 8, archived (`stats`)
- [ ] Settings and every page in §7 · From a Warracker server · Recycle bin
  - Pixel (15 Dec): the main page's order, Privacy, About, Notifications, Your data (Bring in, Save out, Choose what to export), the Recycle bin. From a Warracker server not tried (no server).
  - App: `pages` (New warranties, Warranty list, Receipts, Notifications, Permissions, Privacy with What leaves this phone, Your data's Bring in and Save out), From a Warracker server's page, the bin (warranties, receipts, claims, files)
  - Engine: [x] every key, default and check (`settings`) · [x] household defaults (`settings::Household`) · [x] Warracker's facts (`warracker`) · [x] bin kinds and bringing back (`takeover::from_bin`, `BIN_CLAIM`, `BIN_FILE`)
- [ ] Widget · notifications (three kinds)
  - Pixel (15 Dec): two ending reminders with Start a claim and Add to calendar, their intents open the right place; three shortcuts. Widget not placed (Declan's home screen); Archive's receiver not reachable from adb.
  - App: `EndingSoonWidget` (new receiver), notifications with buttons (`show_at`; Archive done in the notification hook), three shortcuts
  - Engine: [x] widget rows (`views::widget_rows`) · [x] notices with buttons (`remind::notice`) · [x] shortcut ids (`views::SHORTCUTS`)

## Features (from the website listing, checked against the code)

- [ ] Warranties: what, brand, model, serials, category, tags, where and when bought, price and currency, length (chips, other, until a date, for life, none), kind; Ending soon, Covered, Ended at a glance; archive; make a copy
  - Engine: [x] the record in 0.20.4's shape, unknown fields kept (`record`) · [x] end dates, days left, status (`record::Warranty::expires`, `status`) · [x] "Ends in" words as vectors (`say::left`) · [x] prices in cents, typed amounts (`money`) · [x] typed dates (`dates`)
- [ ] Find my product from a pasted or shared page, with today's safety rules and words; Search the web for it
  - Engine: [x] JSON-LD, Open Graph, microdata, warranty words, model words, categories, 0.20.4's cases as vectors (`find`) · [x] https only, typed home addresses only, every hop checked (`find::next_hop`) · [x] moved pages fill nothing (`find::moved`) · [x] fills only empty boxes, says what (`find::fill_in`) · [x] search words (`find::search_words`)
- [ ] Receipts and files: photo, PDF, manuals, documents; shared in from any app (one or several); "What is this file?"; use as its picture; up to 50 MB
  - Engine: [x] kinds, names, endings (`record`) · [x] 50 MB limit (`backup::MAX_FILE`)
- [ ] Reminders: 30 and 7 days and on the day by default, any set, per warranty; household defaults from admins; whose warranties
  - Logic: [x] the daily check after the hour, said once across starts, Archive from the button (`remind`)
  - Engine: [x] marks reached, said once with 0.20.4's keys, late days, claim nudges, chase-up days (`remind::due`) · [x] whose (`remind::whose`) · [x] household and own settings, between devices (`settings`)
- [ ] Claims: when, number, status (Warracker's six), what's wrong, what happened, finished on, documents; nudge when open a while
  - Engine: [x] `record::Claim` with `followUp` · [x] nudges (`remind`)
  - Logic: [x] delete a claim to the bin, bring it back (`act::delete_claim`, `bring_back`)
- [ ] Stats: four tiles, still covered worth, next 12 months, by category, shop, whose, claims
  - Engine: [x] `stats::page`
- [ ] Household sharing: private, household, chosen people (can edit, view only); This phone only; receipts come too
  - Engine: [x] collection `warranties` with `warranty`, `receipt`, `prefs`, `defaults`; ids; what goes up; what comes down; answers; refusals in words; restore; leaving (`sync`)
- [ ] Moves both ways: Warracker server (every file), Warracker or any spreadsheet, backup; out as Warracker's CSV, backup, PDF list
  - Engine: [x] Warracker mapping, paths, sign-in answers (`warracker`) · [x] spreadsheet both ways (`sheet`, `csv`) · [x] backup zip both ways with `receipts.json`, size guards, not added twice (`backup`) · [x] the list on paper's rows and names (`paper`)
- [ ] Add to calendar: through Plenty Connect's calendar bridge, or the phone's calendar app
  - Engine: [x] the warranty's end and a claim's chase-up (`calendar`)
- [ ] Share: on Plenty Connect, to a phone nearby by QR code (with files), details as words, its files
  - Engine: [x] `PLENTYWARRANTY1:` both ways, 40 MB rule (`share`)
- [ ] Sync with another device and folder sync, with files; This phone only stays out
  - Engine: [x] records with `uid` and `share`, what's allowed, writing, file refs, receipts too (`phone`)
- [ ] The household's usual warranty length (admin)
  - Engine: [x] `settings::Household::default_months`
- [ ] Every Plenty app's shared parts: connect, data, look, privacy, tinker (Standard §8 to §11)
- [ ] **New:** scanner · viewer · receipts on their own · shop, date, price on tiles · notification buttons · Ending soon widget · three shortcuts · chase-up day and Add to calendar for claims · Settings › Receipts · claims and files to the bin · long-press selecting
  - Engine: [x] receipts on their own · [x] tile lines · [x] notification buttons · [x] widget rows · [x] shortcuts · [x] chase-up day and its calendar event · [x] `scan_as`, `scan_edges` · [x] bin kinds · [x] selection actions (`views::selection_actions`)

## The takeover (handover §9.1)

- Logic: [x] run once from 0.20.4's folder: warranties, files moved into the store by hash, deletes, settings, server state, told keys, uploads, bin entries; old files untouched; a damaged file left alone (`crates/logic/src/takeover.rs`)

- Engine: [x] `warranties.json` read with every field, a damaged one never written over (`takeover::warranties`, vector `tests/vectors/warranties-0.20.4.json`) · [x] files to move by hash (`files_to_move`, `set_hashes`) · [x] remote deletes · [x] settings with 0.20.0's moves · [x] server state · [x] uploads · [x] told keys · [x] bin entries brought back

**Permissions:** internet, network state, notifications, camera (asked at first use). Nothing else.

**Notifications:** Warranties ending (before, on the day) · Claims (nudge). Buttons in §6.5. Engine: [x] channel ids `warranty_ending`, `warranty_claims`.
