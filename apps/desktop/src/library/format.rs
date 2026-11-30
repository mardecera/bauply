use std::time::Duration;

/// Formatea una duración como reloj (`m:ss` o `h:mm:ss` si hay horas).
///
/// # Parámetros
/// - `duration`: tiempo a mostrar.
///
/// # Retorno
/// Cadena en formato de reloj.
pub fn format_clock(duration: Duration) -> String {
    let total = duration.as_secs();
    let hours = total / 3600;
    let minutes = (total % 3600) / 60;
    let seconds = total % 60;
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// Longitud de pista para la UI: `—` si es cero; si no, como [`format_clock`].
///
/// # Parámetros
/// - `duration`: duración de la pista.
///
/// # Retorno
/// Reloj formateado, o `—` si la duración es cero.
pub fn format_track_length(duration: Duration) -> String {
    if duration.is_zero() {
        "—".to_string()
    } else {
        format_clock(duration)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_formats_minutes_and_hours() {
        assert_eq!(format_clock(Duration::from_secs(125)), "2:05");
        assert_eq!(format_clock(Duration::from_secs(3661)), "1:01:01");
        assert_eq!(format_track_length(Duration::ZERO), "—");
    }
}
