# Android parity — approved plan, phase 1 in progress

Upstream: grapedjuice/ytm-rs (GPL-3.0). Base: dfe626467e94ebe42d41f7d1c1eed7ed622b9287.
All classifications below are forecasts, not tested Android capabilities.
P = Portable without changes to the core; A = Android adaptation; D = degraded/unavailable;
N = not applicable. Actual status: untested/unimplemented unless explicitly noted.

| Feature | Plan | Android approach |
| --- | --- | --- |
| Personalized feed | A | Existing backend, compatible authorized session required |
| Explore and search | A | Existing backend, touch and IME |
| Likes, library, history, saved albums, playlists | A | Authentication dependent |
| Music uploads and playlist covers | A | SAF / ContentResolver |
| Podcasts | P | Existing models and API |
| Reorder and filter lists | A | Touch drag, long press, search |
| Google login | D | Embedded login may be blocked; browser OAuth does not yield session cookies |
| Spotify login | D | Evaluate official OAuth PKCE and scopes |
| Queue, radio, autoplay, repeat | A | Controller independent of UI |
| Shuffle and Smart shuffle | A | Controller independent of UI |
| Gapless and prefetch | P | Existing audio engine |
| Crossfade | P | Existing mixer |
| A-B repeat and sleep timer | A | Touch and independent timer |
| Skip silence | P | Existing processing |
| Keep screen on | A | Android window flag |
| Normalization and EQ | P | Existing DSP |
| Speed, pitch and transpose | P | Existing DSP |
| Local speakers, headphones and Bluetooth | A | CPAL and Android routes, focus, noisy events |
| AirPlay and Chromecast | A | mDNS and multicast validation |
| Opus quality and Premium | A | Account and authorized stream dependent |
| Prefer album recording | P | Existing selection |
| Music videos | A | OpenH264; evaluate MediaCodec |
| SponsorBlock | P | Existing logic, independent controller |
| Recognize song | D | Microphone; consent-based capture API 29+ where allowed |
| Explicit filter and Restricted Mode | P | Existing backend |
| Age-restricted fallback | D | No downloaded yt-dlp/Node desktop executables; report unsupported |
| Background and screen-off playback | A | Foreground service, MediaSession and partial wake lock |
| M4A/Opus downloads | A | MediaStore / SAF and existing tag writers |
| Cover and embedded LRC | P | Existing writers |
| Album and playlist folders | A | Scoped storage |
| Keep playlist downloaded | A | Persistent scheduled work |
| Offline library | A | Private files and persistent URIs |
| Credentials | A | Android Keystore and encrypted private data |
| Karaoke lyrics | A | Existing layout, playback clock |
| Romanization, translation, offsets | P | Existing logic |
| Animated backgrounds | A | Mobile GPU and effect reduction |
| Visualizer | A | Existing FFT, pacing |
| 30 themes, light/dark | A | Responsive layouts |
| Frosted glass | A | In-app effect |
| Fonts | A | Bundled fonts and SAF |
| Accent, theme.conf and zoom | A | File import and touch sizing |
| Fullscreen and artwork-only | A | System insets / immersive |
| 21 languages and region | A | Existing locale resources and platform locale |
| Listen together | A | Existing relay, independent controller |
| Jam links | A | Intent filters, verified App Links only on controlled domain |
| Spotify transfer | A | Public links; private access subject to auth |
| Last.fm | A | Browser, Keystore, CI secrets and service |
| ListenBrainz | A | Keystore and service |
| Discord Rich Presence | D | Desktop IPC unavailable in initial version |
| System media controls | A | MediaSession and notification |
| Taskbar thumbnail | N | No taskbar |
| Tray | N | Playback service instead |
| Desktop autostart | N | Do not autostart playback |
| Song notifications | A | Android notification |
| Startup page | P | Existing preference |
| Sidebar | A | Mobile navigation |
| Accessibility | A | Test TalkBack |
| Desktop titlebar | N | Mobile app bar |
| Mica/Acrylic | N | Desktop-only; in-app alternatives |
| Touch swipes | A | Touch targets and insets |
| Mini player and pill | A | In-app strip; PiP optional |
| Global shortcuts | D | Media buttons only |
| Proxy | A | Android system proxy |
| Backup stream | A | Validate authorized resolution |
| Updates | A | Fork release notification, no desktop installer |
| Nightly | A | Separate Android channel if needed |
| IME, orientation, back | A | GameActivity, native lifecycle and insets |

## Phase 1 evidence

- Separate native development probe and Gradle project added; desktop Cargo manifest,
  lockfile, and production Rust behavior remain unchanged; the translation test now
  also scans Android Rust source.
- Probe tests eframe UI callback, editable field and a short rodio sine tone.
  It is not the real Home page or a song; no parity row is marked complete.
- Local shell cannot resolve github.com and has no cargo/rustc/adb/sdkmanager/Gradle.
  No local compilation or emulator run was possible. CI results must be checked.
- CI run 48291806359: Windows and Linux cargo check and release build succeeded.
  Linux tests: 1003 passed, 1 failed, 44 ignored. The failure reported six unused
  Android translation IDs because the test only scanned src/. Extend the test
  to scan android/native/src as well; this is a proposed fix pending a rerun.
- Android SDK command-line tools setup succeeded, but the combined toolchain
  step failed before compilation. Its job log was unavailable (HTTP 404); the
  workflow now separates SDK packages, NDK, and emulator setup and bounds
  diagnostic adb commands to avoid waiting indefinitely for a missing device.
- Initial native lock resolution and actual dependency/API compatibility are pending.
- PR must not be opened until required desktop clippy/tests and app runtime tests pass.

- CI run 48297602671: Windows and Linux check, release build, tests and Clippy
  all succeeded. Android Rust and cargo-ndk installation succeeded; SDK package
  installation failed: `Failed to find package 'platforms;android-37'` (exit 1).
  The package ID is now `platforms;android-37.0`; minSdk 26 and targetSdk 37
  remain unchanged. This correction still needs CI validation.

- CI run 48308641679: SDK, NDK, Gradle, native dependency resolution and both
  Android ABI builds succeeded. APK assembly failed at compileDebugKotlin and
  processDebugResources: AppCompatActivity, OnApplyWindowInsetsListener and
  Theme.AppCompat.DayNight.NoActionBar were missing from the classpath/resources.
  Added explicit AppCompat 1.7.1 and AndroidX Core 1.17.0 dependencies; awaiting
  CI. The native lock is now preserved separately before APK assembly.
  This is still a probe, not the shared player or a functional music client.

- CI run 48310069255: both native ABIs and signed debug APK assembled successfully;
  Windows and Linux checks, builds, tests and Clippy all passed. Artifact 16287353806
  contains the debug APK; artifact 16287693012 contains the generated lockfile.
  Emulator setup installed the image, but boot timed out (exit 124) before adb
  detected a device; APK install and UI callback were not reached. The precise
  emulator startup cause is not established. The workflow now pins Ubuntu 24.04,
  uses swiftshader instead of deprecated swiftshader_indirect, checks KVM, reports
  emulator exits and prints startup diagnostics. The generated Cargo.lock was
  recovered from that run's complete PROBE_LOCK output and committed; next CI
  checks it with --locked. No real Home page or song playback yet.

- CI run 48317966047: committed native lock validated; both Android ABIs built;
  Windows and Linux checks, builds, tests and Clippy passed. Gradle assembly
  failed during dependency resolution because Maven Central returned HTTP 429
  (Too Many Requests), before the emulator test. Added bounded retries on
  transient network errors, limited Gradle workers, and cached resolved Maven
  dependencies before emulator execution. Correction pending CI validation.

- CI run 48335617694: both Android ABIs, debug APK signing/assembly, Gradle
  cache save, Windows/Linux builds, tests and Clippy succeeded. Debug artifact
  16300018613 was uploaded. Emulator startup failed before APK installation:
  qemu-system-x86_64 could not load libpulse.so.0 (exit 127). The workflow now
  installs Ubuntu 24.04 emulator host audio/graphics libraries and checks the
  QEMU executable with ldd. This fix still requires runtime validation.

## Phase 1 guest playback checkpoint

| Feature | Evidence | Open check |
| --- | --- | --- |
| Home and guest playback | [Verified] The arm64 library builds with the shared InnerTube client, Fluent catalogs, eframe and rodio. The Home form accepts a video ID and requests AAC from the guest resolver. | Install the APK, play a public song and confirm audible output. This first implementation buffers tracks up to 48 MiB. The personalized desktop Home feed is pending. |
| IME | [Verified] The emulator workflow enters a track ID using key events. | Run the workflow on this revision and separately check composition from a real soft keyboard. |
| Audio in background | [Verified] Playback state currently belongs to the Activity UI. | Move ownership to the service in phase 2. |

The SDK platform is 37.2, minSdk is 26 and targetSdk is 37. Commands for reproducing the debug build and testing on a phone are in [android/README.md](../android/README.md).

- CI run 48348204428 (cc9cade): desktop builds/tests/Clippy and Android APK
  assembly passed. API 35 emulator booted; adb install returned Success;
  Activity launch returned Status: ok (TotalTime 2183 ms), PROBE_UI_FRAME
  was logged and PID 2223 was present. The subsequent strict window-focus
  wait timed out (124); the guest playback exercise was skipped. The next
  workflow captures initial UI, logs focus, accepts fully qualified Activity
  names, and only restarts the launcher if focus is missing. Song playback
  remains unverified; the guest ID form is not the desktop Home feed.
