#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod audio;
mod library;
mod settings;

/// Punto de entrada: arranca la aplicación iced.
///
/// # Retorno
/// `Ok(())` al cerrar con normalidad.
///
/// # Errores
/// Error de iced si falla el arranque.
fn main() -> iced::Result {
    app::run()
}
