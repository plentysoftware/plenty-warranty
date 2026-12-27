# Household check: org.plentysoftware.warranty.debug

## Problems

- The Plenty Connect app didn't join the test household
- Fresh install: 1 things from Declan's old phone didn't come back (still on the old phone's name: the app doesn't take them over with ConnectRestore yet)
- Reinstall: the new install didn't get a device of its own (it would write over the old install's things)
- Leave and join again: the app wasn't joined to Plenty Connect after the reinstall (its Plenty Connect page offers to join)
- screenshots allowed in org.plentysoftware.warranty.debug before its first start (run-as)

Screen: normal, 1080x2400, text 1x (set up by the workflow)


## Plenty Connect app first


- screenshots allowed in org.plentysoftware.connect.debug before its first start (run-as)

![Plenty Connect app: didn't join](shots/001-plenty-connect-app-didn-t-join.png)  
Plenty Connect app: didn't join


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

![Settings > Plenty Connect > Join Plenty Connect > Yes, use Plenty Connect](shots/010-settings-plenty-connect-join-plenty-connect-yes-use-plenty-c.png)  
Settings > Plenty Connect > Join Plenty Connect > Yes, use Plenty Connect

- Settings > Plenty Connect > Join Plenty Connect > Yes, use Plenty Connect: opened a new screen


## Scenarios (checked on the server)


- first install, after the Plenty Connect app: {"devices": [["s1:x6G2B92kH88lkPn7d7rCmwQMyi67bjDwnVCg91_xm8sn4MxQkQ", "dev_JAWLOVTK.", "removed", null], ["s1:brO86wlCna-N_VtUnfgm8bOZXZRoFMPKymB63CAjM1cwUW7cfkw", "dev_xwATbLpV.", "on", null], ["s1:F9Cip7gvMHuIGU39f35sWwYUb0DE5brePPGmhM2E7HulcPZYUCIEM-Vr9CgFwhiZX1dIqBXc", "dev_usTrUADQ.", "on", null]], "records": {"warranties": {"dev_JAWLOVTK.": 1, "dev_xwATbLpV.": 1}}}

- screenshots allowed in org.plentysoftware.warranty.debug before its first start (run-as)

- uninstalled and installed again: {"devices": [["s1:x6G2B92kH88lkPn7d7rCmwQMyi67bjDwnVCg91_xm8sn4MxQkQ", "dev_JAWLOVTK.", "removed", null], ["s1:brO86wlCna-N_VtUnfgm8bOZXZRoFMPKymB63CAjM1cwUW7cfkw", "dev_xwATbLpV.", "on", null], ["s1:F9Cip7gvMHuIGU39f35sWwYUb0DE5brePPGmhM2E7HulcPZYUCIEM-Vr9CgFwhiZX1dIqBXc", "dev_usTrUADQ.", "on", null]], "records": {"warranties": {"dev_JAWLOVTK.": 1, "dev_xwATbLpV.": 1}}}

![reinstalled: main screen](shots/011-reinstalled-main-screen.png)  
reinstalled: main screen

![Plenty Connect page](shots/012-plenty-connect-page.png)  
Plenty Connect page

![Plenty Connect page: no Disconnect this app](shots/013-plenty-connect-page-no-disconnect-this-app.png)  
Plenty Connect page: no Disconnect this app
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
Plenty Connect 0.35.5 on port 8787, data in /data
```
