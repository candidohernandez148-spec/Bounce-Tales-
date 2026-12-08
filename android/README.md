# Android integration

Bounce Tales is packaged as a native Android APK. The game runtime remains
Rust + Macroquad/Miniquad; Kotlin is limited to the Android Back-button bridge.

## Target configuration

- Application ID: `com.candidohernandez.bouncetales`
- Minimum SDK: 26 (Android 8.0)
- Target SDK: 35
- Native ABIs: `arm64-v8a` and `armeabi-v7a`
- Display: portrait, immersive fullscreen, high-density surface
- Graphics: OpenGL ES 2.0
- Java/Kotlin toolchain: JDK 17; Kotlin bridge compiled against Android API 35

The game renders its original 240×320 logical viewport and scales it to the
device surface. Android does not expose the desktop window-resize/fullscreen
controls; the corresponding fullscreen menu item is hidden on Android.

## Build

The Android workflow builds the Kotlin bridge and packages it through
`quad.toml` and `cargo-quad-apk`. It compiles both native ABIs, checks the
APK package/SDK metadata and native library loader, then signs the APK with a
persistent release keystore.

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

CI verifies Rust host checks, Android APK compilation, native ABI packaging,
manifest metadata, library loading and APK signature validity. Back-button
delivery, touch behavior, pause/resume, audio interruptions and installation
still require runtime testing on an Android emulator or physical device.

## Debug build (pre-release testing)

Every Android workflow run also creates an installable Debug APK alongside the
Release APK. The Debug package uses the separate application ID
`com.candidohernandez.bouncetales.debug`, so it can be installed next to the
Release app without replacing it. It is built with Cargo's default development
profile (debug symbols, no release LTO/stripping) and signed with the generated
Android debug key. It is for local testing only and must not be distributed as
a production release.

To install it without a computer:

1. Open the repository's **Actions** tab on GitHub.
2. Open the latest successful **Android APK** workflow run.
3. Under **Artifacts**, download `bounce-tales-debug-apk` on the phone.
4. Extract the downloaded ZIP and install the APK. If Android asks, allow
   installation from the browser or file manager used to open it.

The Debug and Release apps keep separate application data because they have
different package IDs. The Debug build is not yet proof that the game runs on a
physical device; runtime testing on the target Samsung phone is still required.
