# Android integration

The Android APK is built with Rust + Macroquad. A small Kotlin bridge adapts
Android's system Back action to the Escape key already handled by the Rust game.

## Build

The Android workflow builds the Kotlin bridge and packages it through
`quad.toml`. It compiles ARM64 and ARMv7 native libraries and signs the APK
with a persistent release keystore.

Configure these GitHub Actions repository secrets before running the Android
workflow:

- `ANDROID_KEYSTORE_BASE64`: base64-encoded JKS/PKCS12 keystore file
- `ANDROID_KEYSTORE_PASSWORD`: keystore password
- `ANDROID_KEY_ALIAS`: signing key alias
- `ANDROID_KEY_PASSWORD`: private-key password

Create the keystore locally and store it securely. Never commit the keystore or
its passwords to the repository. Keep a secure backup: every update must use
the same signing key or Android will reject it as an incompatible update.
The workflow intentionally fails instead of publishing an APK signed with a
new ephemeral debug key when these secrets are missing.

## Touch controls

Gameplay has on-screen movement and jump controls. Android taps also select
the visible row in the title, pause, game-over, reset-confirmation and options
menus. On the world map, tapping a visible node moves the selection to it;
tap the selected node again to enter it. The top-right corner remains Back.

## Lifecycle

Miniquad continues to own native surface and activity lifecycle callbacks
(`activityOnResume`, `activityOnPause`, etc.). The Kotlin bridge does not
duplicate native lifecycle state or keep the game running while Android has
paused the Activity.

## Verification boundary

CI verifies compilation, APK packaging, signing and APK signature validity.
Back-button delivery, touch behavior, pause/resume, audio interruptions,
installation and update still require runtime testing on an Android emulator
or physical device.
