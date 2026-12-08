# Android integration

Bounce Tales is packaged as a native Android APK. The game runtime remains
Rust + Macroquad/Miniquad; Kotlin provides Android Back-button handling and
on-device diagnostics for the Debug package.

## Target configuration

- Application ID: `com.candidohernandez.bouncetales`
- Debug application ID: `com.candidohernandez.bouncetales.debug`
- Minimum SDK: 26 (Android 8.0)
- Target SDK: 35
- Native ABIs: `arm64-v8a` and `armeabi-v7a`
- Display: portrait, immersive fullscreen, high-density surface
- Graphics: OpenGL ES 2.0
- Java/Kotlin toolchain: JDK 17; Kotlin bridge compiled against Android API 35

## Build

The Android workflow builds the Kotlin bridge and packages it through
`quad.toml` and `cargo-quad-apk`. It produces a separate installable Debug APK
and a signed Release APK. CI checks the APK package metadata, native libraries,
Java loader and Release signature.

Configure these GitHub Actions repository secrets before running the Android
workflow:

- `ANDROID_KEYSTORE_BASE64`: base64-encoded JKS/PKCS12 keystore file
- `ANDROID_KEYSTORE_PASSWORD`: keystore password
- `ANDROID_KEY_ALIAS`: signing key alias
- `ANDROID_KEY_PASSWORD`: private-key password

## On-device Debug diagnostics

The Debug package writes a private diagnostic file named
`bounce-tales-debug.log` in its app data directory. Process diagnostics and the
Application-level Activity observer are installed only once per process, so
Activity recreation does not add duplicate observers or exception handlers.
The log records Android/device details, process ID, Activity identity and
lifecycle events, and (on Android 11+) the system's historical process-exit
reasons, including native crashes and low-memory termination when Android
reports them. Uncaught Java/Kotlin exceptions are saved with their stack traces.
The session marker remains active across configuration-driven Activity
recreation and is removed only when the task finishes normally. On the next
Debug process launch, a remaining marker triggers a dialog offering
**Ver informe** and **Compartir informe**.

No storage permission is required: the report stays in the app's private
storage and is shared through Android's standard share sheet. The user can
send it through email, messaging or save it using an installed app.

Important limitation: a native fatal signal (for example SIGSEGV) can terminate
the process without a Rust/Kotlin exception stack trace. In that case the
previous-session marker and lifecycle breadcrumbs are preserved, but the full
native tombstone is not readable by an ordinary app. The report therefore
detects an unexpected shutdown; it does not claim to identify its exact cause.
The report dialog appears on the next launch, so it cannot be displayed if the
Activity fails before Android reaches the injected `onCreate` code.

## Touch controls and lifecycle

Gameplay has on-screen movement and jump controls. Android taps select visible
menu rows and map nodes. Miniquad continues to own native surface and Activity
lifecycle callbacks; the Kotlin bridge does not duplicate native lifecycle
state or keep the game running while Android has paused the Activity.

## Verification boundary

CI verifies compilation and APK packaging. It cannot validate the game on the
target phone. Back-button delivery, touch behavior, pause/resume, audio
interruptions, the crash-report dialog and report sharing still require runtime
testing on an Android device.
