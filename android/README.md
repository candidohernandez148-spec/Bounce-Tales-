# Android build

Bounce Tales runs its existing Rust + Macroquad game runtime on Android.
The APK is packaged with the Rust-2024-compatible `cargo-quad-apk` fork.

## Requirements

- Rust 1.95.0 (the compatible Cargo API version used by the packaging tool).
- Android SDK Platform 35 and Build Tools 35.0.0.
- Android NDK 28.2.13676358.
- JDK 17 and `zip`.
- Rust targets `aarch64-linux-android` and `armv7-linux-androideabi`.

## Build an APK locally

Install the Android SDK/NDK, then set the environment:

```sh
export ANDROID_HOME="$HOME/Android/Sdk"
export NDK_HOME="$ANDROID_HOME/ndk/28.2.13676358"
rustup toolchain install 1.95.0
rustup target add --toolchain 1.95.0 aarch64-linux-android armv7-linux-androideabi
cargo +1.95.0 install --git https://github.com/hoklims/cargo-quad-apk --locked cargo-quad-apk
cargo +1.95.0 quad-apk build --release --bin bounce_tales
```

The explicit `cargo-quad-apk` package selector is required because the upstream
fork repository also contains a second binary package.
The APK is written under `target/android-artifacts/release/apk/`.
GitHub Actions builds the same targets and uploads the artifact as
`bounce-tales-android-apk`.

## Touch controls

During a level, hold the left and right circles to roll and hold JUMP to jump.
Tap the upper-right pause control to pause/back. Desktop keyboard controls
remain available.

## Kotlin integration status

This milestone uses Macroquad's NativeActivity-based Android runtime so its
OpenGL render loop and input lifecycle remain owned by miniquad. A Kotlin
activity/bridge has not yet been added: it must preserve that native activity
contract rather than replacing the game entry point with a regular Activity.
The Kotlin layer will be added after the APK build is reproducible, then
validated together with pause/resume and back handling on an Android device.
