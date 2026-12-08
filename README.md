# Bounce Tales para Android

Adaptación de **Bounce Tales** con Rust y [Macroquad](https://macroquad.rs), empaquetada como aplicación Android mediante un puente Kotlin.

Este repositorio se mantiene **exclusivamente para Android**. No se generan ni distribuyen versiones para Windows, Linux o macOS.

## Plataforma y arquitectura

- APK Android para ARM64 (arm64-v8a) y ARMv7 (armeabi-v7a).
- Motor: Rust + Macroquad 0.4.x.
- Integración Android: Kotlin.
- Identificador: `com.candidohernandez.bouncetales`.
- SDK mínimo: Android 8.0 (API 26).

## Compilación automática

Cada push a `main` ejecuta la compilación Android. El flujo comprueba que el APK incluya las bibliotecas nativas correctas para ambas arquitecturas y que la actividad Java cargue `bounce_tales`. El APK firmado se publica como artefacto de GitHub Actions.

[Ver compilaciones y APK de Android](https://github.com/candidohernandez148-spec/Bounce-Tales-/actions/workflows/android.yml)

## Características del juego

- 29 capítulos de campaña (14 originales y 15 nuevos) y el capítulo de bonus original, con huevos ocultos, gemas y puntos de control.
- Tres formas: pelota, piedra y globo.
- Interruptores, puertas, plataformas móviles, resortes, cañones, ventiladores y obstáculos.
- Enemigos que liberar, máquinas hipnóticas y jefe final Hypno Cube.
- Mundos de bosque, mina, fábrica y circo.
- Música y efectos de sonido generados al iniciar.

## Estado de Android

La compilación Android está configurada para ARM64 y ARMv7, con icono adaptativo,
orientación vertical y pantalla completa. La persistencia del progreso requiere
terminar la conexión con el directorio privado de la aplicación Android; no se
da por validada todavía en el dispositivo.

## Comprobaciones del código

Las pruebas de Rust se ejecutan en un runner Linux de GitHub Actions como entorno de CI; eso no genera una versión de escritorio.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

La compilación instalable se realiza mediante el flujo Android con Android SDK, NDK, Kotlin bridge y `cargo-quad-apk`.

## Créditos y licencia

Proyecto fan no oficial basado en Bounce Tales (Rovio/Nokia, 2008). No está afiliado con Rovio ni Nokia. Consulta [LICENSE](LICENSE).
