# Android integration

The Android APK is built with Rust + Macroquad. A small Kotlin bridge adapts
Android's system Back action to the Escape key already handled by the Rust game.

## Build

The Android workflow first builds
`android/bridge/build/libs/android-bridge-all.jar` with Gradle/Kotlin, then
passes that JAR to `cargo-quad-apk` through the root `quad.toml`:

- `comptime_jar_files` makes the bridge visible to javac when compiling
  Macroquad's generated `MainActivity`.
- `runtime_jar_files` includes the Kotlin bridge and Kotlin standard library
  in the APK's DEX output.
- `android/main_activity.inject` overrides `MainActivity.onBackPressed()`
  and calls the Kotlin bridge.

The bridge dispatches Android Escape key-down/key-up events through the
Activity. Macroquad's focused `QuadSurface` receives them through its regular
key listener, and Rust's existing `MenuKeys.back` logic handles pause/resume.

## Lifecycle

Miniquad continues to own native surface and activity lifecycle callbacks
(`activityOnResume`, `activityOnPause`, etc.). The Kotlin bridge does not
duplicate native lifecycle state or keep the game running while Android has
paused the Activity.

## Verification boundary

CI verifies that the Kotlin bridge compiles, that javac can resolve it, and
that D8 packages it into the APK. Back-button delivery and pause/resume still
require runtime testing on an Android emulator or physical device.
