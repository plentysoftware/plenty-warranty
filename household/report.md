# Household check: org.plentysoftware.warranty.debug

## Problems

None found.
Screen: normal, 1080x2400


## Plenty Connect app first


![Plenty Connect app: joined](shots/001-plenty-connect-app-joined.png)  
Plenty Connect app: joined

- the Plenty Connect app joined the test household


## light


![light: first open 1](shots/002-light-first-open-1.png)  
light: first open 1

![light: first open 2](shots/003-light-first-open-2.png)  
light: first open 2

![light: first open 3](shots/004-light-first-open-3.png)  
light: first open 3

![light: main screen](shots/005-light-main-screen.png)  
light: main screen

![light: tab Warranties, tab 1 of 4](shots/006-light-tab-warranties-tab-1-of-4.png)  
light: tab Warranties, tab 1 of 4

![light: tab Claims, tab 2 of 4](shots/007-light-tab-claims-tab-2-of-4.png)  
light: tab Claims, tab 2 of 4

![light: tab Receipts, tab 3 of 4](shots/008-light-tab-receipts-tab-3-of-4.png)  
light: tab Receipts, tab 3 of 4

![light: tab Stats, tab 4 of 4](shots/009-light-tab-stats-tab-4-of-4.png)  
light: tab Stats, tab 4 of 4

![light: settings](shots/010-light-settings.png)  
light: settings

![Settings > Warranties, USD · 2 years](shots/011-settings-warranties-usd-2-years.png)  
Settings > Warranties, USD · 2 years

- Settings > Warranties, USD · 2 years: opened a new screen or dialog

![Settings > Import and export](shots/012-settings-import-and-export.png)  
Settings > Import and export

- Settings > Import and export: opened a new screen or dialog

![Settings > Make it yours](shots/013-settings-make-it-yours.png)  
Settings > Make it yours

- Settings > Make it yours: opened a new screen or dialog

![Settings > Accessibility](shots/014-settings-accessibility.png)  
Settings > Accessibility

- Settings > Accessibility: opened a new screen or dialog

![Settings > Language and region](shots/015-settings-language-and-region.png)  
Settings > Language and region

- Settings > Language and region: opened a new screen or dialog

![Settings > Notification settings, 30 days before, 7 days before](shots/016-settings-notification-settings-30-days-before-7-days-before.png)  
Settings > Notification settings, 30 days before, 7 days before

- Settings > Notification settings, 30 days before, 7 days before: opened a new screen or dialog

![Settings > Plenty Connect](shots/017-settings-plenty-connect.png)  
Settings > Plenty Connect

- Settings > Plenty Connect: opened a new screen or dialog

![Settings > Your data](shots/018-settings-your-data.png)  
Settings > Your data

- Settings > Your data: opened a new screen or dialog

![Settings > Recycle bin](shots/019-settings-recycle-bin.png)  
Settings > Recycle bin

- Settings > Recycle bin: opened a new screen or dialog

![Settings > About Recycle bin](shots/020-settings-about-recycle-bin.png)  
Settings > About Recycle bin

- Settings > About Recycle bin: opened a new screen or dialog

![Settings > Privacy and security](shots/021-settings-privacy-and-security.png)  
Settings > Privacy and security

- Settings > Privacy and security: opened a new screen or dialog

![Settings > Advanced](shots/022-settings-advanced.png)  
Settings > Advanced

- Settings > Advanced: opened a new screen or dialog

- Settings > Help: opened another app (com.android.chrome)

![Settings > About](shots/023-settings-about.png)  
Settings > About

- Settings > About: opened a new screen or dialog


## Scenarios (checked on the server)


- first install, after the Plenty Connect app: {"devices": [["Google sdk_gphone64_x86_64", "dev_6pNd72oY.", "on", null]], "records": {}}

![reinstalled: first open 1](shots/024-reinstalled-first-open-1.png)  
reinstalled: first open 1

![reinstalled: first open 2](shots/025-reinstalled-first-open-2.png)  
reinstalled: first open 2

![reinstalled: first open 3](shots/026-reinstalled-first-open-3.png)  
reinstalled: first open 3

![reinstalled: after Use Plenty Connect](shots/027-reinstalled-after-use-plenty-connect.png)  
reinstalled: after Use Plenty Connect

- uninstalled and installed again: {"devices": [["Google sdk_gphone64_x86_64", "dev_6pNd72oY.", "removed", "dev_HfzYZ-oBxEoZ"], ["Google sdk_gphone64_x86_64", "dev_HfzYZ-oB.", "on", null]], "records": {}}

![reinstalled: main screen](shots/028-reinstalled-main-screen.png)  
reinstalled: main screen

![Plenty Connect page](shots/029-plenty-connect-page.png)  
Plenty Connect page

![left Plenty Connect](shots/030-left-plenty-connect.png)  
left Plenty Connect

- left and joined again: {"devices": [["Google sdk_gphone64_x86_64", "dev_6pNd72oY.", "removed", "dev_HfzYZ-oBxEoZ"], ["Google sdk_gphone64_x86_64", "dev_HfzYZ-oB.", "on", null]], "records": {}}
# The test household

- Declan (admin): the app on the emulator joins as him.
- Sam: shares a calendar (Sam's footy), a note (Holiday ideas) and a list (Camping gear) with Declan, can edit;
  keeps a diary note and a text to himself (Declan must not see them).
- The household: Family calendar (with Dinner at Nan's), School terms (a calendar link, from the server),
  Groceries list, a Wi-Fi note (view only), Aunty May (a family contact), a library card in Wallet.
- Declan's old phone (removed from the server): one of each thing for every app, "From your old phone (…)". They must come back.
- Declan's work phone (still on the server): one of each, "From your other phone (…)". They stay that phone's.
- Recordings (with their audio): one from the old phone, one from the work phone, and "Sam's voice memo" shared with Declan, view only.
- Recipes: a meal on the plan with each recipe. Files: Declan's settings with two clouds, from the old phone.
- Talk: a contact, a call and a text from each phone (and the same for Contacts, Phone and Messages on their own).

## Server log
```
plenty-connect: not set up yet. Open the web page and use this setup code: TEST-HOUS-EHLD
Plenty Connect 0.16.0 on port 8787, data in /tmp/household-iVLXYB
```
