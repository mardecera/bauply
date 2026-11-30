//! Iconos SVG incrustados para la UI.

use iced::widget::svg::{self, Svg};
use iced::{Color, Element};

use super::theme::BauplyPalette;
use super::Message;

/// Handle SVG desde bytes incrustados.
///
/// # Parámetros
/// - `bytes`: contenido SVG.
///
/// # Retorno
/// Handle reutilizable del icono.
fn handle(bytes: &'static [u8]) -> svg::Handle {
    svg::Handle::from_memory(bytes)
}

/// Icono SVG coloreado.
///
/// # Parámetros
/// - `bytes`: SVG incrustado.
/// - `size`: lado en px.
/// - `color`: filtro de color.
///
/// # Retorno
/// Widget SVG.
pub fn icon<'a>(bytes: &'static [u8], size: f32, color: Color) -> Element<'a, Message> {
    Svg::new(handle(bytes))
        .width(size)
        .height(size)
        .style(move |_theme, _status| svg::Style { color: Some(color) })
        .into()
}

/// Icono de reproducir.
///
/// # Parámetros
/// - `size`: lado en px.
/// - `color`: tinte del SVG.
///
/// # Retorno
/// Widget del icono.
pub fn play<'a>(size: f32, color: Color) -> Element<'a, Message> {
    icon(include_bytes!("../../assets/icons/play.svg"), size, color)
}

/// Icono de pausa.
///
/// # Parámetros
/// - `size`: lado en px.
/// - `color`: tinte del SVG.
///
/// # Retorno
/// Widget del icono.
pub fn pause<'a>(size: f32, color: Color) -> Element<'a, Message> {
    icon(include_bytes!("../../assets/icons/pause.svg"), size, color)
}

/// Icono de pista anterior.
///
/// # Parámetros
/// - `size`: lado en px.
/// - `color`: tinte del SVG.
///
/// # Retorno
/// Widget del icono.
pub fn prev<'a>(size: f32, color: Color) -> Element<'a, Message> {
    icon(include_bytes!("../../assets/icons/prev.svg"), size, color)
}

/// Icono de pista siguiente.
///
/// # Parámetros
/// - `size`: lado en px.
/// - `color`: tinte del SVG.
///
/// # Retorno
/// Widget del icono.
pub fn next<'a>(size: f32, color: Color) -> Element<'a, Message> {
    icon(include_bytes!("../../assets/icons/next.svg"), size, color)
}

/// Icono de repetir; el acento indica si está activo.
///
/// # Parámetros
/// - `size`: lado en px.
/// - `active`: `true` pinta con el acento de la paleta.
/// - `colors`: paleta activa.
///
/// # Retorno
/// Widget del icono.
pub fn repeat<'a>(size: f32, active: bool, colors: BauplyPalette) -> Element<'a, Message> {
    icon(
        include_bytes!("../../assets/icons/repeat.svg"),
        size,
        if active { colors.accent } else { colors.text },
    )
}

/// Icono de aleatorio; el acento indica si está activo.
///
/// # Parámetros
/// - `size`: lado en px.
/// - `active`: `true` pinta con el acento de la paleta.
/// - `colors`: paleta activa.
///
/// # Retorno
/// Widget del icono.
pub fn shuffle<'a>(size: f32, active: bool, colors: BauplyPalette) -> Element<'a, Message> {
    icon(
        include_bytes!("../../assets/icons/shuffle.svg"),
        size,
        if active { colors.accent } else { colors.text },
    )
}

/// Corazón de favorito (relleno o contorno) sobre el header claro.
///
/// # Parámetros
/// - `size`: lado en px.
/// - `filled`: `true` usa el corazón relleno.
/// - `colors`: paleta (no tiñe el icono; el header es claro fijo).
///
/// # Retorno
/// Widget del icono.
pub fn heart<'a>(size: f32, filled: bool, colors: BauplyPalette) -> Element<'a, Message> {
    // Sobre el cover el header usa círculo claro; el icono va en texto oscuro fijo.
    let on_header = Color::from_rgb(18.0 / 255.0, 18.0 / 255.0, 18.0 / 255.0);
    let _ = colors;
    if filled {
        icon(
            include_bytes!("../../assets/icons/heart-filled.svg"),
            size,
            on_header,
        )
    } else {
        icon(include_bytes!("../../assets/icons/heart.svg"), size, on_header)
    }
}

/// Icono de lista (volver a la biblioteca).
///
/// # Parámetros
/// - `size`: lado en px.
/// - `colors`: paleta; usa el color de texto.
///
/// # Retorno
/// Widget del icono.
pub fn list<'a>(size: f32, colors: BauplyPalette) -> Element<'a, Message> {
    icon(
        include_bytes!("../../assets/icons/list.svg"),
        size,
        colors.text,
    )
}

/// Flecha atrás del header del player (sobre círculo blanco).
///
/// # Parámetros
/// - `size`: lado en px.
///
/// # Retorno
/// Widget del icono en texto oscuro fijo.
pub fn back_on_header<'a>(size: f32) -> Element<'a, Message> {
    icon(
        include_bytes!("../../assets/icons/back.svg"),
        size,
        Color::from_rgb(18.0 / 255.0, 18.0 / 255.0, 18.0 / 255.0),
    )
}

/// Menú de opciones (tres puntos verticales).
///
/// # Parámetros
/// - `size`: lado en px.
/// - `color`: tinte del SVG.
///
/// # Retorno
/// Widget del icono.
pub fn more<'a>(size: f32, color: Color) -> Element<'a, Message> {
    icon(include_bytes!("../../assets/icons/more.svg"), size, color)
}

/// Icono de carpeta.
///
/// # Parámetros
/// - `size`: lado en px.
/// - `colors`: paleta; usa el color de texto.
///
/// # Retorno
/// Widget del icono.
pub fn folder<'a>(size: f32, colors: BauplyPalette) -> Element<'a, Message> {
    icon(
        include_bytes!("../../assets/icons/folder.svg"),
        size,
        colors.text,
    )
}

/// Icono de configuración.
///
/// # Parámetros
/// - `size`: lado en px.
/// - `colors`: paleta; usa el color de texto.
///
/// # Retorno
/// Widget del icono.
pub fn settings<'a>(size: f32, colors: BauplyPalette) -> Element<'a, Message> {
    icon(
        include_bytes!("../../assets/icons/settings.svg"),
        size,
        colors.text,
    )
}
