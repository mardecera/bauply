//! Persistencia de la última carpeta, pista, volumen y tema.

mod path;

pub use path::{settings_path, waveforms_dir};

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

const DEFAULT_VOLUME: f32 = 0.8;

fn default_volume() -> f32 {
    DEFAULT_VOLUME
}

fn default_theme() -> ThemeMode {
    ThemeMode::Light
}

/// Preferencia de apariencia (claro / oscuro).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    Light,
    Dark,
}

/// Preferencias guardadas en JSON bajo la ruta de [`settings_path`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub last_folder: Option<PathBuf>,
    #[serde(default)]
    pub last_track: Option<PathBuf>,
    #[serde(default = "default_volume")]
    pub volume: f32,
    #[serde(default = "default_theme")]
    pub theme: ThemeMode,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            last_folder: None,
            last_track: None,
            volume: DEFAULT_VOLUME,
            theme: ThemeMode::Light,
        }
    }
}

impl Settings {
    /// Carga desde disco; si el archivo falta o no se puede leer, usa [`Default`].
    ///
    /// # Retorno
    /// Preferencias leídas o valores por defecto.
    pub fn load() -> Self {
        let path = settings_path();
        let Ok(text) = fs::read_to_string(path) else {
            return Self::default();
        };
        Self::from_json(&text)
    }

    /// Parsea JSON y normaliza el volumen a [0.0, 1.0].
    ///
    /// # Parámetros
    /// - `text`: contenido JSON de configuración.
    ///
    /// # Retorno
    /// Preferencias parseadas; JSON inválido → valores por defecto.
    pub fn from_json(text: &str) -> Self {
        let mut settings = serde_json::from_str::<Settings>(text).unwrap_or_default();
        if !settings.volume.is_finite() {
            settings.volume = DEFAULT_VOLUME;
        }
        settings.volume = settings.volume.clamp(0.0, 1.0);
        settings
    }

/// Escribe la configuración en disco (crea el directorio padre si hace falta).
///
/// # Retorno
/// `Ok(())` si el JSON quedó escrito.
///
/// # Errores
/// Fallos de E/S o de serialización, como mensaje.
    pub fn save(&self) -> Result<(), String> {
        let path = settings_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|err| err.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|err| err.to_string())?;
        fs::write(path, json).map_err(|err| err.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_clamps_volume_and_reads_folder() {
        let settings = Settings::from_json(r#"{"last_folder":"C:/Musica","volume":3.5}"#);
        assert_eq!(settings.volume, 1.0);
        assert_eq!(settings.last_folder.unwrap(), PathBuf::from("C:/Musica"));
        assert!(settings.last_track.is_none());
    }

    #[test]
    fn broken_json_falls_back_to_defaults() {
        let settings = Settings::from_json("esto no es json");
        assert!(settings.last_folder.is_none());
        assert_eq!(settings.volume, DEFAULT_VOLUME);
    }

    #[test]
    fn missing_volume_uses_default() {
        let settings = Settings::from_json(r#"{"last_folder":null}"#);
        assert!(settings.last_folder.is_none());
        assert_eq!(settings.volume, DEFAULT_VOLUME);
    }

    #[test]
    fn reads_last_track() {
        let settings =
            Settings::from_json(r#"{"last_folder":"C:/Musica","last_track":"C:/Musica/a.mp3"}"#);
        assert_eq!(
            settings.last_track.unwrap(),
            PathBuf::from("C:/Musica/a.mp3")
        );
        assert_eq!(settings.theme, ThemeMode::Light);
    }

    #[test]
    fn reads_dark_theme() {
        let settings = Settings::from_json(r#"{"theme":"dark","volume":0.5}"#);
        assert_eq!(settings.theme, ThemeMode::Dark);
        assert_eq!(settings.volume, 0.5);
    }

    #[test]
    fn missing_theme_defaults_to_light() {
        let settings = Settings::from_json(r#"{"last_folder":"C:/Musica"}"#);
        assert_eq!(settings.theme, ThemeMode::Light);
    }
}
