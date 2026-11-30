![Bauply](docs/cover.png)

# Bauply

Bauply es un reproductor de música local: abres una carpeta, escuchas MP3, FLAC, WAV, Ogg o M4A y guardas carpeta, volumen y tema entre sesiones. Hay dos apps en un monorepo [Moon](https://moonrepo.dev):

- **Escritorio (Windows):** Rust, iced y rodio en [`apps/desktop`](apps/desktop) — lista, player con waveform, favoritos, editor de tags y rename.
- **Android:** Kotlin, Jetpack Compose y Media3 en [`apps/app`](apps/app) — biblioteca por carpeta SAF, player completo; metadatos y portada solo lectura.

Arranque, biblioteca, reproducción y persistencia: [FLUJO.md](FLUJO.md). Licencia [MIT](LICENSE).

## Estructura

```
.
├── .moon/                 # workspace + toolchains (rust)
├── moon.yml               # aliases root → desktop (escritorio)
├── apps/
│   ├── desktop/           # crate del reproductor de escritorio
│   │   ├── src/
│   │   ├── assets/
│   │   ├── Cargo.toml
│   │   ├── Packager.toml
│   │   └── moon.yml
│   └── app/               # Android Kotlin / Compose
│       ├── app/src/
│       ├── build.gradle.kts
│       ├── gradle/
│       ├── moon.yml
│       └── README.md
├── docs/
│   └── cover.png
├── FLUJO.md
├── LICENSE
└── README.md
```

## Requisitos

### Escritorio (`apps/desktop`)

- Windows 10 o posterior
- Rust estable (`x86_64-pc-windows-msvc`) y herramientas C++ de Visual Studio
- [moon](https://moonrepo.dev/docs/install) en el `PATH` (`~\.moon\bin`)
- Dispositivo de salida de audio

```powershell
winget install Rustlang.Rustup
irm https://moonrepo.dev/install/moon.ps1 | iex
```

### Móvil (`apps/app`)

- JDK 17+
- Android SDK (`ANDROID_HOME`) con platform 35
- Dispositivo o emulador Android (API 26+)
- Android Studio (opcional, para Run ▶)

## Cómo correr

### Escritorio (recomendado: moon)

Desde la **raíz** del monorepo:

```powershell
moon run root:run
# o:
moon run desktop:run
```

Comprobar sin abrir la ventana:

```powershell
moon run root:build
moon run root:check
moon run root:test
```

### Móvil (Android / Kotlin)

```powershell
moon run app:assembleDebug
moon run app:install
moon run app:run
moon run app:check
```

O con Android Studio: **File → Open** → `apps/app` → Run ▶.

Detalle y APIs en `apps/app/README.md`.

### Cargo directo (crate Rust)

```powershell
cd apps/desktop
cargo run
cargo build
cargo check
cargo test
```

Icono de la app de escritorio: `apps/desktop/assets/bauply.ico`.

### Instalador Windows (NSIS)

```powershell
cargo install cargo-packager --locked
winget install NSIS.NSIS
moon run root:installer
```

También: `pwsh ./apps/desktop/scripts/package-installer.ps1`.

Uso escritorio: dos vistas (lista y player). Sin pista previa abre la lista; si hay última pista, abre el player. Portada circular con progreso. Atajos: Espacio, flechas, Esc (lista). Formatos: MP3, FLAC, WAV, Ogg, M4A. Preferencias en `%APPDATA%\bauply\settings.json`.

Uso móvil: biblioteca vía carpeta SAF (`OPEN_DOCUMENT_TREE`), player con play/pause/prev/next/seek/volumen/repeat/shuffle, cover embebida (solo lectura), tema claro/oscuro. Sin edición de metadata.

## Modularización en Rust

Hay dos formas habituales de organizar código:

1. **Módulos en carpetas dentro de un crate** — `src/audio/mod.rs` + archivos hijos (`engine.rs`, etc.). Un solo `Cargo.toml`, límites internos con `mod` / `pub`.
2. **Crates en un workspace** — varios paquetes bajo `[workspace]`, cada uno con su `Cargo.toml`. Mejor cuando hay APIs públicas fuertes, builds independientes o equipos separados.

**Este proyecto usa la opción 1** (un crate en `apps/desktop` con módulos `app`, `audio`, `library`, `settings`). moon orquesta las tareas; no hay Cargo workspace en la raíz todavía. Conviene pasar a workspace de Cargo si algún dominio (p. ej. audio o biblioteca) se reutiliza desde otra app o necesita versionarse por separado.

## GitHub About

Descripción (una línea):

> Reproductor de música para escritorio (Rust) y Android (Kotlin).

Topics: `music-player`, `rust`, `iced`, `kotlin`, `android`, `jetpack-compose`, `moonrepo`
