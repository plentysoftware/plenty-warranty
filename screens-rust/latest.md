# screens-rust: failure

- commit: 87f980a873d74f2a8997105f8f9d78325aa4f357
- ref: rust
- run: https://github.com/plentysoftware/plenty-warranty/actions/runs/50246431051
- time: 2026-12-18T07:19:01Z

## Errors
```
error: failed to run custom build command for `plenty-warranty v0.22.0 (/home/runner/work/plenty-warranty/plenty-warranty/crates/app)`

Caused by:
  process didn't exit successfully: `/home/runner/work/plenty-warranty/plenty-warranty/crates/app/target/release/build/plenty-warranty/f82cea641b8cc32c/out/build_script_build` (exit status: 1)
  --- stderr
--
  error: The `accessible-role` property must be a constant expression
      --> /home/runner/work/plenty-warranty/plenty-warranty/crates/app/ui/warranty.slint:1016:50
       |
  1016 | ...                   accessible-role: d.heading == "link" ? AccessibleRole.button : AccessibleRole.text;
       |                                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
## End of the log
```
   Compiling android-activity v0.6.1
   Compiling walkdir v2.5.1
   Compiling lock_api v0.4.14
   Compiling ml-kem v0.3.8
   Compiling poly1305 v0.9.1
   Compiling plenty-crypto v0.31.2 (/home/runner/work/plenty-warranty/plenty-warranty/plenty-core/crates/plenty-crypto)
   Compiling plenty-model v0.31.2 (/home/runner/work/plenty-warranty/plenty-warranty/plenty-core/crates/plenty-model)
   Compiling i18n-embed-impl v0.8.4
   Compiling chrono v0.4.46
   Compiling futures-executor v0.3.34
   Compiling x25519-dalek v3.0.0
   Compiling parley v0.13.0
   Compiling lyon_algorithms v1.0.22
   Compiling lyon_extra v1.1.0
   Compiling i-slint-renderer-skia v1.20.0 (/home/runner/work/plenty-warranty/slint/internal/renderers/skia)
   Compiling aead v0.6.1
   Compiling i-slint-core-macros v1.20.0 (/home/runner/work/plenty-warranty/slint/internal/core-macros)
   Compiling extended v0.1.0
   Compiling i-slint-core v1.20.0 (/home/runner/work/plenty-warranty/slint/internal/core)
   Compiling i-slint-backend-android-activity v1.20.0 (/home/runner/work/plenty-warranty/slint/internal/backends/android-activity)
   Compiling symphonia-format-riff v0.6.1
   Compiling zip v9.9.0
   Compiling chacha20poly1305 v0.11.0
   Compiling rustls v0.23.49
   Compiling x-wing v0.1.1
   Compiling futures v0.3.34
   Compiling parking_lot v0.12.5
   Compiling fluent v0.17.0
   Compiling symphonia-bundle-flac v0.6.1
   Compiling symphonia-format-isomp4 v0.6.1
   Compiling symphonia-codec-aac v0.6.1
   Compiling rust-embed v8.14.0
   Compiling p521 v0.14.1
   Compiling p256 v0.14.0
   Compiling p384 v0.14.0
   Compiling turboshake v0.7.1
   Compiling symphonia-bundle-mp3 v0.6.1
   Compiling symphonia-codec-pcm v0.6.1
   Compiling arc-swap v1.9.5
   Compiling encoding_rs v0.8.44
   Compiling nom v8.0.0
   Compiling proc-macro-error-attr3 v3.1.1
   Compiling alloc-no-stdlib v2.0.4
   Compiling ureq v3.6.0
   Compiling alloc-stdlib v0.2.4
   Compiling proc-macro-error3 v3.1.1
   Compiling i18n-embed v0.16.0
   Compiling symphonia v0.6.1
   Compiling hpke v0.15.3
   Compiling accesskit_android v0.9.1 (/home/runner/work/plenty-warranty/plenty-warranty/plenty-core/vendor/accesskit_android-0.9.1)
   Compiling cookie-factory v0.3.3
   Compiling plenty-pdf v0.31.2 (/home/runner/work/plenty-warranty/plenty-warranty/plenty-core/crates/plenty-pdf)
   Compiling rand v0.10.5
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/plenty-warranty/slint/internal/backends/selector)
   Compiling plenty-protocol v0.31.2 (/home/runner/work/plenty-warranty/plenty-warranty/plenty-core/crates/plenty-protocol)
   Compiling pbkdf2 v0.13.0
   Compiling unicode-normalization v0.1.26
   Compiling salsa20 v0.11.0
   Compiling md-5 v0.10.6
   Compiling secrecy v0.10.3
   Compiling bech32 v0.12.0
   Compiling io_tee v0.1.1
   Compiling strsim v0.11.1
   Compiling multiversion_no_op v1.0.0
   Compiling unicode-properties v0.1.5
   Compiling core_detect v1.0.0
   Compiling stringprep v0.1.5
   Compiling plenty-ui v0.31.2 (/home/runner/work/plenty-warranty/plenty-warranty/plenty-core/crates/plenty-ui)
   Compiling age-core v0.13.0
   Compiling i18n-embed-fl v0.10.1
   Compiling plenty-audio v0.31.2 (/home/runner/work/plenty-warranty/plenty-warranty/plenty-core/crates/plenty-audio)
   Compiling scrypt v0.12.0
   Compiling plenty-sync v0.31.2 (/home/runner/work/plenty-warranty/plenty-warranty/plenty-core/crates/plenty-sync)
   Compiling brotli-decompressor v5.0.3
   Compiling plenty-store v0.31.2 (/home/runner/work/plenty-warranty/plenty-warranty/plenty-core/crates/plenty-store)
   Compiling slint-build v1.20.0 (/home/runner/work/plenty-warranty/slint/api/rs/build)
   Compiling aes v0.9.4
   Compiling ecb v0.2.1
   Compiling cbc v0.2.1
   Compiling md-5 v0.11.0
   Compiling weezl v0.2.1
   Compiling rangemap v1.9.0
   Compiling lopdf v0.48.0
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling plenty-warranty v0.22.0 (/home/runner/work/plenty-warranty/plenty-warranty/crates/app)
   Compiling plenty-shell v0.31.2 (/home/runner/work/plenty-warranty/plenty-warranty/plenty-core/crates/plenty-shell)
   Compiling warranty v0.22.0 (/home/runner/work/plenty-warranty/plenty-warranty/crates/warranty)
   Compiling age v0.13.0
   Compiling slint-macros v1.20.0 (/home/runner/work/plenty-warranty/slint/api/rs/macros)
   Compiling plenty-backup v0.31.2 (/home/runner/work/plenty-warranty/plenty-warranty/plenty-core/crates/plenty-backup)
   Compiling plenty-photo v0.31.2 (/home/runner/work/plenty-warranty/plenty-warranty/plenty-core/crates/plenty-photo)
   Compiling plenty-privacy v0.31.2 (/home/runner/work/plenty-warranty/plenty-warranty/plenty-core/crates/plenty-privacy)
   Compiling warranty-logic v0.22.0 (/home/runner/work/plenty-warranty/plenty-warranty/crates/logic)
   Compiling slint v1.20.0 (/home/runner/work/plenty-warranty/slint/api/rs/slint)
error: failed to run custom build command for `plenty-warranty v0.22.0 (/home/runner/work/plenty-warranty/plenty-warranty/crates/app)`

Caused by:
  process didn't exit successfully: `/home/runner/work/plenty-warranty/plenty-warranty/crates/app/target/release/build/plenty-warranty/f82cea641b8cc32c/out/build_script_build` (exit status: 1)
  --- stderr
  warning: The property 'rotation-angle' has been deprecated: Please use 'transform-rotation' instead
      --> /home/runner/work/plenty-warranty/plenty-warranty/plenty-core/crates/plenty-ui/ui/plenty.slint:5898:175
       |
  5898 | ...px; height: 16px; y: (parent.height - self.height) / 2; rotation-angle: 90deg; accessible-role: none; }
       |                                                            ^^^^^^^^^^^^^^
       |
  warning: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
      --> /home/runner/work/plenty-warranty/plenty-warranty/plenty-core/crates/plenty-ui/ui/plenty.slint:5971:13
       |
  5971 |             viewport-height: rows.preferred-height;
       |             ^^^^^^^^^^^^^^^
  error: The `accessible-role` property must be a constant expression
      --> /home/runner/work/plenty-warranty/plenty-warranty/crates/app/ui/warranty.slint:1016:50
       |
  1016 | ...                   accessible-role: d.heading == "link" ? AccessibleRole.button : AccessibleRole.text;
       |                                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  ["/home/runner/work/plenty-warranty/plenty-warranty/plenty-core/crates/plenty-ui/ui/plenty.slint:5898: The property 'rotation-angle' has been deprecated: Please use 'transform-rotation' instead", "/home/runner/work/plenty-warranty/plenty-warranty/plenty-core/crates/plenty-ui/ui/plenty.slint:5971: The property 'viewport-height' has been deprecated: Please use 'content-height' instead", "/home/runner/work/plenty-warranty/plenty-warranty/crates/app/ui/warranty.slint:1016: The `accessible-role` property must be a constant expression"]
warning: build failed, waiting for other jobs to finish...
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
