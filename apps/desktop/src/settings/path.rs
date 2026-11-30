use std::path::PathBuf;

/// Directorio de configuración de la app (`…/bauply`).
///
/// # Retorno
/// Carpeta donde viven `settings.json` y caches auxiliares.
pub fn app_config_dir() -> PathBuf {
    config_root().join("bauply")
}

/// Ruta del archivo `settings.json` de la aplicación.
///
/// # Retorno
/// `…/bauply/settings.json` bajo la raíz de configuración.
pub fn settings_path() -> PathBuf {
    app_config_dir().join("settings.json")
}

/// Directorio de cache de waveforms en disco.
///
/// # Retorno
/// `…/bauply/waveforms`.
pub fn waveforms_dir() -> PathBuf {
    app_config_dir().join("waveforms")
}

/// Raíz de configuración: `%APPDATA%`, o el directorio de trabajo, o `.`.
///
/// # Retorno
/// Directorio base donde se guarda la configuración de la app.
fn config_root() -> PathBuf {
    std::env::var_os("APPDATA")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."))
}
