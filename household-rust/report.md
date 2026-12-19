# Household check: org.plentysoftware.warranty.debug

## Problems

- Fresh install after Plenty Connect was joined: the app didn't join through Use Plenty Connect?
- screenshots allowed in org.plentysoftware.warranty.debug before its first start (run-as)

Screen: normal, 1080x2400, text 1x (set up by the workflow)


## Plenty Connect app first


- screenshots allowed in org.plentysoftware.connect.debug before its first start (run-as)

![Plenty Connect app: joined](shots/001-plenty-connect-app-joined.png)  
Plenty Connect app: joined

- the Plenty Connect app joined the test household


## light


![light: main screen](shots/002-light-main-screen.png)  
light: main screen

![light: tab Warranties](shots/003-light-tab-warranties.png)  
light: tab Warranties

![light: tab Claims](shots/004-light-tab-claims.png)  
light: tab Claims

![light: tab Receipts](shots/005-light-tab-receipts.png)  
light: tab Receipts

![light: tab Stats](shots/006-light-tab-stats.png)  
light: tab Stats

![light: settings](shots/007-light-settings.png)  
light: settings

![Settings > Plenty Connect](shots/008-settings-plenty-connect.png)  
Settings > Plenty Connect

- Settings > Plenty Connect: opened a new screen

![Settings > Plenty Connect > Join Plenty Connect](shots/009-settings-plenty-connect-join-plenty-connect.png)  
Settings > Plenty Connect > Join Plenty Connect

- Settings > Plenty Connect > Join Plenty Connect: opened a new screen

![Settings > Plenty Connect > Join Plenty Connect > Scan the QR code](shots/010-settings-plenty-connect-join-plenty-connect-scan-the-qr-code.png)  
Settings > Plenty Connect > Join Plenty Connect > Scan the QR code

- Settings > Plenty Connect > Join Plenty Connect > Scan the QR code: opened a dialog

- Settings > Plenty Connect > Join Plenty Connect > Paste: changed something on the page

![Settings > Plenty Connect > Join Plenty Connect > Paste (changed)](shots/011-settings-plenty-connect-join-plenty-connect-paste-changed.png)  
Settings > Plenty Connect > Join Plenty Connect > Paste (changed)

- Settings > Plenty Connect > Join Plenty Connect > Join: changed something on the page

![Settings > Plenty Connect > Join Plenty Connect > Join (changed)](shots/012-settings-plenty-connect-join-plenty-connect-join-changed.png)  
Settings > Plenty Connect > Join Plenty Connect > Join (changed)

![Settings > Other ways to sync](shots/013-settings-other-ways-to-sync.png)  
Settings > Other ways to sync

- Settings > Other ways to sync: opened a new screen

![Settings > Other ways to sync > Sync with another device, Off](shots/014-settings-other-ways-to-sync-sync-with-another-device-off.png)  
Settings > Other ways to sync > Sync with another device, Off

- Settings > Other ways to sync > Sync with another device, Off: opened a new screen

![Settings > Other ways to sync > Sync with another device, Off > Pair a device](shots/015-settings-other-ways-to-sync-sync-with-another-device-off-pai.png)  
Settings > Other ways to sync > Sync with another device, Off > Pair a device

- Settings > Other ways to sync > Sync with another device, Off > Pair a device: opened a new screen

![Settings > Other ways to sync > Sync through a folder, Off](shots/016-settings-other-ways-to-sync-sync-through-a-folder-off.png)  
Settings > Other ways to sync > Sync through a folder, Off

- Settings > Other ways to sync > Sync through a folder, Off: opened a new screen

- Settings > Other ways to sync > Sync through a folder, Off > Choose folder, None: opened another app (com.google.android.documentsui)

- Settings > Other ways to sync > Sync through a folder, Off > Lock the sync files, With the backup password: changed something on the page

![Settings > Other ways to sync > Sync through a folder, Off > Lock the sync files, With the backup password (changed)](shots/017-settings-other-ways-to-sync-sync-through-a-folder-off-lock-t.png)  
Settings > Other ways to sync > Sync through a folder, Off > Lock the sync files, With the backup password (changed)

![Settings > Your data](shots/018-settings-your-data.png)  
Settings > Your data

- Settings > Your data: opened a new screen

- Settings > Your data > Choose what to export: changed something on the page

![Settings > Your data > Choose what to export (changed)](shots/019-settings-your-data-choose-what-to-export-changed.png)  
Settings > Your data > Choose what to export (changed)

![Settings > Backups](shots/020-settings-backups.png)  
Settings > Backups

- Settings > Backups: opened a new screen

- Settings > Backups > Backup folder, Not chosen: opened another app (com.google.android.documentsui)

- Settings > Backups > How often, Off: changed something on the page

![Settings > Backups > How often, Off (changed)](shots/021-settings-backups-how-often-off-changed.png)  
Settings > Backups > How often, Off (changed)

![Settings > Backups > Keep, The newest 7](shots/022-settings-backups-keep-the-newest-7.png)  
Settings > Backups > Keep, The newest 7

- Settings > Backups > Keep, The newest 7: opened a new screen

![Settings > Backups > Keep, The newest 7 > The newest 2](shots/023-settings-backups-keep-the-newest-7-the-newest-2.png)  
Settings > Backups > Keep, The newest 7 > The newest 2

- Settings > Backups > Keep, The newest 7 > The newest 2: opened a new screen


## Scenarios (checked on the server)


- first install, after the Plenty Connect app: {"devices": [["s1:gsKR_bk0QVhpU1Pj-PdvWMJDU4lawl1E9zsOS1-1c6bhS4uwUQ", "dev_xWtZ0-Ds.", "removed", null], ["s1:bGhgmOEJK2xRZgeIWRFvQRpvznIkm_DlZw-8c5-eNCF4cdZwLDY", "dev_VrLGp68o.", "on", null]], "records": {"warranties": {"dev_VrLGp68o.": 1, "dev_xWtZ0-Ds.": 1}}}
# The test household

- Declan (admin): the app on the emulator joins as him.
- Sam: shares a calendar (Sam's footy), a note (Holiday ideas) and a list (Camping gear) with Declan, can edit;
  keeps a diary note and a text to himself (Declan must not see them).
- The household: Family calendar (with Dinner at Nan's), School terms (a calendar link, from the server),
  Groceries shopping list, a Wi-Fi note (view only), Aunty May (a family contact), a library card in Wallet.
- Declan's old phone (removed from the server): one of each thing for every app, "From your old phone (…)". They must come back.
- Declan's work phone (still on the server): one of each, "From your other phone (…)". They stay that phone's.
- Recordings (with their audio): from the old phone, a plain one, a WAV meeting with a description, transcript and markers, a FLAC
  song idea and a 41 MB WAV lecture (sent in pieces); one from the work phone; and "Sam's voice memo" shared with Declan, view only.
- Recipes: a meal on the plan with each recipe. Warranty: a warranty. Plants: a home with a plant in it. Files: Declan's settings with two clouds, from the old phone.
- Talk: a contact, a call and a text from each phone (and the same for Contacts, Phone and Messages on their own).

## Server log
```
plenty-connect: not set up yet. Open the web page and use this setup code: TEST-HOUS-EHLD
Plenty Connect 0.34.0 on port 8787, data in /tmp/household-hJhbEl
```
