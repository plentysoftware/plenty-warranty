20261214 · Plenty Warranty design handover · 1.2.0

# Plenty Warranty: design handover for the Rust rewrite

**For:** Claude Code, building Plenty Warranty again in Rust on Plenty Core. **From:** the Plenty Warranty design chat, 14 December 2026. That chat read the repo (`main` at 008c36c, 0.20.4, and the `screens/` shots on `ci-results`), the Standard 2.4.0, the app layout sheet 1.0.0, the new-app starter 2.4.0, the Plenty Calculator design handover 1.0.0, the Plenty Core look changes 1.2.0, Plenty Core's STATUS, the Plenty Budget design handover 1.0.0 (its receipt plans), Plenty Budget's receipt model, the Plenty Connect server's code for the `warranties` collection, and the app's card. **Replaces** 1.0.0 and 1.1.0 of this handover too (what changed is in §16). The look was checked against Plenty Core's own code (`crates/plenty-ui/ui/plenty.slint`, `src/settings.rs` and `ui/icons/`). **Replaces:** `20261212 Plenty Warranty rewrite handover 1.1.0.md`. Move that one to `9-Old/`.

Plenty Warranty is the first app on Plenty Core that syncs, keeps files and draws charts. Its receipt screens are built in `plenty-ui` so Plenty Budget can reuse them. Where this handover and Plenty Core disagree, fix Plenty Core first (Standard §17 rule 9), not the app.

## Contents

1. Read this first
2. Decisions Declan made (14 December 2026)
3. The app: what stays the same
4. Today's app against the Standard: every difference and its fix
5. The screens
6. New in the rewrite
7. Settings
8. Rules the engine must keep
9. Data: what's kept, the takeover, sync, import and export
10. Inventory: the definition of done
11. Crates
12. For Plenty Core and the Plenty Connect chat
13. Order of work
14. Checks
15. Still open
16. Pictures and where the files go

---

## 1. Read this first

- **Rules that never bend:**
  - No Claude credit anywhere: no `Co-Authored-By`, no `Claude-Session`, nothing in commits, PRs, notes, files or comments.
  - Commits as `Declan Plenty <support@plentysoftware.org>`.
  - Hold new ideas and bugs in `docs/STATUS.md` under Held until Declan says "go".
  - Plain Australian English, "people" never "users".
  - Every document for Declan is named `YYYYMMDD Title X.Y.Z`, with the same as its first line.
  - Exact copy-paste commands with real values.
- **Outline first.** Before writing code, give Declan the rewrite outline (Standard §17 rule 7): what you'll build, in what order, the crates, how long. Wait for his go. Build the outline from this handover.
- **Our own code.** Today's Kotlin is a guide to what the app does. Don't copy it, Warracker's code, Fossify's code or any other project's code. Warracker's column names, API paths and claim status words are facts to match, not code.
- **Android first.** No iPhone work, designs or documents.
- **Click-testing** is Declan's, on his Pixel 9a. Run every code check yourself, fully.
- **Pictures:** the mock-ups are in `4-Apps/Warranty/Designs/` (list in §16). They're drawn in the true black theme, the default.
  - Where a screen has no picture, today's app is the design, as §5 describes it.
  - Today's screenshots are on `ci-results` in `screens/` (there's no `screens-phone/`).
  - The mock-ups use Australian dates and dollars. The CI shots show the test phone's US region.

## 2. Decisions Declan made (14 December 2026)

| Decision | Why |
|---|---|
| **Seven new things go into the rewrite release itself** (§6): a receipt scanner, a viewer in the app, receipts on their own, shop, date and price on receipt tiles, buttons on notifications, an "Ending soon" widget with three shortcuts, and Add to calendar for claims | Declan's call, the same exception he made for Calculator to Standard §19.6. Build and check everything 0.20.4 does first, then add these before release. The release note says both. |
| **One Save on forms: a full-width Save pinned to the bottom**, above the keyboard. The tick in the top bar goes | The Standard asks for one clear Save. Add a warranty is a long form, so the button must always be in reach. This is a `plenty-ui` form footer, used by every app's long forms. |
| **The receipt screens are shared**, built in `plenty-ui` and Plenty Core: tiles, viewer, scanner, and files kept by hash with thumbnails | Plenty Budget reuses them (Declan, starter 1.0.0). Plenty Files can use the scanner. |
| **The outline go covers the crates** in §11 once they're tested on a real phone | Standard §17 "Our own code". |
| Earlier decisions that still stand | Plenty Warranty tracks receipts too (never "Plenty Receipts"). The bottom bar is Warranties / Claims / Receipts / Stats. The default warranty is 1 year, and an admin can set the household's. Find my product fills name, brand, model, category, price, shop, picture and warranty length; the serial stays by hand. New warranties go "on your account" by default. Files are up to 50 MB each. Every workable import and export format, Warracker included. Paperless-ngx stays "coming soon". The first reminder is 30 days before by default. |

## 3. The app: what stays the same

**What it's for, and who uses it.** Plenty Warranty keeps what you've bought, when, where from and how long it's covered, with the receipt, a photo of the thing and its manual, and reminds you before each warranty ends. When something breaks, it keeps track of the claim. It's for a household: one person can keep their own, or share them with everyone on the family's Plenty Connect server, so whoever is home when the dishwasher dies can find its receipt. People who ran Warracker on a home server bring everything across from it. Nothing needs an account or the internet, except the parts that are about the internet (syncing, Find my product).


- **Name:** Plenty Warranty. The home screen says "Warranty".
- **App ID:** `org.plentysoftware.warranty` (debug adds `.debug`), with the same release key (alias `plenty-maps`), so it updates in place.
- **Colours:** app #A9481F, accent #2F5D50.
- **Icon:** `Designs/Plenty Warranty.svg`, unchanged: a cream receipt with a teal shield and tick, on the app colour. Keep the themed one-colour icon.
- **Version:** next after 0.20.4. Use **0.21.0 (beta)** unless Declan says otherwise. `VERSION_CODE` must go up past 7. Use one APK per processor, as Calculator does.
- **Bottom bar:** Warranties · Claims · Receipts · Stats (shield, wrench, receipt and bars icons).
- **Plenty Connect syncs:** warranties (with their receipts, photos, manuals, documents and claims), receipts not yet on a warranty (new), and your reminder settings. Admins also set the household's starting point. Collection `warranties` (§9).
- **Other ways to sync:** phone to phone and folder, with the files. Warranties kept on "This phone only", and ones other people share with you, stay out of it.
- **Internet:** only these addresses:
  - your Plenty Connect server
  - the other phone on your Wi-Fi
  - a Warracker address you type
  - the one shop page you give Find my product, and that page's picture

  "Search the web for it" opens the browser, not the app.
- **Opens from other apps:**
  - A receipt shared to it (a photo or PDF, one or several) asks which warranty, or "Not on a warranty yet" (§6.3).
  - A shop page shared from the browser opens Add a warranty and reads the page.
- **Android's "App settings" link** opens Settings.

## 4. Today's app against the Standard: every difference and its fix

| # | Where | Today | The rewrite |
|---|---|---|---|
| 1 | First open | Four pages: Welcome, a privacy page with "I agree, carry on", Bring in a backup, then Join with "Not now" as the main button | **One screen**, as the layout sheet's page 7 shows: icon, name, a 2 to 3 line promise, **Start fresh** (main), **Bring in a backup** and **Join Plenty Connect** (second), and "Read the privacy policy". If the phone already joined through another Plenty app, show Plenty Core's "Use Plenty Connect?" instead of Join. |
| 2 | Settings main page | A big "⚙ Settings" title on the plain background, no header card | Top bar titled "Settings" with the search bar in it, then the centred header card, then the rows (§7.1). This is already in `plenty-ui` from Calculator. |
| 3 | Settings sub-pages | Back arrow only in the bar; the search bar sits under the header card | The page's name and the search bar in the top bar; the header card under it. |
| 4 | Make it yours | "Light or dark: Follow phone", a "True black in dark mode" switch, "Theme colour", "Accent colour", "Use the Plenty Apps colours" | Plenty Core's page (look changes 1.2.0): **Widgets** at the top (the widget is new, §6.6), Theme (default True black), App colour, Accent, Same colours in every Plenty app, Widget style; Style, Corners and Spacing kept; Names under the tabs kept (this app has a bottom bar). On takeover, keep what the person chose. |
| 5 | Stats | Has a search bar, with nothing to search | No search bar. Title and cog only. |
| 6 | Claims and Receipts search | Both say "Search warranties" | "Search claims" and "Search receipts". Each searches what its tab shows (a claim's warranty, number and words; a receipt's warranty, shop, file name). |
| 7 | Add, change and claim forms | A tick in the top bar **and** a Save button at the bottom | One pinned **Save** (§2). Leaving with changes still asks once (Save / Don't save). |
| 8 | Delete a claim | An outlined button with a bin icon at the foot of the form | Under the claim's ⋮: **Delete claim**, in red, behind a Plenty dialog. Red text only (Standard §5.1). |
| 9 | Deleting a claim; removing a file | Gone at once, with no bin and no Undo | **Both go to the recycle bin for 30 days**, with "Moved to the bin · Undo" (Standard §9 "Recycle bin for everything a person can delete"). New bin kinds `warranty_claim` and `warranty_file`. Bring it back puts the item back on its warranty (or as its own receipt, if the warranty is gone). |
| 10 | Long-press | Receipt tiles and file rows open a pop-up list (Open, Share, Go to the warranty…); the warranty list has no long-press | **Long-press selects**, on every list (Standard §5.3). The top bar turns into the count and the actions. **Warranties:** Archive, Share (files and details), Delete. **Claims:** Delete. **Receipts and files:** Share, Put on a warranty (only for ones on their own), Remove. Tap still opens. |
| 11 | "Ending soon" means | Your own is on Warranty list; the admin's household one is on Notifications | Both on **Warranty list**: yours at the top, then the "For everyone (admins)" part. It changes the list, not the reminders. It still travels in the reminders record (§9), so nothing changes on disk. |
| 12 | From a Warracker server | A dialog holding three text boxes and a long note | Its own sub-page under Your data: header card, address, name or email, password (a password box, never kept), **Bring them across** pinned at the foot, then a progress line ("Copying 3 of 12…") on the page. |
| 13 | Dimmed text | Second lines drawn at 65 to 75% see-through, which can fail contrast in true black | `plenty-ui`'s second text colour, which passes 4.5:1 in all three themes (Standard §13). |
| 14 | Notifications | Only open the warranty | Buttons (§6.5). Each kind can still be turned off. |
| 15 | Words from Plenty Core | "Sync with your other phone", "Move to a new phone", "Bring in" | "Sync with another device", "Transfer between devices", "Bring in a copy" (look changes 1.2.0). "Send to a phone nearby" stays until Plenty Core settles the "phone or device" question (§15). |
| 16 | About | Fossify credited | Version (tap to copy) · Made by Plenty Software · GPL-3.0 · Source code · What's new · Credits · **Privacy last**. Credits: Warracker (the ideas, none of its code), schema.org Product (CC BY-SA 3.0, for Find my product), and each crate (§11). No Fossify, because none of its code is in the rewrite. |
| 17 | Adding a receipt | Forces you to pick a warranty, or make a new one, first | It can stay on its own (§6.3). |
| 18 | Receipt tiles | The warranty's name, then "Receipt · file-name.pdf" | Name, then shop · date · price (§6.4). |
| 19 | Leftover screens | `SettingsEntry` alias, `ClaimActivity` and the other Kotlin activities | Gone. The shell has one entry activity. The `APPLICATION_PREFERENCES` entry still opens Settings. |

## 5. The screens

**The frame every screen shares:**
- The top bar is in the app colour, edge to edge, with curved bottom corners, behind the status bar.
- Rounded cards sit on the plain background.
- The bottom bar is in the app colour. The tab you're on has a pill **filled in the accent** behind its icon, with the icon in the on-accent colour (Plenty Core's `BottomBar`). Today's light see-through pill goes.
- The **+** is Plenty Core's `MainAction`: round, 64 px, in the accent.
- There's no light/dark toggle anywhere.
- Main screens may show a **small line under the title** (a count: "5 warranties", "1 open claim", "9 files"), as today. It's a `TopBar` subtitle in `plenty-ui` (§12).
- Everything comes from `plenty-ui`. Nothing is drawn in the app's own way.

### 5.1 Warranties (`Designs/20261214 Plenty Warranty Warranties.png`)

- **Top bar:** "Warranties", "5 warranties" (archived ones not counted) · sort · cog. Search bar "Search warranties".
- **Chips** (a row that scrolls sideways): All · Ending soon · Covered · Ended · For life · Household · Archived. The choice is remembered (`filter`).
- **The list:** with All, no search and "Ending soonest first", the list is grouped as **Ending soon**, **Covered**, **Ended**. Otherwise it's one list in the chosen order.
- **Each card:**
  - The picture, or a coloured square with the shield.
  - The name (2 lines at most) and brand + model (or the shop).
  - A coloured line: how long is left ("Ends in 15 days", "Ended 17 months ago", "For life", "No end date"), then whose it is ("Household", "Sarah's") and open claims ("1 open claim").
  - Archived cards carry an "Archived" pill.
  - The screen reader reads it all.
- **Status colours** (each always with its words): Covered green, Ending soon amber, Ended red, For life blue, No end date grey. They're light enough to read on true black and differ in lightness (Standard §5.2).
- **+** (accent, bottom right): Add a warranty.
- **Empty:** "No warranties yet". "Add the things you've bought with their receipts, and Plenty Warranty reminds you before each warranty ends." The main button is **Add a warranty**, with a second, outlined **Import and export** (today's words; opens Your data).
- **No match:** "Nothing matches. Try another chip, or other words."
- **Sort** (the icon, and Settings › Warranty list): Ending soonest first · A to Z · Newest bought first · Newest added first · Dearest first.

### 5.2 A warranty (`…Warranty.png`)

- **Top bar:** back · the name (cut with … if long) · whose it is under it ("Household", "Sarah's · view only") · Change (pencil; not when view only) · Share · ⋮.
- **The top card:** the picture (tap to view it) · status pill · "Ends in 15 days" big · "Ends 24 December 2026" · brand and model.
- "Archived: not in the list or its reminders." shows under it when archived.
- **Details:** Bought · Bought from · Price · Warranty (length and kind) · Category · Serial numbers · Tags · Web page (tap opens it) · Notes. Only the ones filled in show; with none, "Nothing more about it yet." The words can be selected and copied.
- **Reminders row:** "The usual · 30 and 7 days before", or its own. Tap opens a picker:
  - The usual · 90, 30 and 7 · 30 and 7 · 60 and 14 · 7 and 1 · On the day · No reminders.
  - "Covered for life: no reminders" when it's for life.
- **Receipts and files:** tiles two across (§6.4). Tap opens the viewer (§6.2). Then "+ Receipt", "+ Photo", "+ Manual", "+ Document". Each offers **Scan a receipt** (receipts only), **Take a photo** and **Choose a file**.
- **Claims:** rows (first line of what's wrong, date · number · files, status pill), open ones first. Then **Add a claim**.
- **Foot line:** where it's kept ("On your account", "Household", "This phone only", "Sarah's") · "Added 3 November 2025".
- **⋮:**
  - Archive (or Back in the list)
  - Add to calendar
  - Make a copy ("another one the same: bought two", without serials, files or claims)
  - **Delete**, in red, behind a dialog: "Delete Washing machine?" · "It goes to the recycle bin for 30 days, with its files and claims, and you can put it back from there."
  - A shared one you can change says deleting it deletes it for everyone.
- **Share:**
  - Share on Plenty Connect (yours only, when joined: household or chosen people, each "can edit" or "view only")
  - Send to a phone nearby (QR code, phone to phone, with its receipts and claims; files over the size limit go without, and it says so)
  - Send its details (words, for an email to the shop)
  - Send its files

### 5.3 Add a warranty, Change warranty (`…Add a warranty.png`)

- **Top bar:** back · "Add a warranty" or "Change warranty". There's no tick (§2).
- **Find my product card:**
  - When adding, it opens with: the box "The product's web page" (https://www.shop.com.au/product…), **Fill in** (accent), **Paste link** (outlined), and "No link? Search the web for it" (opens the browser with the name typed; "Type its name first, then search").
  - When changing, it's folded: "Fill in the empty boxes from the shop's page".
  - It fills only empty boxes, then says what it filled ("Filled in the name, brand and price.") with today's follow-up lines. Every problem line stays word for word (`wr_find_*`).
- "Only a name is needed. Everything else can be filled in now or later."
- **What:**
  - What is it? ("Washing machine, laptop, drill…")
  - Brand and Model side by side (Brand suggests ones you've used)
  - Serial numbers ("Commas between more than one")
  - Category (suggests yours plus the 20 built-in ones)
- **When and where:** Bought (date picker; starts today) · Bought from (suggests yours) · Price and Currency side by side (currency from Format to start).
- **How long it's covered:**
  - Chips: 3 months · 6 months · 1 year · 2 years · 3 years · 5 years · For life · Other · Until a date · None.
  - Other shows Years, Months and Days. Until a date shows Ends on.
  - Then the line that works it out: "Ends 24 December 2026 · Ends in 12 months", "Covered for life", "No end date", or "Add the date it was bought to work out when it ends".
  - Then Kind of warranty (suggests Manufacturer, Extended, Store, Insurance, Lifetime, Repair) and the Australian Consumer Law note.
  - A new one starts with the usual length (§8.1).
- **Receipts and files:** the files with a remove ✕ each (Undo), then the four + chips.
- **More details:** Tags · Web page · Notes.
- **Where it's kept** (when joined): Yours, the household's, or some people's, or This phone only. It starts from Settings › New warranties.
- **Pinned Save.** With no name: the name box says "What is it? Give it a name" and the page scrolls to it.

### 5.4 Claims (`…Claims.png`)

- **Top bar:** "Claims", "1 open claim" · cog. Search bar "Search claims". Chips: Open · Closed · All.
- **Rows:** grouped Open, then Closed (newest first).
  - The warranty's name.
  - Date · case number · the first line of what's wrong.
  - The status pill.
  - On an open claim with a chase-up day, a coloured line: "Chase it up 3 December" (new, §6.7).
  - Tap opens the claim.
- **+:** "A claim on which warranty?" picker (warranties you can change), then the claim. With none: "Add a warranty first".
- **Empty:** "No open claims" or "No claims". "Something broke while it was covered? Add a claim to keep track of it: the case number, who you spoke to and what happened." Button: **Add a claim**.

### 5.5 A claim (`…Claim.png`)

- **Top bar:** back · "Claim" (or "New claim"), with the warranty's name under it · ⋮: Add to calendar (§6.7) · **Delete claim** (red, dialog: "Delete this claim?" · "It goes to the recycle bin for 30 days, with its documents.").
- **How it's going:** chips Submitted · In progress · Approved · Denied · Resolved · Cancelled.
- **Boxes:**
  - Claimed on, and **Chase it up on** (new, optional), side by side
  - Claim or case number ("From the shop or the maker")
  - What's wrong ("What happened, and who you spoke to")
  - When it's not open: What happened ("Repaired, replaced, refunded…") and Finished on
- **Receipts and files:** rows, then "+ Add a document" (Scan a receipt · Take a photo · Choose a file).
- **Pinned Save.** View only: no Save, no ⋮ delete, the boxes read only.

### 5.6 Receipts (`…Receipts.png`)

- **Top bar:** "Receipts", "9 files" · cog. Search bar "Search receipts". Chips: Receipts · Photos · Manuals · All files (default Receipts).
- **Not on a warranty yet** (new, §6.3): tiles of receipts on their own, newest first, then the line "Tap one to see it, then Put it on a warranty." This group shows only when there are some, and only on the Receipts and All files chips.
- **On a warranty:** tiles two across (more on wide screens), newest bought first. These are the shared receipt tiles (§6.4). Claim documents are included, with the claim noted ("Claim · RY-55821").
- **+:** Scan a receipt (main) · Take a photo · Choose a file. Then the "Which warranty?" picker: **Not on a warranty yet** first, then **A new warranty** ("With this file on it"), then your warranties, newest changed first.
- **Empty:** "No receipts yet". "Scan a receipt, or add a PDF from an email, and keep it with its warranty." Button: **Scan a receipt**.

### 5.7 Stats (`…Stats.png`)

- **Top bar:** "Stats" · cog. No search (§4 #5). No +.
- **Four tiles:** Covered (green; for life counted in) · Ending soon (amber) · Ended (red) · Open claims (amber).
- **Still covered:** the total price of what's still covered, per currency, biggest first. "What the things still under warranty cost, together."
- **Ending in the next 12 months:** a column per month (short month names from the region), the count over each, and an empty month shown as a stub. The screen reader reads "Dec: 1".
- **By category · By shop · Whose · Claims:** bar rows, the top 8 each.
- **Foot:** "2 archived, not counted".
- **Empty:** "Nothing to count yet". "Add a few warranties and this page shows what's covered, what's ending, and what it's all worth."
- Bars and columns are in the accent, built from `plenty-ui` chart pieces (§12). Nothing is drawn by hand in the app.

### 5.8 First open (`…First open.png`)

- The icon, "Plenty Warranty", and: "Your warranties, receipts and claims stay on this phone, and on your own Plenty Connect server if you join one. No account, no ads, no tracking."
- **Start fresh** (main) · **Bring in a backup** · **Join Plenty Connect** · "Read the privacy policy" (`https://apps.plentysoftware.org/privacy/`, which stays on the screen).
- Then straight to Warranties. There are no questions. The camera is asked for at the first photo or scan; notifications at the first warranty saved with a reminder, with the plain reasons in §7.5.

## 6. New in the rewrite

Build these after everything 0.20.4 does checks out (§13). They're Declan's, all approved 14 December 2026.

### 6.1 Scan a receipt (`…Scan a receipt.png`), shared, in Plenty Core

- **Opens from:** + on Receipts, "+ Receipt" on a warranty, "+ Add a document" on a claim, the **Add a receipt** shortcut, and Budget's Scan later.
- **How it goes:**
  1. The phone's camera app takes the photo (the shell's picker: no camera screen of our own, so no CameraX). The app needs the camera permission for this, as today.
  2. Rust finds the receipt's four edges on the photo and shows them as a teal outline with four round handles. The person drags any corner. "Drag a corner to fit the receipt's edge."
  3. The tools under it: **Turn** (90°) · **Whole photo** (no cropping) · **Add a page** (back to the camera, then the next page) · **Take again**.
  4. The title line says "Page 2 of 2 · edges found", or "couldn't find the edges: drag the corners" when it can't.
  5. **Keep this receipt** (pinned): the page is straightened and cleaned (flattened, a little brighter and sharper, colour kept).
- **What it saves:**
  - One page: a JPEG, or a PDF if Settings › Receipts › Save scans as says PDF.
  - Several pages: always one PDF.
  - Named "Receipt 14 December 2026.pdf" (or the warranty's name when there is one).
  - The 50 MB limit applies to the result.
- **The person picks a photo from Choose a file instead:** it's kept as it is. There's no scanner step, unless they tap **Scan this photo** in the viewer's ⋮, which runs steps 2 to 5 on it.
- **No text reading in Warranty.** The scanner gives `plenty-ui` a hook for Budget's reader (Budget's own design).
- **One scanner, settings per app.** Plenty Budget's design handover (14 December 2026) already plans its own receipt photos: up to 4 a receipt, turned upright, grey, more contrast, shrunk to 2,000 px, JPEG, then read by `ocrs` in Plenty Core. So the shared scanner takes, from the app that opens it:
  - the most pages (Warranty: no limit within 50 MB; Budget: 4)
  - what it makes (Warranty: a PDF, or one JPEG; Budget: one JPEG a page)
  - colour or grey, and the longest side (Warranty: colour, full size; Budget: grey, 2,000 px)
  - whether the reader runs afterwards (Warranty: never; Budget: yes)

  Build it once, for both. Warranty is built first, so it builds the scanner with all four settings.

### 6.2 The viewer (`…Receipt viewer.png`), shared, in `plenty-ui`

- **Top bar:** back · the file's kind ("Receipt", "Manual", "Photo", "Document"), with the warranty's name under it · Share · ⋮.
- **Photos** (JPEG, PNG, WebP, GIF's first frame): fit to the screen, pinch and double-tap to zoom, drag to move.
- **PDFs:** pages one under another, "Page 1 of 2 · pinch to zoom", swipe or scroll.
- **Anything else** (Word documents, HEIC if the crate can't read it): a card with the file's icon, name and size, plus **Open in another app**.
- **Under it, a card:**
  - From: "The Good Guys · 24 December 2025 · $1,149.00"
  - **Go to the warranty**, or **Put it on a warranty** for one on its own
  - On a claim: "On the claim RY-55821"
- **⋮:**
  - Open in another app
  - What is this file? (Receipt, Photo, Manual, Document)
  - Use as its picture (photos)
  - Scan this photo (photos)
  - Change the details (receipts on their own: shop, date, price, notes)
  - **Remove**, in red, to the bin with Undo
  - View only: just Open in another app and Share
- **A file not on this phone yet** (only on the server): "That file is still on its way to this phone. Try again in a moment." With Plenty Connect it fetches straight away.
- Big files are streamed, never held whole (Plenty Core's 8 MB rule). Thumbnails are made once and kept, by hash.

### 6.3 Receipts on their own

- A receipt can be kept before it's on a warranty: "Not on a warranty yet". It's a new record kind, `receipt`, in the same collection (§9.3).
- **Its details** (all optional, in Change the details): Shop · Date (starts as the file's date, or today) · Price and currency · Notes.
- **Put it on a warranty** (tile long-press, or the viewer):
  - The "Which warranty?" picker, with **A new warranty** first.
  - A new warranty is filled from the receipt: Bought from ← Shop, Bought ← Date, Price ← Price.
  - The file moves onto the warranty's files, the receipt record goes, and it says "Put on Washing machine · Undo". This is a move, not a delete, so nothing goes to the bin.
- **Share levels:** private, or the household's, the same choices and defaults as warranties ("New warranties go" decides), and This phone only.
- **Reminders and claims belong to warranties**, so a receipt on its own has neither. Once it's on a warranty it has the warranty's.
- Search, chips, share, backups, Transfer between devices, phone-to-phone and folder sync all include them.

### 6.4 Shop, date and price on receipt tiles, shared, in `plenty-ui`

- **A tile:**
  - The thumbnail: the photo, the PDF's first page, or a file-type icon on a tinted square.
  - A small kind badge on the warranty screen.
  - Line 1, bold: the warranty's name, or the shop for one on its own.
  - Line 2: shop · date · price, as much as is known ("The Good Guys · 24 Dec 2025 · $1,149.00"). It wraps to a second line rather than cutting off.
  - With nothing known, the file's name.
- **Where the details come from:** on a warranty, from the warranty (Bought from, Bought, Price). On its own, from the receipt record. On a claim, line 2 is "Claim · RY-55821 · 19 Nov 2026".
- The tile takes its lines from the app: Budget gives its own (shop · date · total).
- The screen reader reads "Receipt, Washing machine, The Good Guys, 24 December 2025, $1,149.00".

### 6.5 Buttons on notifications

| Notification | Title and text (today's words) | Buttons |
|---|---|---|
| Before it ends | "Washing machine: warranty ends in 7 days" · "It ends on 24 December. If anything's wrong with it, now's the time to claim." | **Start a claim** (opens a new claim on it) · **Add to calendar** (the end day, as ⋮ does) |
| On the day / after | "Washing machine: warranty ended" · "Its warranty ended on 24 December. Archive it if it's gone, or keep it here with its receipt." | **Archive** (done without opening the app, "Archived" shown briefly, as the shell allows) · **Start a claim** |
| Claim nudge | "Any news on the Cordless drill kit claim?" · "It's been open 14 days. Worth a call?" | **Update the claim** (opens it) |

- Tapping the notification still opens the warranty (or the claim).
- Channels stay **Warranties ending** (default importance) and **Claims** (low), with today's descriptions.
- A view-only warranty gets no Archive or Start a claim, just a tap to open.

### 6.6 Widget and shortcuts (`…Widget and notification.png`)

- **Widget "Ending soon":**
  - The app colour, curved corners, following Widget style (Match the app, Light, Dark).
  - Up to three warranties that aren't archived, ending soonest first (not ended ones), each with its name and "Ends in 15 days" in its status colour.
  - A + (accent) opens Add a warranty. A tap on a row opens that warranty.
  - With none: "Nothing ending soon" and the +.
  - Resizable taller (up to six rows).
  - It updates after each change, sync and the daily reminder check.
- **Icon shortcuts:** **Add a warranty** (`add`) · **Add a receipt** (`receipt`: opens the scanner) · **Find my product** (`find`: opens Add a warranty with the link box focused and Paste ready).
- **Make it yours › Widgets:** Add the widget · Widget style · a note on the shortcuts ("Hold the Warranty icon for Add a warranty, Add a receipt and Find my product.").
- There's no Quick Settings tile: nothing in this app suits one.

### 6.7 Claims: a chase-up day and Add to calendar

- **Chase it up on:** a new optional date on a claim (key `followUp`, "" for none).
  - The claim nudge comes on that day if it's set. Otherwise it comes every "Nudge about open claims" days, as today.
  - After the chase-up day it carries on every that many days while the claim is open.
- **Claim ⋮ › Add to calendar:** an all-day event "Chase up: Cordless drill kit claim (RY-55821)", with the notes "From Plenty Warranty. What's wrong: …".
  - It goes on the chase-up day, or today plus the nudge days if none is set, and fills that in as the chase-up day.
  - A reminder goes on the morning of that day.
  - It goes through Plenty Core's calendar bridge with Plenty Connect, otherwise Android's calendar chooser, as warranties do today: "Added to your calendar".

## 7. Settings

### 7.1 The main page (`…Settings main page.png`)

Built by `plenty-ui`'s main page, in the fixed order:
- **Top bar:** back · "Settings" · the search bar "Search settings".
- **Header card:** the shield on the app colour · **Warranty** · "Warranties, receipts, reminders, your data and sync".
- No words under rows. Accent icons, and › on rows that open a page.

1. **Plenty Connect · Other ways to sync**
2. **Your data · Backups · Recycle bin**
3. **Warranty** (label): **New warranties · Warranty list · Receipts** (new)
4. **Notifications**
5. **Permissions** (camera, notifications)
6. **Look and feel** (label): **Make it yours · Accessibility · Language and region · Format**
7. **Privacy and security**
8. ~~Advanced~~: none
9. **Help and About** (label): **Help · Send feedback · About**

### 7.1.1 Icons (Plenty Core's own files, never drawn in the app)

Every Settings row's icon is drawn bare, 24 px, tinted in the accent (Plenty Core's `Row`), never on a tile. The header card's icon sits on a rounded square in the **app colour**, white (layout sheet page 5).

| Row | Icon (`crates/plenty-ui/ui/icons/`) |
|---|---|
| Plenty Connect | `plenty-connect.svg` (the one-colour logo) |
| Other ways to sync | `sync.svg` |
| Your data | `data.svg` |
| Backups | `backup.svg` |
| Recycle bin | `bin.svg` |
| New warranties | `checklist.svg` (not the shield: Plenty Core's Permissions shield is almost the same drawing, two rows down; the same reason Format got its ruler) |
| Warranty list | `sort.svg` |
| Receipts | the app's own `receipt` |
| Notifications | `bell.svg` |
| Permissions | `shield.svg` |
| Make it yours | `palette.svg` (the paintbrush) |
| Accessibility | `accessibility.svg` |
| Language and region | `language.svg` |
| Format | `format.svg` (the ruler) |
| Privacy and security | `lock.svg` |
| Help | `help.svg` |
| Send feedback | `feedback.svg` (the outline) |
| About | `about.svg` |
| The Settings cog, every top bar | `gear.svg` (the six-tooth gear) |

- **The app's own icons** come across from today's drawables with Plenty Core's converter, never redrawn:
  ```
  python3 tools/icons/convert.py --from ~/plenty/plenty-warranty/app/src/main/res/drawable wr_ic_ <the app's icons folder>
  ```
  That gives `shield` (Warranties tab, the header card, a warranty without a picture), `claim` (Claims tab, claim rows), `receipt` (Receipts tab, the Receipts row) and `stats` (Stats tab).
- **Back, ⋮, +, search, chevron and check** are Plenty Core's stand-ins (`back.svg`, `more.svg`, `plus.svg`, `search.svg`, `chevron.svg`, `check.svg`).
- **Icons Plenty Core doesn't have yet:** change (pencil), share, camera, scan, calendar, file, copy, turn, whole photo, add a page, take again, open in another app. Add them to `plenty-ui`'s icon set (§12), in the same style (24 × 24, 2 wide, round ends), never in the app. The mock-ups draw plain stand-ins for these.
- `bin.svg` and `language.svg` are filled shapes in Plenty Core's set (as in the Kotlin), so they look heavier than the rest. Leave them: the family icon set is Plenty Core's open question, not this app's.

### 7.2 New warranties

Header: "New warranties" · "How long a new warranty lasts to start with, and where it goes".

| Row | Values · default | Key |
|---|---|---|
| Usual warranty | When joined, "The household's (1 year)" first; then None, 3 months, 6 months, 1 year, 2 years, 3 years, 5 years (plus any other value already set) · **the household's** when joined, else **1 year** | `default_months` (−1 = the household's) |
| New warranties go (when joined) | Just mine / Household / This phone only · **the household's choice, else Just mine** | `new_place` |
| **For everyone (admins)**, when joined and an admin | Note: "You're an admin: these are where everyone's new warranties start, until they pick their own." · Usual warranty (3 months to 5 years) · New warranties go (Just mine / Household). Saving says "Saving for the household…", then "Saved for the household" | server record (§9.3) |

### 7.3 Warranty list

Header: "Warranty list" · "The order of your warranties, and when one is ending soon".

| Row | Values · default | Key |
|---|---|---|
| Order | the five orders in §5.1 · **Ending soonest first** | `sort` |
| "Ending soon" means | 7, 14, 30, 60, 90 days · **30 days** (or the household's) | `soon_days` |
| **For everyone (admins)** | "Ending soon" means (moved here from Notifications, §4 #11) | server record |

### 7.4 Receipts (new)

Header: "Receipts" · "How scanned receipts are kept".

| Row | Values · default | Key |
|---|---|---|
| Save scans as | PDF / Photo (JPEG) · **PDF**. Line: "Scans of more than one page are always a PDF." | `scan_as` |
| Find the edges | switch · **on**. Line: "Off: the whole photo is kept, straightened by hand if you like." | `scan_edges` |
| Note | "Receipts, photos and manuals can be up to 50 MB each. Paperless-ngx: keeping them in your Paperless-ngx is coming in a later version." | — |

### 7.5 The shared pages, as they apply here

- **Plenty Connect:** what it syncs, "Warranties with their receipts, photos and claims". Sync now. Every server refusal is named per warranty with today's words (`wr_sync_*`: full, too big, private only, refused, plus "N more weren't kept either").
- **Other ways to sync:** "Sync with another device" and folder sync, with files.
- **Your data:**
  - Choose what to export (tick boxes: **Warranties, receipts and claims** · **Settings** · **Plenty Connect details**)
  - Choose what to import
  - Transfer between devices
  - **Bring in:** From a Warracker server (its own page, §4 #12) · A spreadsheet (.csv) · A Plenty Warranty backup (.zip)
  - **Save out:** Spreadsheet (.csv) · Backup (.zip) · A list on paper (PDF). With a backup password set, these warn "This file won't be locked" first, as today.
  - **On this phone:** What's stored · Reset all settings (red).
  - Every row keeps today's words and ⓘ text.
- **Backups:** Plenty Core's scheduled backups (daily or weekly, a folder, the backup password, the newest 8 kept, and an optional locked copy on Plenty Connect at 8 MB or less). They include the files.
- **Recycle bin:** warranties, claims and files (§4 #9). Bring it back, Empty bin.
- **Notifications** (`…Settings Notifications.png`): header "When Plenty Warranty reminds you, and about what".
  - **Reminders:**
    - when joined and using the household's: the note "These are the household's settings, set by its admins. Change any of them to use your own."
    - Remind me (90/30/7 · 60/30/7 · 30/7 · 30/7/on the day · 30 · 14/3 · 7/1 · on the day · none; default **30 and 7 days before**)
    - At about (6 am to 9 pm; default **9:00 am**)
    - On the day it ends (switch, **on**)
    - Nudge about open claims (Never / every 7, 14, 30 days; default **14**)
    - Whose warranties, when joined (Just mine / Mine, and ones shared with me to change; default **Just mine**)
    - Use the household's settings, when joined and using your own
  - Then the note "A warranty can have its own reminders: open it, then Reminders."
  - **For everyone (admins):** the note and the same four rows.
  - Android's notification settings come last.
- **Permissions:** Notifications ("To remind you before a warranty ends, and about claims that have been open a while.") · Camera ("To take a photo of a receipt, the thing itself or its serial number label. Only when you tap Take a photo or Scan a receipt.").
- **Privacy and security:** App lock · Hide from screenshots · **What leaves this phone:** today's text (`wr_privacy`), updated to name the scanner (on the phone only) · Our promise.
- **Language and region / Format:** shared. Dates in the region's format; prices in Format's currency unless a warranty says otherwise; "day first" reading of typed or imported dates follows the region.
- **Help:** the repo's `#help`. **Send feedback:** shared. **About:** §4 #16.

## 8. Rules the engine must keep

### 8.1 Lengths and end dates

- A warranty ends:
  - on its **end date typed by hand** (`expiresOn`), if there is one;
  - otherwise on **bought + years + months + days**, adding years, then months, then days, calendar-correct (31 January + 1 month = 28 or 29 February);
  - **never**, if it's for life;
  - with **no end date** if there's no bought date or no length.
- **Days left** = end − today in whole days: 0 on the last day, negative after.
- **Status:** For life · No end date · Ended (days left < 0) · Ending soon (0 to "Ending soon" days) · Covered.
- **"Ends in" words** (today's `Words.left`, exactly):
  - 0 days: "Ends today"; 1 to 59: "Ends in N days"; 60 to 729: "Ends in N months" (days ÷ 30); 730 and over: "Ends in N years" (days ÷ 365).
  - After the end, the same steps: "Ended N days / months / years ago".
  - For life: "For life". No end: "No end date". The top card of a warranty says "Covered for life".
  - Write test vectors from it.
- **The usual length of a new one** = your own if set, otherwise the household's (when joined), otherwise 12 months. Shown as "1 year", "18 months", "None".

### 8.2 Reminders (the daily check)

- Once a day, a little after the hour chosen, plus whenever the app opens.
- **For each warranty that's yours** (or that you can change, when Whose = all), **not archived, not for life**:
  - the days before its end come from its own list, or the usual one;
  - remind at the **smallest mark it has reached** that hasn't been said yet;
  - on the day it ends, or the first day after if the phone was off, up to a week late.
- **Each reminder is said once** (a key per warranty, mark and end date). Changing the end date makes the marks new.
- **Open claims:** on the chase-up day, then every N days while open, or every N days from the claim date when there's no chase-up day. Never when N is 0.
- Reminder settings arriving from a file, Transfer or another device move the reminders straight away, without opening Settings (today's fix).
- Lists of days: whole days 0 to 365, biggest first, no repeats, 6 at most.

### 8.3 Money and dates people type

- Prices are kept as **exact decimals** (`rust_decimal`), not doubles, and shown in the warranty's currency or Format's.
- Typed or imported amounts accept "$1,299.00", "1299", "1.299,00 €". The last separator followed by one or two digits is the decimal mark. Amounts are 0 to under 1 trillion.
- Dates accept 2026-03-01 (with a time too), 2026/03/01, 01/03/2026 (day first unless the region writes month first, but a part over 12 decides), 1.3.26, "1 March 2026", "1 Mar 26" and "March 1, 2026". Years are 1900 to 2200; two-digit years mean 20xx. Match today's `Dates.parse` with vectors.

### 8.4 Find my product

- **Only https**, except an address on your own network that the person **typed themselves**.
- A page, a redirect or a picture can never send the app into the person's own network. Check every hop (today's `nextHop` and `PlentyNet.safeToConnect` rules).
- Something typed without a scheme ("jbhifi.com.au/…") gets https://. Any other scheme is refused.
- A link from another app is read with no local addresses allowed.
- **Limits:** the page 8 MB; the picture 12 MB. Its type is sniffed, so only real images are kept.
- **A redirect to a different page** (a shop sending a gone product to a category page) **fills nothing** and says "That link took the app to a different page (the shop may not sell it any more), so nothing was filled in from it."
- **Reads, best first:** schema.org Product in JSON-LD (the richest Product object; the first offer's price and currency; the brand; mpn or model; breadcrumbs for the category; warranty text), then Open Graph and product meta tags, then microdata. The warranty length is read from its words ("2 year warranty", "12 months", "lifetime").
- **Fills only empty boxes** and lists what it filled. Its picture becomes a Photo and the warranty's picture.
- **Problems in today's words:** blocked, error N, offline, slow, too big, not a web page, failed, local picture, local link.
- Today's unit tests and the JB Hi-Fi, The Good Guys and Bunnings cases (screens `07` to `18`) are the guide to the vectors.

### 8.5 Limits

| Thing | Limit |
|---|---|
| A file | 50 MB |
| Files on a warranty | 200 |
| Claims on a warranty | 200 |
| Name | 300 characters |
| Brand, model, shop | 200 characters |
| Category | 100 characters |
| Serial numbers | 50 |
| Tags | 50 |
| Notes | 50,000 characters |
| A claim's words | 20,000 characters |
| Web page | 2,000 characters |
| Years | 0 to 100 |
| Months | 0 to 1,200 |
| Days | 0 to 36,500 |
| Shared files at once | 20 |
| Send to a phone nearby with files | 40 MB with files (more goes without them) |

## 9. Data: what's kept, the takeover, sync, import and export

### 9.1 What today's app keeps (the takeover reads these once, checks them, and moves them into Plenty Core's store)

| Where | Holds | Kept? |
|---|---|---|
| `files/warranties.json` | every warranty: the JSON in `Model.kt` (`toJson`: data plus `id`, `remote`, `rev`, `dirty`, `owner`, `ownerId`, `share`, `viewOnly`, `phoneOnly`) | Yes. Every field |
| `files/attachments/` | the files, named `<8 characters of id>.<ext>`, pointed to by each attachment's `file` | Yes. Move them into the store's files, **by hash** (SHA-256, base64url, 43 characters); keep each attachment's `id`, `name`, `kind`, `mime`, `size`, `hash` |
| `files/warranties.damaged.*.json` | damaged copies kept aside | Leave them, never read |
| `files/warranty_remote_deletes.txt` | server deletes not yet sent | Yes. Send them on the first sync |
| prefs `warranty_prefs` | `default_months`, `sort`, `filter`, `new_place`, `own_reminders`, `remind_days` ("30,7"), `remind_hour`, `soon_days`, `remind_expired`, `claim_days`, `remind_whose`, `reminders_updated` | Yes. The settings file keys stay the same |
| prefs `warranty_server` | `household_defaults` (JSON), `is_admin`, `warracker_url`, `warracker_user` | Yes. This phone's own, never in a settings file or export. The Warracker password was never kept |
| prefs `warranty_uploads` | file hashes still to send to the server | Yes |
| prefs `warranty_told` | `keys`: the reminders already said, as `<warranty id>:<end date>:<days>`, `<warranty id>:<end date>:ended` and `<warranty id>:claim:<claim id>:<round>` | Yes. Nobody gets a reminder twice after the update. A chase-up reminder (§6.7) is a new key form, `<warranty id>:claim:<claim id>:follow:<date>`, so old keys still count |
| Pull marker `warranties-v1`, Plenty Connect join, phone-to-phone pairing, folder sync, bin entries of kind `warranty`, backups settings, App lock | Plenty Core's shared takeover | Yes. Keep the bin kind `warranty` so old entries can be brought back |

### 9.2 Records the app keeps (Rust)

- **Warranty:** as today, plus each claim's `followUp` ("" or a date).
- **Receipt (new):**
  ```
  { "kind": "receipt",
    "file": {id, name, kind: "receipt", mime, size, hash},
    "shop", "date", "price" (number or null), "currency", "notes",
    "created", "updated" }
  ```
  Plus the same where-it-lives fields as a warranty (`remote`, `rev`, `dirty`, `owner`, `ownerId`, `share`, `viewOnly`, `phoneOnly`).

### 9.3 Plenty Connect (protocol v1 unchanged, Standard §19)

- **Collection `warranties`**, records told apart by `kind`:
  - `warranty`: id `<device prefix><id>`; share private / household / chosen people.
  - `receipt` (new): the same rules as a warranty.
  - `prefs`: your reminder settings, id `<this phone>.reminders`, private. Restore takes it over onto this phone's name, as today's fix does.
  - `defaults`: the household's, id `household.warranty-defaults`, owner `household`, share `household:view`, written by admins only. Fields `remind`, `hour`, `soonDays`, `expired`, `claimDays`, `newPlace`, `defaultMonths`.
- **What goes up:** `data()` as today, including the worked-out `expires` field for the web page. `price` and `remind` are sent as `null` when empty, so the server clears them. Fields the app doesn't know are kept (rule 4).
- **Files** go by hash (`uploadFile` / `downloadStream`), streamed over 8 MB. A file not here yet shows "Not on this phone yet" and is fetched.
- **Never sent:** "This phone only" warranties and receipts, and the Warracker address. Moving one to This phone only deletes the server copy and keeps it here.
- **Old phones:** 0.20.4 ignores records whose `kind` isn't `warranty` (its restore, pull and phone-to-phone write all skip them), so receipts on their own are safe beside old phones. **Check this in the takeover and household tests.**
- **Known limit:** a 0.20.4 phone that changes a warranty sends its claims without `followUp`, which clears a chase-up day set on a new phone. Accept it, and say so in the release note's household line: "Update every phone to 0.21.0."
- **Sync timing:** Plenty Core's interval, plus `soon` a few seconds after each change. Feature detection through `hello`, never version numbers.

### 9.4 Import and export (every one must read old files and be read by 0.20.4)

| Format | Out | In |
|---|---|---|
| **Plenty Warranty backup (.zip)** | `warranties.json` (everything) and `files/<…>`, plus a new `receipts.json` for receipts on their own (0.20.4 ignores it). Name `plenty-warranty-YYYY-MM-DD.zip` | Adds only what isn't here (the same warranty from an earlier import isn't added twice); nothing here is changed. Zip entries are size-checked (no zip bombs) |
| **Spreadsheet (.csv)** | Warracker's columns in its order (`ProductName, PurchaseDate, WarrantyDurationYears, WarrantyDurationMonths, WarrantyDurationDays, ExpirationDate, IsLifetime, PurchasePrice, SerialNumber, ProductURL, Vendor, Tags, Notes, Currency, ModelNumber, WarrantyType`), then `Brand, Category, Archived, Claims`. Lists in one cell, joined with commas, or JSON when one has a comma | Any CSV: commas, semicolons or tabs, quotes, line breaks in quotes. Columns matched by name, in many wordings (today's table in `Formats.kt`). Refuses with "That spreadsheet doesn't look like a list of warranties (it needs a column of names, like ProductName or Item)" |
| **A list on paper (PDF)** | A4, warranties that aren't archived, A to Z: What (with the serial) · From · Bought · Ends · Price; "Made 14 December 2026 · 12 warranties". Name `warranties-YYYY-MM-DD.pdf` | — |
| **From a Warracker server** | — | Signs in (`/api/auth/login`), reads `/api/warranties?include_archived=true` and `/api/warranties/archived`, each one's `/claims`, and downloads every file through `/api/secure-file/…`, then signs out. Nothing on Warracker changes. http works only at home. Today's messages, word for word |
| **Send to a phone nearby** | `PLENTYWARRANTY1:` + a backup in base64 (QR, or Wi-Fi when big), without files over the limit | Added as a new one of yours |
| **Settings file** | shared readable JSON; checked by today's rules (`sort`, `filter`, `new_place`, `remind_whose`, `remind_days`), plus `scan_as` (pdf or jpeg) and `scan_edges` | |
| **Choose what to export / Transfer between devices / Backups** | Plenty Core's, with this app's data being the backup zip above | |

## 10. Inventory: the definition of done

Copy this into `docs/REWRITE.md` and tick each one off against the new app.

**Screens:**
- Warranties (grouped, chips, sort, search, empty, no match)
- A warranty (with its ⋮, Share and Reminders pickers)
- Add a warranty and Change warranty (Find my product open and folded)
- Claims · A claim (new, open, closed, view only)
- Receipts (with Not on a warranty yet) · Viewer (photo, PDF, other) · Scan a receipt
- Stats · First open (and "Use Plenty Connect?")
- Settings and every page in §7 · From a Warracker server · Recycle bin
- Widget · notifications (three kinds)

**Features (from the website listing, checked against the code):**
- [ ] Warranties: what, brand, model, serials, category, tags, where and when bought, price and currency, length (chips, other, until a date, for life, none), kind; Ending soon, Covered, Ended at a glance; archive; make a copy
- [ ] Find my product from a pasted or shared page, with today's safety rules and words; Search the web for it
- [ ] Receipts and files: photo, PDF, manuals, documents; shared in from any app (one or several); "What is this file?"; use as its picture; up to 50 MB
- [ ] Reminders: 30 and 7 days and on the day by default, any set, per warranty; household defaults from admins; whose warranties
- [ ] Claims: when, number, status (Warracker's six), what's wrong, what happened, finished on, documents; nudge when open a while
- [ ] Stats: four tiles, still covered worth, next 12 months, by category, shop, whose, claims
- [ ] Household sharing: private, household, chosen people (can edit, view only); This phone only; receipts come too
- [ ] Moves both ways: Warracker server (every file), Warracker or any spreadsheet, backup; out as Warracker's CSV, backup, PDF list
- [ ] Add to calendar: through Plenty Connect's calendar bridge, or the phone's calendar app
- [ ] Share: on Plenty Connect, to a phone nearby by QR code (with files), details as words, its files
- [ ] Sync with another device and folder sync, with files; This phone only stays out
- [ ] The household's usual warranty length (admin)
- [ ] Every Plenty app's shared parts: connect, data, look, privacy, tinker (Standard §8 to §11)
- [ ] **New:** scanner · viewer · receipts on their own · shop, date, price on tiles · notification buttons · Ending soon widget · three shortcuts · chase-up day and Add to calendar for claims · Settings › Receipts · claims and files to the bin · long-press selecting

**Permissions:** internet, network state, notifications, camera (asked at first use). Nothing else.

**Notifications:** Warranties ending (before, on the day) · Claims (nudge). Buttons in §6.5.

## 11. Research and crates

**Looked at already** (ideas only, never code):
- Warracker (sassanix/Warracker): its fields, claim statuses, spreadsheet columns and API, which today's app already matches both ways.
- schema.org Product, Open Graph and microdata: how shops describe a product, for Find my product.
- Real shop pages: JB Hi-Fi reads fully; The Good Guys can redirect a gone product to a category page; Bunnings blocks apps. These are today's screens `07` to `18`.
- Restock's and Plenty Files' scanners: the idea of found edges, straightening and pages into a PDF.
- Plenty Budget's design handover: its receipt photos and reader (§6.1).

**Crates:** these are candidates. Test each on the Pixel 9a, run `cargo deny`, credit each in About and the README, and name them in the outline. Use Plenty Core's own piece first wherever it has one (HTTP, JSON, zip, hashes, dates).

| Job | Crate | Licence | Notes |
|---|---|---|---|
| Reading product pages (HTML) | `scraper` (on `html5ever`) | ISC / MIT or Apache-2.0 | For the meta tags, JSON-LD script blocks and microdata. `tl` (MIT) is the lighter choice if it handles real shop pages as well. Pure Rust |
| JSON-LD, records, backups | `serde`, `serde_json` | MIT or Apache-2.0 | Already in Plenty Core |
| HTTP (Find my product, Warracker) | Plenty Core's `ureq` 3 + rustls | MIT or Apache-2.0 | One request per hop with redirects handled by our own code (§8.4); size caps; timeouts |
| CSV in and out | `csv` | MIT or Unlicense | Sniff the separator ourselves (comma, semicolon, tab) |
| Backup zip | `zip` (in Plenty Core) | MIT | With the entry-size guard |
| PDF list and multi-page scans | `pdf-writer` | MIT or Apache-2.0 | `printpdf` (MIT) if laying out text is much simpler with it |
| Showing PDFs (viewer, thumbnails) | `hayro` | MIT or Apache-2.0 | Pure Rust. If it can't draw real receipts and manuals well enough, `pdfium-render` (MIT or Apache-2.0) wraps PDFium (C++, BSD-3): say so in the outline (Standard §17) |
| Images (thumbnails, scans) | `image` | MIT or Apache-2.0 | JPEG, PNG, WebP, GIF. HEIC isn't covered: open it in another app (§15) |
| Finding edges and straightening | `imageproc` | MIT | Edge and corner finding plus the perspective warp. The cleaning (flatten, brighten, sharpen) is our own code on it |
| Dates | `jiff` | MIT or Unlicense | Calendar-correct adding; today's parse rules are our own code |
| Exact money | `rust_decimal` | MIT | |
| Hashes | Plenty Core's (`sha2`) | MIT or Apache-2.0 | |

## 12. For Plenty Core and the Plenty Connect chat

**Plenty Core first (Standard §17 rule 9; Declan's standing go covers it), because other apps need them too.** Plenty Budget's design handover asks Plenty Core for some of the same pieces (chips in the top bar, selecting in a list, charts with spoken summaries, the receipt reader). Whichever app is built first builds them once, for both. Never twice.
1. `plenty-ui` **receipts**: the tile grid (§6.4), the viewer (§6.2) and the scanner (§6.1, with a text-reading hook for Budget). Plenty Core's **file store by hash** with thumbnails kept once, streaming over 8 MB, and a per-app size cap (Warranty 50 MB, Budget 8 MB).
2. `plenty-ui` **form footer**: a pinned full-width main button above the keyboard (§2), plus "Leave with changes unsaved asks once".
3. `plenty-ui` **TopBar subtitle** (the count line under main-screen titles, and whose a thing is on its own screen).
4. `plenty-ui` **selecting**: long-press selection on lists and grids, with the count and actions in the top bar.
5. `plenty-ui` **chips** that scroll sideways in the top bar, and wrap in a card (claim status).
6. `plenty-ui` **charts**: stat tiles, the month columns and the bar rows (Stats), in the accent, with spoken values.
7. `plenty_shell::notify` **buttons on notifications** that run Rust without opening the app (Archive), and ones that open a place (Start a claim, Update the claim).
8. `plenty_shell::widget` **a list widget** (up to six rows plus a +), and icon shortcuts with fixed ids.
9. The **bin** with per-app kinds whose Bring it back puts a part back into a record (a claim or a file into its warranty).
10. **Date picker** and **Undo** on the "Moved to the bin" message, if not already there.
11. **The Settings header card's icon:** Plenty Core's `SettingsPage` header card has only the title and line, while the layout sheet's page 5 shows the page's icon on a rounded square above them. Add the icon (in the app colour, white), so every app gets it.
12. **Icons:** the twelve this app needs that Plenty Core's set lacks (§7.1.1), in `plenty-ui`, the same style as the rest.

**For the Plenty Connect chat** (it owns the server, the Standard, the layout sheet and the listings):
1. **Server:** the `warranties` collection gets records with `kind: "receipt"` (§9.2). Checked against `plenty-connect` `main`:
   - **Already fine, nothing to change:** the web page's Warranties tab lists only `kind` `warranty` (`public/app.js`), so receipts on their own never show as warranties. A receipt's file is kept, because the server finds every hash anywhere in a record (`fileHashesIn`). The household reminder records are skipped the same way.
   - **To add:** a "Receipts not on a warranty yet" list on the Warranties page (shop, date, price, a download of the file).
   - **To add:** Download data for Warranty (`src/download.mjs`, `case 'warranties'`) filters to `kind` `warranty`, so receipts on their own are left out. Add them as `receipts.json` with their files, in the backup shape of §9.4 (`{app: "warranty", version: 1, warranties: [...], receipts: [...]}` is fine; 0.20.4 ignores `receipts`).
   - **To add:** show a claim's `followUp` ("Chase it up on") wherever the web page shows claims.
   - No new collection, no protocol change, no `hello.features` name (the app needs nothing new from the server to work).
2. **Standard §19.6:** note Declan's exception for Plenty Warranty (seven new things in the rewrite release).
3. **Standard §5.1 and the layout sheet page 2:** allow the small count line under a main screen's title.
4. **Standard §5.3 and the layout sheet page 3:** long forms use one Save pinned to the bottom.
5. **Standard §5.3 "Lists":** grids (receipt tiles) select by long-press too.
6. **`apps.py` and the website listing:** add the scanner, the viewer, receipts on their own, the widget and shortcuts, notification buttons and the claim's chase-up day to Warranty's features when 0.21.0 is released. Also update the privacy page to say the scanner runs on the phone.

## 13. Order of work

1. **Outline** to Declan (crates, order, time). Wait for his go.
2. **Plenty Core gaps** in §12 first, each with tests, in a new Plenty Core release.
3. **The engine:** model, lengths, status, "ends in" words, reminders, money and date parsing (§8), with vectors from today's code and tests.
4. **The takeover** (§9.1), tested against a real 0.20.4 install.
5. **Warranties, A warranty, Add and Change** (Find my product included), **Claims, A claim** (without the new chase-up day), **Receipts** as today, **Stats**.
6. **Sync:** Plenty Connect records, files, prefs, household defaults, server refusals in words; phone-to-phone and folder.
7. **Import and export** (§9.4), Warracker, Send to a phone nearby.
8. **Settings**, every page in §7 (without Receipts).
9. **Notifications** and the daily check (without buttons), calendar.
10. **Check against the inventory (§10)** with every check green, including the household check, before anything new.
11. **The new things** (§6): viewer and tiles, receipts on their own, scanner and Settings › Receipts, chase-up day and claim calendar, notification buttons, widget and shortcuts.
12. **Release 0.21.0 (beta)** when every check passes. Release note: "Rewritten in Rust on Plenty Core. Everything is where it was, plus: scan a receipt (edges found and straightened, several pages into one PDF), see receipts and manuals without leaving the app, keep a receipt before it's on a warranty, and the shop, date and price on every receipt. Reminders have buttons (Start a claim, Add to calendar, Archive), there's an Ending soon widget and shortcuts, and a claim can have a chase-up day on your calendar. Update every phone in the household to 0.21.0." Then the wrap-up, STATUS and the card.

## 14. Checks

- **Unit tests** for:
  - the engine (every example here as vectors)
  - Find my product (saved pages from real shops, the redirect and local-address cases)
  - CSV both ways (Warracker's own export, files made by hand, semicolons, quotes)
  - the backup zip both ways (old in, new read by 0.20.4's rules, size guards)
  - Warracker against a recorded server
  - the takeover
  - reminders (marks reached, said once, late days, claim nudges with and without a chase-up day)
  - the scanner's edges and straightening on sample photos
- **Build, screens:** all six (phone, small phone, tablet, sideways, large text, dim dark). Read every screenshot: this is the first syncing app on Plenty Core. The seed data (`tools/screens_seed.sh`) gains a receipt on its own, a claim with a chase-up day, files on warranties and a two-page PDF.
- **Household check** (debug and release):
  - An old phone's warranties, files, receipts on their own and reminder settings come back.
  - A work phone's stay its own.
  - A **0.20.4 phone and a 0.21.0 phone on one account** keep each other's warranties and files, and the old one ignores receipts on their own.
  - Read its Problems section.
- **Takeover test:** install 0.20.4 and set up:
  - warranties with photos, PDFs and claims
  - a This phone only one
  - a shared one from someone else
  - your own reminder settings
  - an admin's household defaults
  - items in the bin
  - a backup password and App lock
  - Warracker's address

  Update to the new app. Everything is there, no reminder repeats, no file is fetched again from the server, and App lock still locks.
- **Accessibility:** every icon spoken, the tiles and charts read out, 48dp targets, contrast in all three themes (status colours on true black included), and nothing cut off at the largest text.

## 15. Still open

- **"Send to a phone nearby"** and the other "phone" words in pairing: Plenty Core's open question on "phone" or "device" (look changes 1.2.0). Use whatever Core settles. Until then, today's words.
- **HEIC photos:** `image` can't read them. They're kept and open in another app. A HEIC crate (a libheif wrapper, LGPL) would need Declan's yes.
- **The chase-up day and 0.20.4 phones** (§9.3): accepted as a limit unless Declan wants a server-side keep.
- **Make it yours extras** (Style, Corners, Spacing): kept, as Plenty Core decided for Calculator.

## 16. Pictures and where the files go

**What changed in 1.2.0** (the look, checked against Plenty Core's code):
- Settings icons are Plenty Core's real files, bare and in the accent, with the list in §7.1.1. New warranties uses `checklist`, so it doesn't look the same as Permissions. Language and region uses `language`, and About uses `about`.
- The tab you're on has an accent-filled pill. The + is round and 64 px. Header card icons sit on the app colour.
- Plenty Core gaps added: the header card's icon, and the twelve icons it doesn't have yet (§12).
- The pictures are redrawn with these. Their names haven't changed, so they replace the earlier ones. The mock-up page is now `20261214 Plenty Warranty mock-ups 1.1.0.html`.

**What changed in 1.1.0** (after checking against the new-app starter 2.4.0, Plenty Budget's design handover and the server's code):
- "What it's for, and who uses it" (§3), and the research already done (§11), as the starter asks.
- The scanner is built once with per-app settings, so it fits Budget's receipt photos (§6.1).
- Plenty Core pieces shared with Budget are built once (§12).
- The server list says what's already fine and what's still to add, checked against `plenty-connect` (§12).
- The reminders-said keys are named, with the new key form for chase-up days (§9.1).
- The empty Warranties screen keeps today's "Import and export" button.
- The pictures haven't changed.


**Declan puts these in the inbox:**
- This handover → `/srv/plenty-inbox/4-Apps/Warranty/Handovers/`
- The pictures → `/srv/plenty-inbox/4-Apps/Warranty/Designs/`
- `20261212 Plenty Warranty rewrite handover 1.1.0.md` → `/srv/plenty-inbox/9-Old/` (Claude Code does this, updates the card and adds a line to `Inbox-log.md`)

**The pictures** (390 px wide at 2×, true black theme):

| Picture | Shows |
|---|---|
| `20261214 Plenty Warranty Warranties.png` | The main screen, grouped, with the count line, sort and cog (§5.1) |
| `20261214 Plenty Warranty Warranty.png` | A warranty: top card, details, reminders, receipt tiles (§5.2) |
| `20261214 Plenty Warranty Add a warranty.png` | Find my product open, no tick, the pinned Save (§5.3) |
| `20261214 Plenty Warranty Claims.png` | Claims grouped, the chase-up line, "Search claims" (§5.4) |
| `20261214 Plenty Warranty Claim.png` | A claim with Chase it up on, delete under ⋮, pinned Save (§5.5) |
| `20261214 Plenty Warranty Receipts.png` | Not on a warranty yet, tiles with shop, date and price (§5.6, §6.3, §6.4) |
| `20261214 Plenty Warranty Receipt viewer.png` | The viewer (§6.2) |
| `20261214 Plenty Warranty Scan a receipt.png` | The scanner's corners and tools (§6.1) |
| `20261214 Plenty Warranty Stats.png` | Stats with no search bar (§5.7) |
| `20261214 Plenty Warranty First open.png` | First open, one screen (§5.8) |
| `20261214 Plenty Warranty Settings main page.png` | The main page in its fixed order, with Receipts (§7.1) |
| `20261214 Plenty Warranty Settings Notifications.png` | Reminders and the admins' part (§7.5) |
| `20261214 Plenty Warranty Widget and notification.png` | A reminder with buttons, the Ending soon widget, the shortcuts (§6.5, §6.6) |

The mock-ups were drawn as one HTML page in this chat. It's included as `20261214 Plenty Warranty mock-ups 1.1.0.html` (in `Designs/`) so later changes start from it.
