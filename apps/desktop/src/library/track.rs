use lofty::config::WriteOptions;
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::picture::{Picture, PictureType};
use lofty::prelude::Accessor;
use lofty::read_from_path;
use lofty::tag::Tag;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

/// Caracteres no válidos en un nombre de archivo en Windows.
const WINDOWS_INVALID_NAME_CHARS: &[char] = &['<', '>', ':', '"', '/', '\\', '|', '?', '*'];

/// Pista de audio con metadatos leídos del archivo (o valores de respaldo).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Track {
    pub path: PathBuf,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub track_number: Option<u32>,
    pub duration: Duration,
    /// Bytes de la portada incrustada, si el archivo trae una.
    pub cover: Option<Arc<[u8]>>,
}

/// Resultado de un escaneo de carpeta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scan {
    pub tracks: Vec<Track>,
    /// `true` si se alcanzó [`super::MAX_TRACKS`] y se omitieron pistas.
    pub truncated: bool,
}

/// Lee metadatos de un archivo; si falla, usa el nombre de archivo como título.
///
/// # Parámetros
/// - `path`: ruta del archivo de audio.
///
/// # Retorno
/// [`Track`] con etiquetas leídas o valores de respaldo.
pub fn inspect_track(path: PathBuf) -> Track {
    let fallback = file_title(&path);
    let Ok(tagged) = read_from_path(&path) else {
        return Track {
            path,
            title: fallback,
            artist: String::new(),
            album: String::new(),
            track_number: None,
            duration: Duration::ZERO,
            cover: None,
        };
    };

    let tag = tagged.primary_tag().or_else(|| tagged.first_tag());
    let title = tag
        .and_then(|tag| tag.title())
        .map(|value| value.into_owned())
        .filter(|value| !value.trim().is_empty())
        .unwrap_or(fallback);
    let artist = tag
        .and_then(|tag| tag.artist())
        .map(|value| value.into_owned())
        .unwrap_or_default();
    let album = tag
        .and_then(|tag| tag.album())
        .map(|value| value.into_owned())
        .unwrap_or_default();
    let track_number = tag.and_then(|tag| tag.track());
    let cover = tag.and_then(pick_cover);
    let duration = tagged.properties().duration();

    Track {
        path,
        title,
        artist,
        album,
        track_number,
        duration,
        cover,
    }
}

/// Elige la mejor portada del tag (frontal si hay; si no, la primera).
///
/// # Parámetros
/// - `tag`: etiquetas del archivo.
///
/// # Retorno
/// Bytes de imagen, o `None`.
fn pick_cover(tag: &lofty::tag::Tag) -> Option<Arc<[u8]>> {
    let pictures = tag.pictures();
    if pictures.is_empty() {
        return None;
    }
    let preferred = pictures
        .iter()
        .find(|picture| picture.pic_type() == PictureType::CoverFront)
        .or_else(|| pictures.first())?;
    let data = preferred.data();
    if data.is_empty() {
        None
    } else {
        Some(Arc::from(data.to_vec().into_boxed_slice()))
    }
}

/// Título de respaldo: stem del archivo, o «Pista sin título».
///
/// # Parámetros
/// - `path`: ruta del archivo.
///
/// # Retorno
/// Nombre base del archivo, o el texto de respaldo.
pub fn file_title(path: &Path) -> String {
    path.file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| "Pista sin título".to_string())
}

/// Convierte un título en un stem de archivo seguro para Windows.
///
/// Sustituye caracteres inválidos, colapsa espacios, evita nombres reservados
/// y acota la longitud. No incluye la extensión.
///
/// # Parámetros
/// - `title`: título propuesto (p. ej. el del editor).
///
/// # Retorno
/// Stem sanitizado; si queda vacío, «Pista sin título».
pub fn sanitize_filename_stem(title: &str) -> String {
    let mut cleaned = String::with_capacity(title.len());
    for ch in title.chars() {
        if WINDOWS_INVALID_NAME_CHARS.contains(&ch) || ch.is_control() {
            cleaned.push(' ');
        } else {
            cleaned.push(ch);
        }
    }
    let mut stem = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    // Evita «( » / « )» tras quitar comillas u otros inválidos.
    while stem.contains("( ") {
        stem = stem.replace("( ", "(");
    }
    while stem.contains(" )") {
        stem = stem.replace(" )", ")");
    }
    stem = stem
        .trim_matches(|ch: char| ch == ' ' || ch == '.')
        .to_string();
    if stem.is_empty() {
        return "Pista sin título".to_string();
    }
    if is_windows_reserved_stem(&stem) {
        stem.push_str("_track");
    }
    if stem.chars().count() > 180 {
        stem = stem.chars().take(180).collect();
        stem = stem
            .trim_matches(|ch: char| ch == ' ' || ch == '.')
            .to_string();
        if stem.is_empty() {
            return "Pista sin título".to_string();
        }
    }
    stem
}

fn is_windows_reserved_stem(stem: &str) -> bool {
    let base = stem.split('.').next().unwrap_or(stem);
    matches!(
        base.to_ascii_uppercase().as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

fn extension_suffix(path: &Path) -> std::ffi::OsString {
    match path.extension() {
        Some(ext) if !ext.is_empty() => {
            let mut out = std::ffi::OsString::from(".");
            out.push(ext);
            out
        }
        _ => std::ffi::OsString::new(),
    }
}

fn paths_same_file(a: &Path, b: &Path) -> bool {
    if a == b {
        return true;
    }
    // Windows: el sistema de archivos suele ser case-insensitive.
    a.as_os_str().eq_ignore_ascii_case(b.as_os_str())
}

/// Elige una ruta libre en el mismo directorio: `stem.ext`, o `stem-2.ext`, …
///
/// # Parámetros
/// - `dir`: carpeta destino.
/// - `stem`: nombre base ya sanitizado.
/// - `ext`: extensión con punto (p. ej. `.mp3`), o vacío.
/// - `current`: ruta actual; si coincide con el candidato, se considera libre.
///
/// # Retorno
/// Ruta candidata que no colisiona con otro archivo.
pub fn unique_sibling_path(
    dir: &Path,
    stem: &str,
    ext: &OsStr,
    current: &Path,
) -> PathBuf {
    let mut name = std::ffi::OsString::from(stem);
    name.push(ext);
    let mut candidate = dir.join(name);
    if !candidate.exists() || paths_same_file(&candidate, current) {
        return candidate;
    }
    let mut n: u32 = 2;
    loop {
        let mut name = std::ffi::OsString::from(format!("{stem}-{n}"));
        name.push(ext);
        candidate = dir.join(name);
        if !candidate.exists() || paths_same_file(&candidate, current) {
            return candidate;
        }
        n = n.saturating_add(1);
        if n > 10_000 {
            return candidate;
        }
    }
}

/// Renombra el archivo en su carpeta según el título (sanitizado, sin colisiones).
///
/// Si el título está vacío o el nombre resultante coincide con el actual, no hace nada.
///
/// # Parámetros
/// - `path`: archivo actual.
/// - `title`: nuevo título (ya trimmeado o no).
///
/// # Retorno
/// Ruta final del archivo (la misma si no hizo falta renombrar).
///
/// # Errores
/// Mensaje en español si el sistema no puede renombrar el archivo.
pub fn rename_file_to_title(path: &Path, title: &str) -> Result<PathBuf, String> {
    let title = title.trim();
    if title.is_empty() {
        return Ok(path.to_path_buf());
    }
    let stem = sanitize_filename_stem(title);
    let Some(parent) = path.parent() else {
        return Ok(path.to_path_buf());
    };
    let ext = extension_suffix(path);
    let target = unique_sibling_path(parent, &stem, &ext, path);
    if paths_same_file(&target, path) {
        return Ok(path.to_path_buf());
    }
    fs::rename(path, &target).map_err(|err| {
        format!("No se pudo renombrar el archivo: {err}")
    })?;
    Ok(target)
}

/// Escribe título, artista y (opcional) portada en el archivo con lofty.
///
/// # Parámetros
/// - `path`: archivo de audio a etiquetar.
/// - `title`: título (vacío → se elimina la etiqueta de título).
/// - `artist`: artista (vacío → se elimina).
/// - `cover`: bytes de imagen nueva; `None` deja la portada intacta.
///
/// # Retorno
/// `Ok(())` si los tags quedaron escritos.
///
/// # Errores
/// Mensaje en español si no se puede leer, interpretar la portada o guardar.
pub fn write_track_metadata(
    path: &Path,
    title: &str,
    artist: &str,
    cover: Option<&[u8]>,
) -> Result<(), String> {
    let mut tagged = read_from_path(path).map_err(|err| {
        format!("No se pudo leer el archivo: {err}")
    })?;

    if tagged.primary_tag().is_none() {
        let tag_type = tagged.primary_tag_type();
        tagged.insert_tag(Tag::new(tag_type));
    }

    let tag = tagged
        .primary_tag_mut()
        .ok_or_else(|| "El formato no admite etiquetas editables.".to_string())?;

    let title = title.trim();
    if title.is_empty() {
        tag.remove_title();
    } else {
        tag.set_title(title.to_string());
    }

    let artist = artist.trim();
    if artist.is_empty() {
        tag.remove_artist();
    } else {
        tag.set_artist(artist.to_string());
    }

    if let Some(bytes) = cover {
        if bytes.is_empty() {
            return Err("La imagen de portada está vacía.".to_string());
        }
        let mut picture = Picture::from_reader(&mut &bytes[..]).map_err(|err| {
            format!("No se pudo interpretar la portada: {err}")
        })?;
        picture.set_pic_type(PictureType::CoverFront);
        tag.remove_picture_type(PictureType::CoverFront);
        tag.push_picture(picture);
    }

    tagged
        .save_to_path(path, WriteOptions::default())
        .map_err(|err| format!("No se pudo guardar los metadatos: {err}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Write;

    #[test]
    fn sanitize_strips_invalid_chars_and_reserved_names() {
        assert_eq!(
            sanitize_filename_stem(r#"Black Catcher (From "Black Clover")"#),
            "Black Catcher (From Black Clover)"
        );
        assert_eq!(
            sanitize_filename_stem("Inside Out: Bundle Of Joy"),
            "Inside Out Bundle Of Joy"
        );
        assert_eq!(sanitize_filename_stem("CON"), "CON_track");
        assert_eq!(sanitize_filename_stem("   "), "Pista sin título");
    }

    #[test]
    fn rename_file_to_title_avoids_collision_with_suffix() {
        let dir = std::env::temp_dir().join(format!(
            "bauply-rename-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let a = dir.join("demo.wav");
        let taken = dir.join("Tema.wav");
        write_pcm_wav(&a, 8_000, 1, 1);
        write_pcm_wav(&taken, 8_000, 1, 1);

        let renamed = rename_file_to_title(&a, "Tema").expect("rename");
        assert_eq!(renamed.file_name().unwrap(), "Tema-2.wav");
        assert!(renamed.exists());
        assert!(!a.exists());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn write_metadata_updates_title_artist_and_cover_on_wav() {
        let dir = std::env::temp_dir().join(format!(
            "bauply-meta-write-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let wav_path = dir.join("demo.wav");
        write_pcm_wav(&wav_path, 44_100, 1, 1);

        let mut png = Vec::new();
        {
            let img = ::image::RgbaImage::from_pixel(8, 8, ::image::Rgba([10, 20, 30, 255]));
            let mut cursor = std::io::Cursor::new(&mut png);
            img.write_to(&mut cursor, ::image::ImageFormat::Png)
                .expect("png");
        }

        write_track_metadata(
            &wav_path,
            "Tema de prueba",
            "Artista Bauply",
            Some(&png),
        )
        .expect("write tags");

        let track = inspect_track(wav_path.clone());
        assert_eq!(track.title, "Tema de prueba");
        assert_eq!(track.artist, "Artista Bauply");
        assert!(track.cover.as_ref().is_some_and(|c| !c.is_empty()));

        let _ = fs::remove_dir_all(&dir);
    }

    fn write_pcm_wav(path: &Path, sample_rate: u32, channels: u16, seconds: u32) {
        let bits_per_sample = 16u16;
        let data_len =
            sample_rate * u32::from(channels) * u32::from(bits_per_sample / 8) * seconds;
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
        fs::File::create(path)
            .unwrap()
            .write_all(&bytes)
            .unwrap();
    }
}
