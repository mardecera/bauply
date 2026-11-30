use crate::settings::ThemeMode;
use iced::widget::{button, slider, text_input};
use iced::{Border, Color, Theme};

/// Paleta Bauply para el modo dado.
///
/// # Parámetros
/// - `mode`: claro u oscuro.
///
/// # Retorno
/// Paleta de colores de ese modo.
pub fn colors(mode: ThemeMode) -> BauplyPalette {
    match mode {
        ThemeMode::Light => BauplyPalette::light(),
        ThemeMode::Dark => BauplyPalette::dark(),
    }
}

/// Colores de la UI Bauply para un modo concreto.
#[derive(Debug, Clone, Copy)]
pub struct BauplyPalette {
    pub bg: Color,
    pub surface: Color,
    pub surface_2: Color,
    pub text: Color,
    pub muted: Color,
    pub accent: Color,
    pub line: Color,
    pub danger: Color,
    pub wave_track: Color,
    pub play_bg: Color,
    pub play_fg: Color,
    /// Fondo de fila seleccionada.
    pub row_selected: Color,
    /// Fondo de fila seleccionada al hover.
    pub row_selected_hover: Color,
    /// Borde hover de inputs.
    pub input_hover: Color,
    /// Relleno del slider de volumen (estado activo).
    pub slider_fill: Color,
    /// Hover del botón play circular.
    pub play_hover: Color,
    /// Hover del círculo del header (sobre cover).
    pub header_hover: Color,
}

impl BauplyPalette {
    /// Paleta clara del mockup original.
    ///
    /// # Retorno
    /// Colores del tema claro.
    pub fn light() -> Self {
        Self {
            bg: Color::from_rgb(229.0 / 255.0, 228.0 / 255.0, 226.0 / 255.0),
            surface: Color::from_rgb(245.0 / 255.0, 244.0 / 255.0, 242.0 / 255.0),
            surface_2: Color::from_rgb(255.0 / 255.0, 255.0 / 255.0, 255.0 / 255.0),
            text: Color::from_rgb(18.0 / 255.0, 18.0 / 255.0, 18.0 / 255.0),
            muted: Color::from_rgb(120.0 / 255.0, 120.0 / 255.0, 120.0 / 255.0),
            accent: Color::from_rgb(232.0 / 255.0, 167.0 / 255.0, 93.0 / 255.0),
            line: Color::from_rgb(210.0 / 255.0, 208.0 / 255.0, 204.0 / 255.0),
            danger: Color::from_rgb(190.0 / 255.0, 60.0 / 255.0, 55.0 / 255.0),
            wave_track: Color::from_rgb(186.0 / 255.0, 184.0 / 255.0, 180.0 / 255.0),
            play_bg: Color::from_rgb(18.0 / 255.0, 18.0 / 255.0, 18.0 / 255.0),
            play_fg: Color::from_rgb(255.0 / 255.0, 255.0 / 255.0, 255.0 / 255.0),
            row_selected: Color::from_rgb(0.95, 0.90, 0.82),
            row_selected_hover: Color::from_rgb(0.92, 0.86, 0.76),
            input_hover: Color::from_rgb(0.70, 0.68, 0.64),
            slider_fill: Color::from_rgb(0.28, 0.28, 0.28),
            play_hover: Color::from_rgb(0.22, 0.22, 0.22),
            header_hover: Color::from_rgb(0.92, 0.92, 0.92),
        }
    }

    /// Paleta oscura coherente con el ámbar Bauply.
    ///
    /// # Retorno
    /// Colores del tema oscuro.
    pub fn dark() -> Self {
        Self {
            bg: Color::from_rgb(22.0 / 255.0, 21.0 / 255.0, 20.0 / 255.0),
            surface: Color::from_rgb(36.0 / 255.0, 34.0 / 255.0, 32.0 / 255.0),
            surface_2: Color::from_rgb(48.0 / 255.0, 45.0 / 255.0, 42.0 / 255.0),
            text: Color::from_rgb(242.0 / 255.0, 240.0 / 255.0, 236.0 / 255.0),
            muted: Color::from_rgb(154.0 / 255.0, 150.0 / 255.0, 144.0 / 255.0),
            accent: Color::from_rgb(232.0 / 255.0, 167.0 / 255.0, 93.0 / 255.0),
            line: Color::from_rgb(58.0 / 255.0, 55.0 / 255.0, 52.0 / 255.0),
            danger: Color::from_rgb(220.0 / 255.0, 96.0 / 255.0, 88.0 / 255.0),
            wave_track: Color::from_rgb(88.0 / 255.0, 84.0 / 255.0, 78.0 / 255.0),
            // En oscuro el play es claro para contraste sobre el fondo.
            play_bg: Color::from_rgb(242.0 / 255.0, 240.0 / 255.0, 236.0 / 255.0),
            play_fg: Color::from_rgb(18.0 / 255.0, 18.0 / 255.0, 18.0 / 255.0),
            row_selected: Color::from_rgb(58.0 / 255.0, 46.0 / 255.0, 32.0 / 255.0),
            row_selected_hover: Color::from_rgb(72.0 / 255.0, 56.0 / 255.0, 38.0 / 255.0),
            input_hover: Color::from_rgb(0.45, 0.43, 0.40),
            slider_fill: Color::from_rgb(0.78, 0.76, 0.72),
            play_hover: Color::from_rgb(0.88, 0.86, 0.82),
            header_hover: Color::from_rgb(0.88, 0.88, 0.88),
        }
    }
}

/// Tema iced a partir del modo en estado.
///
/// # Parámetros
/// - `state`: estado de la sesión (lee `theme`).
///
/// # Retorno
/// Tema con la paleta clara u oscura Bauply.
pub fn theme(state: &super::state::State) -> Theme {
    let palette = colors(state.theme);
    let name = match state.theme {
        ThemeMode::Light => "Bauply",
        ThemeMode::Dark => "Bauply Dark",
    };
    Theme::custom(
        name,
        iced::theme::Palette {
            background: palette.bg,
            text: palette.text,
            primary: palette.accent,
            success: Color::from_rgb(0.42, 0.70, 0.52),
            warning: palette.accent,
            danger: palette.danger,
        },
    )
}

/// Estilo de fondo y texto de la ventana a partir del tema.
///
/// # Parámetros
/// - `_state`: estado de la sesión (no usado).
/// - `theme`: tema activo.
///
/// # Retorno
/// Estilo de ventana (fondo y texto).
pub fn app_style(_state: &super::state::State, theme: &Theme) -> iced::theme::Style {
    let palette = theme.palette();
    iced::theme::Style {
        background_color: palette.background,
        text_color: palette.text,
    }
}

/// Estilo de botón de fila de la biblioteca según selección y hover.
///
/// # Parámetros
/// - `selected`: `true` si la fila es la pista actual.
/// - `status`: estado de interacción del botón.
/// - `colors`: paleta activa.
///
/// # Retorno
/// Estilo iced del botón de fila.
pub fn row_button_style(
    selected: bool,
    status: button::Status,
    colors: BauplyPalette,
) -> button::Style {
    let background = match (selected, status) {
        (true, button::Status::Hovered | button::Status::Pressed) => colors.row_selected_hover,
        (true, _) => colors.row_selected,
        (false, button::Status::Hovered | button::Status::Pressed) => colors.surface_2,
        _ => Color::TRANSPARENT,
    };
    button::Style {
        background: Some(background.into()),
        text_color: colors.text,
        border: Border::default().rounded(12),
        ..button::Style::default()
    }
}

/// Botón circular de control (prev/next/etc.).
///
/// # Parámetros
/// - `status`: estado de interacción del botón.
/// - `colors`: paleta activa.
///
/// # Retorno
/// Estilo circular con borde de la paleta.
pub fn ghost_circle_style(status: button::Status, colors: BauplyPalette) -> button::Style {
    let background = match status {
        button::Status::Hovered | button::Status::Pressed => colors.surface_2,
        _ => Color::TRANSPARENT,
    };
    button::Style {
        background: Some(background.into()),
        text_color: colors.text,
        border: Border {
            radius: 999.0.into(),
            width: 1.0,
            color: colors.line,
        },
        ..button::Style::default()
    }
}

/// Botón circular sólido del header del player (contraste sobre cover).
///
/// # Parámetros
/// - `status`: estado de interacción del botón.
/// - `colors`: paleta activa (hover del header).
///
/// # Retorno
/// Estilo circular claro sobre la portada.
pub fn header_circle_style(status: button::Status, colors: BauplyPalette) -> button::Style {
    let background = match status {
        button::Status::Hovered | button::Status::Pressed => colors.header_hover,
        _ => Color::from_rgb(1.0, 1.0, 1.0),
    };
    button::Style {
        background: Some(background.into()),
        text_color: Color::from_rgb(18.0 / 255.0, 18.0 / 255.0, 18.0 / 255.0),
        border: Border {
            radius: 999.0.into(),
            width: 0.0,
            color: Color::TRANSPARENT,
        },
        ..button::Style::default()
    }
}

/// Botón play/pausa sólido del mockup.
///
/// # Parámetros
/// - `status`: estado de interacción del botón.
/// - `colors`: paleta activa.
///
/// # Retorno
/// Estilo circular del botón principal.
pub fn play_circle_style(status: button::Status, colors: BauplyPalette) -> button::Style {
    let background = match status {
        button::Status::Hovered | button::Status::Pressed => colors.play_hover,
        _ => colors.play_bg,
    };
    button::Style {
        background: Some(background.into()),
        text_color: colors.play_fg,
        border: Border {
            radius: 999.0.into(),
            width: 0.0,
            color: Color::TRANSPARENT,
        },
        ..button::Style::default()
    }
}

/// Botón píldora (p. ej. «Abrir carpeta»).
///
/// # Parámetros
/// - `status`: estado de interacción del botón.
/// - `colors`: paleta activa.
///
/// # Retorno
/// Estilo de píldora con borde.
pub fn ghost_pill_style(status: button::Status, colors: BauplyPalette) -> button::Style {
    let background = match status {
        button::Status::Hovered | button::Status::Pressed => colors.surface_2,
        _ => colors.surface,
    };
    button::Style {
        background: Some(background.into()),
        text_color: colors.text,
        border: Border {
            radius: 999.0.into(),
            width: 1.0,
            color: colors.line,
        },
        ..button::Style::default()
    }
}

/// Píldora del selector de tema: resalta la opción activa.
///
/// # Parámetros
/// - `active`: `true` si este chip es el tema actual.
/// - `status`: estado de interacción del botón.
/// - `colors`: paleta activa.
///
/// # Retorno
/// Estilo de la píldora de tema.
pub fn theme_chip_style(
    active: bool,
    status: button::Status,
    colors: BauplyPalette,
) -> button::Style {
    let background = if active {
        colors.accent
    } else {
        match status {
            button::Status::Hovered | button::Status::Pressed => colors.surface_2,
            _ => colors.surface,
        }
    };
    let text_color = if active {
        Color::from_rgb(18.0 / 255.0, 18.0 / 255.0, 18.0 / 255.0)
    } else {
        colors.text
    };
    button::Style {
        background: Some(background.into()),
        text_color,
        border: Border {
            radius: 999.0.into(),
            width: 1.0,
            color: if active { colors.accent } else { colors.line },
        },
        ..button::Style::default()
    }
}

/// Acción del sheet de opciones de pista (fila a ancho completo).
///
/// # Parámetros
/// - `status`: estado de interacción del botón.
/// - `colors`: paleta activa.
///
/// # Retorno
/// Estilo de fila del menú de pista.
pub fn sheet_action_style(status: button::Status, colors: BauplyPalette) -> button::Style {
    let background = match status {
        button::Status::Hovered | button::Status::Pressed => colors.surface_2,
        _ => Color::TRANSPARENT,
    };
    button::Style {
        background: Some(background.into()),
        text_color: colors.text,
        border: Border::default().rounded(12),
        ..button::Style::default()
    }
}

/// Campo de texto del editor de metadatos.
///
/// # Parámetros
/// - `colors`: paleta activa.
///
/// # Retorno
/// Cierre de estilo para `text_input` (foco, hover y valor).
pub fn editor_input_style(
    colors: BauplyPalette,
) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    move |_theme, status| {
        let border_color = match status {
            text_input::Status::Focused { .. } => colors.accent,
            text_input::Status::Hovered => colors.input_hover,
            text_input::Status::Active | text_input::Status::Disabled => colors.line,
        };
        text_input::Style {
            background: colors.surface_2.into(),
            border: Border {
                radius: 12.0.into(),
                width: 1.0,
                color: border_color,
            },
            icon: colors.muted,
            placeholder: colors.muted,
            value: colors.text,
            selection: Color::from_rgba(232.0 / 255.0, 167.0 / 255.0, 93.0 / 255.0, 0.35),
        }
    }
}

/// Slider de volumen según paleta activa.
///
/// # Parámetros
/// - `colors`: paleta activa.
///
/// # Retorno
/// Cierre de estilo del slider (riel y handle).
pub fn volume_slider_style(
    colors: BauplyPalette,
) -> impl Fn(&Theme, slider::Status) -> slider::Style {
    move |_theme, status| {
        let fill = match status {
            slider::Status::Active => colors.slider_fill,
            slider::Status::Hovered | slider::Status::Dragged => colors.text,
        };
        let handle_bg = match status {
            slider::Status::Hovered | slider::Status::Dragged => colors.surface_2,
            slider::Status::Active => colors.surface,
        };
        slider::Style {
            rail: slider::Rail {
                backgrounds: (fill.into(), colors.line.into()),
                width: 6.0,
                border: Border {
                    radius: 999.0.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
            },
            handle: slider::Handle {
                shape: slider::HandleShape::Circle { radius: 8.0 },
                background: handle_bg.into(),
                border_width: 1.0,
                border_color: colors.line,
            },
        }
    }
}
