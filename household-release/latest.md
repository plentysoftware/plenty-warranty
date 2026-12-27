# household-release: failure

- commit: c5683af91fa64bdf9172bb181200b77e68ec4e62
- ref: main
- run: https://github.com/plentysoftware/plenty-warranty/actions/runs/52181115216
- time: 2026-12-27T23:08:38Z

## Errors
```
error: could not compile `cfg-if` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
## End of the log
```
> Task :shell:mapReleaseSourceSetPaths
> Task :shell:bundleLibRuntimeToJarRelease
> Task :app:mergeReleaseResources
> Task :shell:compileReleaseLibraryResources
> Task :app:extractProguardFiles
> Task :app:compressReleaseJavaRes NO-SOURCE
> Task :shell:compressReleaseJavaRes NO-SOURCE

> Task :shell:processReleaseManifest
/home/runner/work/plenty-warranty/plenty-warranty/plenty-core/crates/plenty-shell/android/src/main/AndroidManifest.xml:108:9-109:96 Warning:
	activity#com.journeyapps.barcodescanner.CaptureActivity@android:screenOrientation was tagged at AndroidManifest.xml:108 to replace other declarations but no other declaration present

> Task :app:mergeReleaseJavaResource

> Task :app:processReleaseMainManifest
/home/runner/work/plenty-warranty/plenty-warranty/android/app/src/main/AndroidManifest.xml:21:37-70 Warning:
	android:extractNativeLibs should not be specified in this source AndroidManifest.xml file. See https://d.android.com/guide/topics/manifest/application-element#extractNativeLibs for more information.
The AGP Upgrade Assistant can remove the attribute from the AndroidManifest.xml file and update the build file accordingly. See https://d.android.com/studio/build/agp-upgrade-assistant for more information.
/home/runner/work/plenty-warranty/plenty-warranty/android/app/src/main/AndroidManifest.xml:18:5-94 Warning:
	uses-permission#android.permission.USE_FINGERPRINT was tagged at AndroidManifest.xml:18 to remove other declarations but no other declaration present
/home/runner/work/plenty-warranty/plenty-warranty/android/app/src/main/AndroidManifest.xml:19:5-115 Warning:
	uses-permission#android.permission.REQUEST_IGNORE_BATTERY_OPTIMIZATIONS was tagged at AndroidManifest.xml:19 to remove other declarations but no other declaration present

> Task :app:processReleaseManifest
> Task :app:mergeReleaseStartupProfile
> Task :app:generateReleaseAssets UP-TO-DATE
> Task :shell:generateReleaseAssets UP-TO-DATE
> Task :shell:mergeReleaseAssets
> Task :app:mergeReleaseAssets
> Task :app:compressReleaseAssets
> Task :app:extractReleaseVersionControlInfo
> Task :app:processReleaseManifestForPackage
> Task :shell:createFullJarRelease
> Task :shell:extractProguardFiles
> Task :app:processReleaseResources
> Task :shell:generateReleaseLintModel
> Task :app:mergeReleaseGeneratedProguardFiles
> Task :shell:prepareLintJarForPublish
> Task :shell:checkReleaseAarMetadata
> Task :app:generateReleaseLintVitalReportModel
> Task :shell:extractDeepLinksForAarRelease
> Task :app:expandReleaseArtProfileWildcards
> Task :shell:extractReleaseAnnotations
> Task :shell:mergeReleaseConsumerProguardFiles
> Task :shell:mergeReleaseJavaResource
> Task :shell:syncReleaseLibJars
> Task :shell:bundleReleaseLocalLintAar
> Task :shell:writeReleaseLintModelMetadata
> Task :shell:generateReleaseLintVitalModel
> Task :app:collectReleaseDependencies
> Task :app:sdkReleaseDependencyData
> Task :app:writeReleaseAppMetadata
> Task :app:writeReleaseSigningConfigVersions
> Task :shell:lintVitalAnalyzeRelease
> Task :app:lintVitalAnalyzeRelease
> Task :app:lintVitalReportRelease
> Task :app:lintVitalRelease
> Task :app:minifyReleaseWithR8
> Task :app:convertShrunkResourcesToBinaryRelease
> Task :app:optimizeReleaseResources
> Task :app:compileReleaseArtProfile
> Task :app:packageRelease
> Task :app:createReleaseApkListingFileRedirect
> Task :app:assembleRelease
> Task :app:checkRelease
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_3-1798412441980.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-warranty/plenty-warranty/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 7m 34s
80 actionable tasks: 80 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
/tmp/tmp.sc1NlIZlxn/slint.tgz: OK
Slint patched for the private keyboard.
Slint a7e339888d0b4067f283789df3dc60b3f446e124 with the private keyboard, the swipe fix and the warm GL context is in /home/runner/work/plenty-warranty/plenty-warranty/.household/slint.
info: syncing channel updates for 1.101.0-x86_64-unknown-linux-gnu
info: latest update on 2026-12-24 for version 1.101.0 (4fe83d837 2026-12-22)
info: downloading 5 components
warn: the missing active toolchain `1.101.0-x86_64-unknown-linux-gnu` has been auto-installed
warn: this might cause rustup commands to take longer time to finish than expected
info: you may opt out with `RUSTUP_AUTO_INSTALL=0` or `rustup set auto-install disable`
warning: Environment variable `ANDROID_NDK_HOME = "/usr/local/lib/android/sdk/ndk/30.0.16248370"` doesn't match `ANDROID_NDK_ROOT = "/usr/local/lib/android/sdk/ndk/27.3.13750724"`
    Building x86_64 (x86_64-linux-android)
    Updating crates.io index
 Downloading crates ...
  Downloaded block-buffer v0.12.3
  Downloaded signature v3.0.0
  Downloaded serdect v0.4.3
  Downloaded proc-macro-error-attr3 v3.1.1
  Downloaded pem-rfc7468 v1.0.0
  Downloaded cipher v0.5.3
  Downloaded rfc6979 v0.6.0
  Downloaded proc-macro-error3 v3.1.1
  Downloaded ecdsa v0.17.1
  Downloaded rusqlite v0.41.1
  Downloaded zip v9.10.0
  Downloaded curve25519-dalek v5.1.0
  Downloaded libsqlite3-sys v0.39.1
   Compiling proc-macro2 v1.0.107
   Compiling quote v1.0.47
   Compiling unicode-ident v1.0.27
   Compiling libc v0.2.191
   Compiling cfg-if v1.0.5
error[E0463]: can't find crate for `core`
  |
  = note: the `x86_64-linux-android` target may not be installed
  = help: consider downloading the target with `rustup target add x86_64-linux-android`

For more information about this error, try `rustc --explain E0463`.
error: could not compile `cfg-if` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
