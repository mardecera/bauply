# Bauply (Android / Kotlin)

App nativa Android (Jetpack Compose + Media3) con las features principales del player de escritorio en `apps/desktop`.

## Cómo correr

### Requisitos

- JDK 17+
- Android SDK (`ANDROID_HOME`) con platform 35 y build-tools
- Dispositivo o emulador Android (API 26+)

### Con moon (desde la raíz del monorepo)

```powershell
moon run app:assembleDebug
moon run app:install
moon run app:run
moon run app:check
```

### Con Gradle (dentro de `apps/app`)

```powershell
cd apps/app
.\gradlew.bat :app:assembleDebug
.\gradlew.bat :app:installDebug
adb shell am start -n com.bauply.musicplayer/.MainActivity
```

APK debug: `apps/app/app/build/outputs/apk/debug/app-debug.apk`.

### Android Studio

1. **File → Open** → carpeta `apps/app`
2. Esperar sync de Gradle
3. Run ▶ en un emulador o dispositivo

## Features

| Feature | Implementación |
|---------|----------------|
| Biblioteca | `ACTION_OPEN_DOCUMENT_TREE` (SAF) + scan recursivo |
| Play / pause / prev / next | Media3 ExoPlayer |
| Seek | Waveform tappable |
| Volumen | Slider en player (persistido) |
| Cover | `MediaMetadataRetriever.embeddedPicture` (solo lectura) |
| Tema claro/oscuro | Settings + DataStore |
| Repeat / shuffle | Sí |
| Editar metadata | **No** (pedido móvil) |

## Preferencias

DataStore `bauply_settings`: tema, volumen, repeat, shuffle, última pista, URI de carpeta (persistable).
