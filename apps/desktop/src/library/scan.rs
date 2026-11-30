use super::track::{inspect_track, Scan};
use super::MAX_TRACKS;
use std::fs;
use std::path::Path;

const MAX_DEPTH: usize = 10;

/// Recorre una carpeta en busca de audio compatible, ordena las pistas y respeta [`MAX_TRACKS`].
///
/// Omite enlaces simbólicos, archivos muy pequeños y directorios conocidos como ruido.
/// Si hay más de [`MAX_TRACKS`] pistas, marca [`Scan::truncated`].
///
/// # Parámetros
/// - `root`: carpeta raíz a escanear.
///
/// # Retorno
/// [`Scan`] con las pistas encontradas y si se truncó el resultado.
pub fn scan_folder(root: &Path) -> Scan {
    let mut tracks = Vec::new();
    let mut truncated = false;
    let mut stack = vec![(root.to_path_buf(), 0usize)];

    while let Some((dir, depth)) = stack.pop() {
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(_) => continue,
        };

        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_symlink() {
                continue;
            }
            if file_type.is_dir() {
                if depth < MAX_DEPTH && !is_skipped_dir(&path) {
                    stack.push((path, depth + 1));
                }
                continue;
            }
            if !file_type.is_file() || !is_audio_path(&path) {
                continue;
            }
            if entry.metadata().map(|meta| meta.len() < 64).unwrap_or(true) {
                continue;
            }
            tracks.push(inspect_track(path));
            if tracks.len() >= MAX_TRACKS {
                truncated = true;
                break;
            }
        }

        if truncated {
            break;
        }
    }

    tracks.sort_by(|left, right| {
        fold_key(&left.artist)
            .cmp(&fold_key(&right.artist))
            .then(fold_key(&left.album).cmp(&fold_key(&right.album)))
            .then(
                left.track_number
                    .unwrap_or(u32::MAX)
                    .cmp(&right.track_number.unwrap_or(u32::MAX)),
            )
            .then(fold_key(&left.title).cmp(&fold_key(&right.title)))
            .then(left.path.cmp(&right.path))
    });

    Scan { tracks, truncated }
}

/// Indica si la extensión (sin distinguir mayúsculas) es mp3, flac, wav, ogg o m4a.
///
/// # Parámetros
/// - `path`: ruta del archivo a comprobar.
///
/// # Retorno
/// `true` si la extensión es de audio compatible.
pub fn is_audio_path(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            matches!(
                ext.to_ascii_lowercase().as_str(),
                "mp3" | "flac" | "wav" | "ogg" | "m4a"
            )
        })
}

/// Clave de ordenación: recorta y pasa a minúsculas.
///
/// # Parámetros
/// - `value`: texto a normalizar.
///
/// # Retorno
/// Cadena recortada en minúsculas.
fn fold_key(value: &str) -> String {
    value.trim().to_lowercase()
}

/// Carpetas que el escaneo no entra (ocultas, sistema o típicas de build).
///
/// # Parámetros
/// - `path`: ruta del directorio candidato.
///
/// # Retorno
/// `true` si el escaneo debe omitir esa carpeta.
fn is_skipped_dir(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return true;
    };
    if name.starts_with('.') || name.starts_with('$') {
        return true;
    }
    matches!(
        name.to_ascii_lowercase().as_str(),
        "node_modules"
            | "target"
            | "windows"
            | "appdata"
            | "program files"
            | "program files (x86)"
            | "system volume information"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_extensions_are_case_insensitive() {
        assert!(is_audio_path(Path::new("tema.MP3")));
        assert!(is_audio_path(Path::new("tema.flac")));
        assert!(is_audio_path(Path::new("tema.wav")));
        assert!(is_audio_path(Path::new("tema.ogg")));
        assert!(is_audio_path(Path::new("tema.m4a")));
        assert!(!is_audio_path(Path::new("caratula.jpg")));
        assert!(!is_audio_path(Path::new("notas.txt")));
    }

    #[test]
    fn wav_scan_reads_duration_and_ignores_other_files() {
        let dir = std::env::temp_dir().join(format!("music-player-scan-{}", std::process::id()));
        let nested = dir.join("disco");
        fs::create_dir_all(&nested).unwrap();
        let wav_path = nested.join("silencio.wav");
        write_pcm_wav(&wav_path, 44_100, 1, 1);
        fs::write(dir.join("notas.txt"), b"hola").unwrap();

        let scan = scan_folder(&dir);
        assert_eq!(scan.tracks.len(), 1);
        assert!(!scan.truncated);
        let track = &scan.tracks[0];
        assert_eq!(track.title, "silencio");
        assert_eq!(track.path, wav_path);
        let millis = track.duration.as_millis();
        assert!(
            (900..1100).contains(&millis),
            "duración inesperada: {millis} ms"
        );

        let _ = fs::remove_dir_all(&dir);
    }

    fn write_pcm_wav(path: &Path, sample_rate: u32, channels: u16, seconds: u32) {
        let bits_per_sample = 16u16;
        let data_len = sample_rate * u32::from(channels) * u32::from(bits_per_sample / 8) * seconds;
        let mut bytes = Vec::with_capacity(44 + data_len as usize);
        bytes.extend_from_slice(b"RIFF");
        bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
        bytes.extend_from_slice(b"WAVE");
        bytes.extend_from_slice(b"fmt ");
        bytes.extend_from_slice(&16u32.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&channels.to_le_bytes());
        bytes.extend_from_slice(&sample_rate.to_le_bytes());
        let byte_rate = sample_rate * u32::from(channels) * u32::from(bits_per_sample / 8);
        bytes.extend_from_slice(&byte_rate.to_le_bytes());
        let block_align = channels * (bits_per_sample / 8);
        bytes.extend_from_slice(&block_align.to_le_bytes());
        bytes.extend_from_slice(&bits_per_sample.to_le_bytes());
        bytes.extend_from_slice(b"data");
        bytes.extend_from_slice(&data_len.to_le_bytes());
        bytes.resize(bytes.len() + data_len as usize, 0);
        fs::write(path, bytes).unwrap();
    }
}
