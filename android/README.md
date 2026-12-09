# Android integration probe (phase 1, incomplete)

This is an isolated development harness, not the Android port of ytm-rs.
It uses the existing eframe/rodio versions and vendored winit/epaint, but does not
yet instantiate the shared backend, audio engine, or Home page. It has no account
or streaming support and is not a release. The package is com.haiseidk7.ytmrs;
a debug APK is incompatible with a differently signed APK without uninstalling.

## Toolchain

- Rust 1.100.1, targets aarch64-linux-android and x86_64-linux-android
- cargo-ndk 4.1.2, JDK 17, Gradle 9.3.1 (installed separately until wrapper is generated)
- Android SDK platform 37.0, Build Tools 36.0.0, NDK 28.2.13676358
- AGP 9.1.1; GameActivity 4.4.0 as required by android-activity 0.6.1;
  AppCompat 1.7.1 and AndroidX Core 1.17.0 for GameActivity superclass/interfaces
- minSdk 26, targetSdk 37

From the repository root, in Bash with Android SDK command line tools and JDK installed:

```sh
rustup toolchain install 1.100.1
rustup target add --toolchain 1.100.1 aarch64-linux-android x86_64-linux-android
cargo +1.100.1 install cargo-ndk --version 4.1.2 --locked
sdkmanager "platform-tools" "platforms;android-37.0" "build-tools;36.0.0" "ndk;28.2.13676358"
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/28.2.13676358"
# Seed the separate lock from the original to preserve compatible dependencies.
test -f android/native/Cargo.lock || cp Cargo.lock android/native/Cargo.lock
cargo +1.100.1 metadata --manifest-path android/native/Cargo.toml --format-version 1 > /dev/null
cargo +1.100.1 ndk -t arm64-v8a -t x86_64 --platform 26 \
  -o android/app/src/main/jniLibs build --manifest-path android/native/Cargo.toml --locked
gradle -p android :app:assembleDebug
adb install -r android/app/build/outputs/apk/debug/app-debug.apk
adb shell am start -W -n com.haiseidk7.ytmrs/.MainActivity
adb logcat -s YtmAndroidProbe
```

Gradle must be 9.3.1, available at https://services.gradle.org/distributions/gradle-9.3.1-bin.zip.
The native lockfile must be reviewed and committed after the first successful resolution;
the initial probe does not contain a fabricated lockfile. The CI workflow uploads the
resolved lockfile with its debug build. Do not distribute it as a release.

Manual checks: see the probe heading, enter accented text via the soft keyboard,
tap the tone button, confirm audible 440 Hz output, rotate and reopen the app.
PROBE_UI_FRAME is a UI callback marker, not a screenshot or proof of visible pixels.
PROBE_AUDIO_DRAINED=true is not proof of audible audio. No background playback yet.

Next: move platform-neutral initialization into shared code, isolate desktop-only
dependencies and APIs, connect the real backend and player, and run desktop checks.
See ../docs/android-parity.md.
