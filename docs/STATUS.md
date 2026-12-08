# Plenty Warranty: status

## Version

0.20.3 (beta), December 2026. Shared code: plenty-apps a1d4cc4.

## What it does now

Warranties with receipts, photos, manuals and claims; reminders before they end; Find my product; Warracker import; Plenty Connect and phone-to-phone sync; the household's usual warranty length.

## In 0.20.1

- The Plenty Connect page names a warranty the server didn't keep and says why, plus how many more.
- Reminders move straight away when reminder settings arrive from a file, Move or another phone.
- Shared code 807f0c0; Screens and Household run on p3-* branches.

## Held (waiting for Declan's go)

- Nothing.

## Fixed during the release checks

- Household check, reinstall: the reminder settings record (`<phone>.reminders`) was left on the old install's name and a second one made (3 records became 4). Restore now takes it over onto this phone's name (`WarrantySync.Restore`, `isReminders`).

## Known issues

- None known. See the latest screens report for checker noise.

## Click-test first

- Move to a new phone over Wi-Fi.
- Import a settings file with different reminder days: reminders follow without opening Settings.

## For the Plenty Connect chat

- Nothing.
