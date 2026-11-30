# Flujo de Bauply

Cómo arranca cada app, cómo llega la música a la lista y qué se guarda. El detalle de compilación está en el [README](README.md).

## Escritorio (`apps/desktop`)

Rust + iced. La ventana sale de `main` → `app::run`.

### Arranque

`boot` lee `%APPDATA%\bauply\settings.json` (si no hay `APPDATA`, usa el directorio de trabajo). Abre el dispositivo de audio y aplica el volumen guardado. Si `last_folder` sigue siendo un directorio, lanza un escaneo en segundo plano. La vista inicial es la lista; cuando el escaneo termina y `last_track` sigue en la carpeta, selecciona esa pista y abre el player (sin reproducir sola).

### Elegir carpeta

«Abrir carpeta» abre el diálogo nativo. Al confirmar, se detiene el audio, se vacía la biblioteca y se recorre la carpeta (sin seguir enlaces simbólicos, carpetas ocultas o de sistema, ni archivos de menos de 64 bytes). Entran `mp3`, `flac`, `wav`, `ogg` y `m4a`, hasta 4000 pistas, ordenadas por artista, álbum, número y título. Título, artista, álbum, número, duración y portada salen de los tags; si el archivo no se lee, el título es el nombre del archivo.

### Lista y reproducción

Un clic reproduce la pista y pasa al player. Play/pausa, anterior (si van más de 3 s, vuelve al inicio), siguiente, seek en el waveform, volumen, repetir y aleatorio. Espacio y flechas hacen lo mismo; Esc cierra el menú de pista, el editor o vuelve a la lista. Al terminar una pista, repetir la reinicia; si no, avanza (aleatorio o la siguiente) y al final de la lista se detiene.

El waveform se calcula en segundo plano (energía espectral) y se cachea en memoria y en `%APPDATA%\bauply\waveforms`.

### Persistencia

`settings.json` guarda carpeta, última pista, volumen y tema. Se escribe al cambiar de pista, al soltar el volumen, al cambiar el tema y al cerrar. Repetir, aleatorio y favoritos viven solo en la sesión (el favorito es la ruta del archivo).

### Editor y rename

En la lista, el menú de una pista abre «Editar»: título, artista y portada. Guardar escribe los tags en el archivo. Si el título no está vacío, renombra el archivo en la misma carpeta (caracteres inválidos de Windows fuera, nombres reservados con sufijo `_track`, y `-2`, `-3`… si el nombre ya existe). Si esa pista estaba sonando, el audio se suelta antes de escribir y, si el guardado sale bien, vuelve a sonar. Si los tags se escribieron pero el rename falla, el editor sigue abierto con el error.

## Móvil (`apps/app`)

Kotlin + Compose + Media3. `MainActivity` observa `PlayerViewModel`.

### Arranque

El ViewModel espera el DataStore `bauply_settings`. Si hay una URI de carpeta y el permiso de lectura persistido sigue vigente, escanea y, si la última pista sigue en la lista, abre el player en pausa. Si el permiso caducó, borra la URI y pide elegir la carpeta otra vez. El volumen guardado se aplica al reproductor.

### Elegir carpeta

«Abrir carpeta de música» lanza `ACTION_OPEN_DOCUMENT_TREE`. Si el proveedor acepta el permiso persistible de lectura, la URI se guarda; si no, el escaneo vale solo para esta sesión. El recorrido usa `DocumentsContract` (no hace falta elegir archivos sueltos). Entran extensiones de audio habituales o MIME `audio/`. Título, artista, duración y portada embebida (hasta 512 KiB) salen de `MediaMetadataRetriever`; si faltan tags, el título es el nombre del archivo. La lista se ordena por título.

### Lista y reproducción

Un clic reproduce y abre el player. Play/pausa, anterior (más de 3 s vuelve al inicio), siguiente, seek al tocar el waveform, repetir, aleatorio y favorito. No hay editor de tags: la portada y los metadatos son solo lectura. El player aplica el volumen guardado; Ajustes muestra el porcentaje actual.

### Persistencia

DataStore `bauply_settings`: tema, volumen, repetir, aleatorio, id de la última pista, URI de la carpeta SAF y el conjunto de ids favoritos.
