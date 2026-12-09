# Android guest playback (phase 1)

The debug build provides a touch home screen for playing a YouTube Music track by its 11-character video ID. It shares the Rust InnerTube resolver and translation catalog with desktop. It buffers one AAC track in memory (up to 48 MiB) before opening the rodio output. The tone and keyboard diagnostics remain available beneath the player. The desktop feed, account library and background service are pending. The application ID is com.haiseidk7.ytmrs.


## Toolchain

- Rust 1.100.1, targets aarch64-linux-android and x86_64-linux-android
- cargo-ndk 4.1.2, JDK 17, Gradle 9.6.0 (installed separately until wrapper is generated)
- Android SDK platform 37.2, Build Tools 37.0.0, NDK 28.2.13676358
- AGP 9.4.0; GameActivity 4.4.0 as required by android-activity 0.6.1;
  AppCompat 1.7.1 and AndroidX Core 1.17.0 for GameActivity superclass/interfaces
- minSdk 26, targetSdk 37

From the repository root, in Bash with Android SDK command line tools and JDK installed:

```sh
rustup toolchain install 1.100.1
rustup target add --toolchain 1.100.1 aarch64-linux-android x86_64-linux-android
cargo +1.100.1 install cargo-ndk --version 4.1.2 --locked
sdkmanager "platform-tools" "platforms;android-37.2" "build-tools;37.0.0" "ndk;28.2.13676358"
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/28.2.13676358"
cargo +1.100.1 metadata --manifest-path android/native/Cargo.toml --locked --format-version 1 > /dev/null
cargo +1.100.1 ndk -t arm64-v8a -t x86_64 --platform 26 \
  -o android/app/src/main/jniLibs build --manifest-path android/native/Cargo.toml --locked
gradle -p android :app:assembleDebug
adb install -r android/app/build/outputs/apk/debug/app-debug.apk
adb shell am start -W -n com.haiseidk7.ytmrs/.MainActivity
adb logcat -s YtmAndroidProbe
```

Gradle must be 9.6.0, available at https://services.gradle.org/distributions/gradle-9.6.0-bin.zip.
The native lockfile is committed and both ABI builds use --locked.
The CI workflow uploads it with its debug build. Do not distribute it as a release.

## Device check

1. Install the debug APK on an arm64 phone or x86_64 emulator with a working audio output and access to YouTube Music.
2. Open a public song in YouTube Music. Copy the 11 characters after `v=` from its share URL into **YouTube Music track ID** and tap **Play**.
3. Wait for the spinner, listen for the song, tap **Stop** and confirm silence. Record the song ID, API level, ABI and outcome. Use the separate tone button to distinguish local output issues from guest network failures.
4. Enter accented text using the soft keyboard, rotate and reopen the app. Record keyboard composition separately from physical key input.

The CI emulator checks installation and the first egui callback. Microphone or device listening is needed to confirm audible output. See [the parity matrix](../docs/android-parity.md).
