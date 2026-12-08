# Android build

Bounce Tales uses the existing Rust + Macroquad game runtime for Android.
The Android build is packaged with `cargo-quad-apk`; no desktop window or
keyboard is required on a phone.

## Requirements

- Docker (recommended build environment), or the Android SDK/NDK and
  `cargo-quad-apk` installed locally.
- Android ARM64 device (ARMv7 is also included in the build targets).
- Android 8.0 (API 26) or newer.

## Build an APK

From the repository root:

```sh
docker run --rm -v "$PWD:/root/src" -w /root/src \
  notfl3/cargo-apk cargo quad-apk build --release --bin bounce_tales
```

The APK is written under `target/android-artifacts/release/apk/`.
GitHub Actions also builds it on pushes to `main` and exposes it as the
`bounce-tales-android-apk` workflow artifact.

## Touch controls

During a level, hold the left and right circles to roll and hold JUMP to jump.
Tap the upper-left corner to pause/back. The original keyboard controls remain
available on desktop.

## Kotlin integration status

The current Android milestone runs the Macroquad native activity directly,
which is the supported path for its render loop. Kotlin platform services
(lifecycle-aware settings, Android back handling, haptics and future native
menus) will be introduced as a separate bridge after the first APK is
validated on physical devices. The game simulation, levels and rendering stay
in Rust/Macroquad.
