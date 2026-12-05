# household-release: success

- commit: eb378b2d84122cb4cd18dc93dea8cf75528e2dfd
- ref: main
- run: https://github.com/plentysoftware/plenty-warranty/actions/runs/47501417255
- time: 2026-12-05T09:25:53Z

## Errors
```
```
## End of the log
```
w: file:///home/runner/work/plenty-warranty/plenty-warranty/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/fossify/commons/views/RenamePatternTab.kt:135:24 Java type mismatch: inferred type is 'Date?', but 'Date' was expected.
w: file:///home/runner/work/plenty-warranty/plenty-warranty/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/fossify/commons/views/bottomactionmenu/BottomActionMenuItemPopup.kt:124:35 'val defaultDisplay: Display!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-warranty/plenty-warranty/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/fossify/commons/views/bottomactionmenu/BottomActionMenuItemPopup.kt:124:50 'val width: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-warranty/plenty-warranty/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/fossify/commons/views/bottomactionmenu/BottomActionMenuView.kt:144:35 'val defaultDisplay: Display!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-warranty/plenty-warranty/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/fossify/commons/views/bottomactionmenu/BottomActionMenuView.kt:144:50 'val width: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-warranty/plenty-warranty/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/plentysoftware/connect/ConnectJoinActivity.kt:222:32 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-warranty/plenty-warranty/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/plentysoftware/connect/ConnectJoinActivity.kt:235:32 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-warranty/plenty-warranty/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/plentysoftware/connect/FamilyContacts.kt:301:24 Unnecessary non-null assertion (!!) on a non-null receiver of type 'JsonObject'.
w: file:///home/runner/work/plenty-warranty/plenty-warranty/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/ColourDialog.kt:54:13 'lateinit' is unnecessary: definitely initialized in constructors.
w: file:///home/runner/work/plenty-warranty/plenty-warranty/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/ColourDialog.kt:55:13 'lateinit' is unnecessary: definitely initialized in constructors.
w: file:///home/runner/work/plenty-warranty/plenty-warranty/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/ColourDialog.kt:56:13 'lateinit' is unnecessary: definitely initialized in constructors.
w: file:///home/runner/work/plenty-warranty/plenty-warranty/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/ColourDialog.kt:57:13 'lateinit' is unnecessary: definitely initialized in constructors.
w: file:///home/runner/work/plenty-warranty/plenty-warranty/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/PlentySettingsScreen.kt:433:30 'var isChecked: Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-warranty/plenty-warranty/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/plentysoftware/ui/PlentyUi.kt:356:30 'var isChecked: Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-warranty/plenty-warranty/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:155:16 'var statusBarColor: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-warranty/plenty-warranty/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:156:16 'var navigationBarColor: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-warranty/plenty-warranty/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:344:20 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-warranty/plenty-warranty/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:366:32 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-warranty/plenty-warranty/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:426:32 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.

> Task :plenty-apps:commons:compileReleaseJavaWithJavac
> Task :plenty-apps:commons:mergeReleaseGeneratedProguardFiles
> Task :plenty-apps:commons:exportReleaseConsumerProguardFiles
> Task :plenty-apps:commons:compressReleaseJavaRes
> Task :plenty-apps:commons:bundleLibCompileToJarRelease
> Task :plenty-apps:commons:bundleLibRuntimeToJarRelease

> Task :app:compileFossReleaseKotlin
w: file:///home/runner/work/plenty-warranty/plenty-warranty/.household/plenty-connect/android/app/src/main/kotlin/org/plentysoftware/connect/app/SignInActivity.kt:35:50 Unnecessary non-null assertion (!!) on a non-null receiver of type 'String'.

> Task :app:compileFossReleaseJavaWithJavac
> Task :app:mergeFossReleaseGeneratedProguardFiles
> Task :app:compressFossReleaseJavaRes
> Task :app:mergeFossReleaseJavaResource
> Task :app:expandFossReleaseArtProfileWildcards
> Task :app:minifyFossReleaseWithR8
> Task :app:compileFossReleaseArtProfile
> Task :app:convertShrunkResourcesToBinaryFossRelease
> Task :app:optimizeFossReleaseResources
> Task :app:packageFossRelease
> Task :app:createFossReleaseApkListingFileRedirect
> Task :app:assembleFossRelease
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_3-1796461720571.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-warranty/plenty-warranty/.household/plenty-connect/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 2m 49s
69 actionable tasks: 69 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
/home/runner/work/plenty-warranty/plenty-warranty/.household/plenty-apps/tools/screens.py:505: DeprecationWarning: Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.
  n = find(name, clickable_only=True) or n
/home/runner/work/plenty-warranty/plenty-warranty/.household/plenty-apps/tools/screens.py:505: DeprecationWarning: Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.
  n = find(name, clickable_only=True) or n
/home/runner/work/plenty-warranty/plenty-warranty/.household/plenty-apps/tools/screens.py:505: DeprecationWarning: Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.
  n = find(name, clickable_only=True) or n
/home/runner/work/plenty-warranty/plenty-warranty/.household/plenty-apps/tools/screens.py:505: DeprecationWarning: Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.
  n = find(name, clickable_only=True) or n
/home/runner/work/plenty-warranty/plenty-warranty/.household/plenty-apps/tools/screens.py:349: DeprecationWarning: Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.
  tap(find(name) or n)          # change it back
/home/runner/work/plenty-warranty/plenty-warranty/.household/plenty-apps/tools/screens.py:349: DeprecationWarning: Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.
  tap(find(name) or n)          # change it back
/home/runner/work/plenty-warranty/plenty-warranty/.household/plenty-apps/tools/screens.py:349: DeprecationWarning: Testing an element's truth value will always return True in future versions.  Use specific 'len(elem)' or 'elem is not None' test instead.
  tap(find(name) or n)          # change it back
Screen: normal, 1080x2400

## Plenty Connect app first

- the Plenty Connect app joined the test household

## light

- light: main screen: opened From your old phone (warranty). Bosch. Covered. Ends in 21 months
- light: main screen: opened From your other phone (warranty). Bosch. Covered. Ends in 21 months
- light: tab Warranties, tab 1 of 4: opened From your old phone (warranty). Bosch. Covered. Ends in 21 months
- Settings > Warranties, USD · 2 years: opened a new screen or dialog
- Settings > Import and export: opened a new screen or dialog
- Settings > Make it yours: opened a new screen or dialog
- Settings > Accessibility: opened a new screen or dialog
- Settings > Language and region: opened a new screen or dialog
- Settings > Notification settings, 30 days before, 7 days before: opened a new screen or dialog
- Settings > Plenty Connect: opened a new screen or dialog
- Settings > Your data: opened a new screen or dialog
- Settings > Recycle bin: opened a new screen or dialog
- Settings > About Recycle bin: opened a new screen or dialog
- Settings > Privacy and security: opened a new screen or dialog
- Settings > Advanced: opened a new screen or dialog
- Settings > Help: opened another app (com.android.chrome)
- Settings > Settings: opened a new screen or dialog
- Settings > Settings > Warranties, USD · 2 years: opened a new screen or dialog
- Settings > Settings > Import and export: opened a new screen or dialog
- Settings > Settings > Make it yours: opened a new screen or dialog
- Settings > Settings > Accessibility: opened a new screen or dialog
- Settings > Settings > Language and region: opened a new screen or dialog
- Settings > Settings > Notification settings, 30 days before, 7 days before: opened a new screen or dialog
- Settings > Settings > Plenty Connect: opened a new screen or dialog
- Settings > Settings > Your data: opened a new screen or dialog
- Settings > Settings > Recycle bin: opened a new screen or dialog
- Settings > Settings > About Recycle bin: opened a new screen or dialog
- Settings > Settings > Privacy and security: opened a new screen or dialog
- Settings > Settings > Advanced: opened a new screen or dialog
- Settings > Settings > Help: opened another app (com.android.chrome)
- Settings > Settings > About: opened a new screen or dialog
- Settings > by: **nothing happened**
- Settings > Warranties, tab 1 of 4: **nothing happened**
- Settings > Claims, tab 2 of 4: changed something on the page
- Settings > Receipts, tab 3 of 4: changed something on the page
- Settings > Stats, tab 4 of 4: changed something on the page

## Scenarios (checked on the server)

- first install, after the Plenty Connect app: {"devices": [["Old Pixel", "dev_clDdbrAK.", "removed", null], ["Work phone", "dev_xHuDpj1U.", "on", null], ["Google sdk_gphone64_x86_64", "dev_rjmXUZeJ.", "on", null]], "records": {"warranties": {"dev_rjmXUZeJ.": 1, "dev_xHuDpj1U.": 1}}}
- uninstalled and installed again: {"devices": [["Old Pixel", "dev_clDdbrAK.", "removed", null], ["Work phone", "dev_xHuDpj1U.", "on", null], ["Google sdk_gphone64_x86_64", "dev_rjmXUZeJ.", "removed", "dev_PU8W8pzZkfCG"], ["Google sdk_gphone64_x86_64", "dev_PU8W8pzZ.", "on", null]], "records": {"warranties": {"dev_PU8W8pzZ.": 1, "dev_xHuDpj1U.": 1}}}
- left and joined again: {"devices": [["Old Pixel", "dev_clDdbrAK.", "removed", null], ["Work phone", "dev_xHuDpj1U.", "on", null], ["Google sdk_gphone64_x86_64", "dev_rjmXUZeJ.", "removed", "dev_PU8W8pzZkfCG"], ["Google sdk_gphone64_x86_64", "dev_PU8W8pzZ.", "on", null]], "records": {"warranties": {"dev_PU8W8pzZ.": 1, "dev_xHuDpj1U.": 1}}}
2 problems
```
