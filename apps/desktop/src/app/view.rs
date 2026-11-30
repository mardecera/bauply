use crate::audio::waveform::{self, BAR_COUNT};
use crate::library::{self, Track};
use crate::settings::ThemeMode;
use iced::gradient;
use iced::mouse;
use iced::widget::canvas::{self, Canvas, Frame, Geometry, Path};
use iced::widget::{
    button, column, container, image, lazy, mouse_area, responsive, row, scrollable, slider, space,
    stack, text, text_input, Column,
};
use iced::widget::text::Wrapping;
use iced::{
    Alignment, Background, Border, Center, Color, ContentFit, Degrees, Element, Fill, Length,
    Padding, Point, Size, Top,
};
use std::sync::Arc;

use super::icons;
use super::state::{current_track, display_artist, Screen, State};
use super::theme::{
    colors, editor_input_style, ghost_circle_style, ghost_pill_style, header_circle_style,
    play_circle_style, row_button_style, sheet_action_style, theme_chip_style, volume_slider_style,
    BauplyPalette,
};
use super::Message;

/// Breakpoint de cover: ≤ narrow (full-bleed + fade); > wide (cuadrado redondeado).
const COVER_BREAKPOINT: f32 = 500.0;
/// Radio del cover en layout wide.
const COVER_RADIUS: f32 = 20.0;
/// Margen del cover cuadrado respecto al área disponible.
const COVER_PAD: f32 = 24.0;
/// Altura del canvas del waveform.
const WAVE_HEIGHT: f32 = 44.0;
/// Ancho máximo del waveform.
const WAVE_MAX_WIDTH: f32 = 360.0;
/// Espacio horizontal entre barras (más gap → barras más delgadas).
const WAVE_GAP: f32 = 5.5;

/// Árbol de widgets: vista lista o vista player.
///
/// # Parámetros
/// - `state`: estado de la sesión.
///
/// # Retorno
/// Elemento raíz de la UI.
pub fn view(state: &State) -> Element<'_, Message> {
    let palette = colors(state.theme);
    let body = match state.screen {
        Screen::Library => library_view(state, palette),
        Screen::Player => player_view(state, palette),
        Screen::Editor => editor_view(state, palette),
        Screen::Settings => settings_view(state, palette),
    };

    let page = container(body)
        .width(Fill)
        .height(Fill)
        .style(move |_| container::Style {
            background: Some(palette.bg.into()),
            ..Default::default()
        });

    if let Some(index) = state.track_menu {
        stack![page, track_menu_sheet(state, index, palette)]
            .width(Fill)
            .height(Fill)
            .into()
    } else {
        page.into()
    }
}

/// Vista de biblioteca: lista y agregar carpeta.
fn library_view(state: &State, palette: BauplyPalette) -> Element<'_, Message> {
    let header = row![
        column![
            text("Bauply").size(22).color(palette.text),
            text(folder_summary(state)).size(13).color(palette.muted),
        ]
        .spacing(2)
        .width(Fill),
        button(icons::settings(20.0, palette))
            .padding(10)
            .style(move |_, status| ghost_circle_style(status, palette))
            .on_press(Message::ShowSettings),
        button(icons::folder(20.0, palette))
            .padding(10)
            .style(move |_, status| ghost_circle_style(status, palette))
            .on_press(Message::OpenFolder),
        button(icons::list(20.0, palette))
            .padding(10)
            .style(move |_, status| ghost_circle_style(status, palette))
            .on_press_maybe(state.current.map(|_| Message::ShowPlayer)),
    ]
    .spacing(8)
    .align_y(Center);

    let list_body = if state.loading {
        centered_message("Leyendo carpeta…", palette)
    } else if state.tracks.is_empty() {
        let message = if state.folder.is_some() {
            "Esta carpeta no tiene pistas compatibles."
        } else {
            "Abre una carpeta para agregar canciones."
        };
        centered_message(message, palette)
    } else {
        let tracks = Arc::clone(&state.tracks);
        let current = state.current;
        let theme = state.theme;
        scrollable(lazy(
            (state.library_generation, current, theme),
            move |_| track_column(&tracks, current, colors(theme)),
        ))
        .id(iced::widget::Id::new("biblioteca"))
        // Scrollbar embebido: reserva espacio a la derecha para el botón de opciones.
        .direction(scrollable::Direction::Vertical(
            scrollable::Scrollbar::new().width(10).spacing(6),
        ))
        .width(Fill)
        .height(Fill)
        .into()
    };

    let list = container(list_body)
        .padding(10)
        .width(Fill)
        .height(Fill)
        .style(move |_| container::Style {
            background: Some(palette.surface.into()),
            border: Border::default().rounded(22).color(palette.line).width(1.0),
            ..Default::default()
        });

    let mut page = Column::new()
        .spacing(16)
        .padding([22, 20])
        .width(Fill)
        .height(Fill)
        .push(header)
        .push(list);

    page = page.push(
        row![
            button(text("Abrir carpeta").size(14))
                .padding([8, 16])
                .on_press(Message::OpenFolder)
                .style(move |_, status| ghost_pill_style(status, palette)),
            space().width(Fill),
            text(format!("{}%", (state.volume * 100.0).round() as u8))
                .size(13)
                .color(palette.muted),
        ]
        .align_y(Center),
    );
    page = page.push(
        slider(0.0..=1.0, state.volume, Message::VolumeChanged)
            .step(0.01_f32)
            .height(18)
            .style(volume_slider_style(palette))
            .on_release(Message::VolumeReleased),
    );
    if !state.status.is_empty() {
        page = page.push(text(state.status.clone()).size(12).color(palette.danger));
    }

    page.into()
}

/// Vista del reproductor: cover responsive + controles debajo.
fn player_view(state: &State, palette: BauplyPalette) -> Element<'_, Message> {
    let position = library::format_clock(state.position);
    let duration = if state.duration.is_zero() {
        "—:—".to_string()
    } else {
        library::format_clock(state.duration)
    };
    let times = row![
        text(position).size(16).color(palette.text),
        text("  |  ").size(16).color(palette.muted),
        text(duration).size(16).color(palette.muted),
    ]
    .align_y(Center);

    let (title, artist) = match current_track(state) {
        Some(track) => (
            track.title.to_uppercase(),
            display_artist(&track.artist).to_string(),
        ),
        None => (
            "NADA EN REPRODUCCIÓN".to_string(),
            "Elige una pista en la lista".to_string(),
        ),
    };

    let cover_block = responsive(move |size| cover_section(state, size, palette))
        .width(Fill)
        .height(Length::FillPortion(1));

    let controls = column![
        times,
        waveform_progress(state, palette),
        column![
            text(title)
                .size(22)
                .color(palette.text)
                .width(Fill)
                .align_x(Center),
            text(artist)
                .size(14)
                .color(palette.muted)
                .width(Fill)
                .align_x(Center),
        ]
        .spacing(6)
        .width(Fill)
        .align_x(Center),
        transport_row(state, palette),
    ]
    .spacing(14)
    .padding(Padding {
        top: 10.0,
        right: 16.0,
        bottom: 18.0,
        left: 16.0,
    })
    .align_x(Center)
    .width(Fill)
    .height(Length::FillPortion(1));

    column![cover_block, controls]
        .width(Fill)
        .height(Fill)
        .into()
}

/// Cover + header según el ancho de layout disponible (`responsive`).
fn cover_section(state: &State, size: Size, palette: BauplyPalette) -> Element<'_, Message> {
    let favorite = current_track(state)
        .map(|track| state.favorites.contains(&track.path))
        .unwrap_or(false);

    let header = container(
        row![
            button(icons::back_on_header(20.0))
                .padding(10)
                .style(move |_, status| header_circle_style(status, palette))
                .on_press(Message::ShowLibrary),
            space().width(Fill),
            button(icons::heart(20.0, favorite, palette))
                .padding(10)
                .style(move |_, status| header_circle_style(status, palette))
                .on_press_maybe(state.current.map(|_| Message::ToggleFavorite)),
        ]
        .align_y(Center)
        .width(Fill),
    )
    .width(Fill)
    .padding(Padding {
        top: 16.0,
        right: 16.0,
        bottom: 0.0,
        left: 16.0,
    })
    .align_y(Top);

    if size.width <= COVER_BREAKPOINT {
        stack![
            cover_art_bleed(state, palette),
            cover_fade_overlay(palette),
            header
        ]
        .width(Fill)
        .height(Fill)
        .into()
    } else {
        let side = (size.width - COVER_PAD * 2.0)
            .min(size.height - COVER_PAD * 2.0)
            .max(64.0);
        let framed = container(cover_art_square(state, side, palette))
            .width(Fill)
            .height(Fill)
            .center_x(Fill)
            .center_y(Fill);
        stack![framed, header].width(Fill).height(Fill).into()
    }
}

/// Portada full-bleed (layout narrow); placeholder «B» si no hay arte.
fn cover_art_bleed(state: &State, palette: BauplyPalette) -> Element<'_, Message> {
    match state.cover_handle.clone() {
        Some(handle) => image(handle)
            .width(Fill)
            .height(Fill)
            .content_fit(ContentFit::Cover)
            .into(),
        None => container(text("B").size(72.0).color(palette.muted))
            .width(Fill)
            .height(Fill)
            .align_x(Center)
            .align_y(Center)
            .style(move |_| container::Style {
                background: Some(palette.surface.into()),
                ..Default::default()
            })
            .into(),
    }
}

/// Portada cuadrada centrada con bordes redondeados (layout wide).
fn cover_art_square(state: &State, side: f32, palette: BauplyPalette) -> Element<'_, Message> {
    match state.cover_handle.clone() {
        Some(handle) => image(handle)
            .width(side)
            .height(side)
            .content_fit(ContentFit::Cover)
            .border_radius(COVER_RADIUS)
            .into(),
        None => container(text("B").size(72.0).color(palette.muted))
            .width(side)
            .height(side)
            .align_x(Center)
            .align_y(Center)
            .style(move |_| container::Style {
                background: Some(palette.surface.into()),
                border: Border::default().rounded(COVER_RADIUS),
                ..Default::default()
            })
            .into(),
    }
}

/// Degradado suave en la mitad inferior del cover hacia el fondo de la app.
fn cover_fade_overlay<'a>(palette: BauplyPalette) -> Element<'a, Message> {
    let transparent = Color {
        a: 0.0,
        ..palette.bg
    };
    let mid = Color {
        a: 0.55,
        ..palette.bg
    };
    container(space())
        .width(Fill)
        .height(Fill)
        .style(move |_| container::Style {
            background: Some(Background::Gradient(
                gradient::Linear::new(Degrees(180.0))
                    .add_stop(0.0, transparent)
                    .add_stop(0.42, transparent)
                    .add_stop(0.72, mid)
                    .add_stop(1.0, palette.bg)
                    .into(),
            )),
            ..Default::default()
        })
        .into()
}

/// Waveform horizontal de progreso con seek por clic.
fn waveform_progress(state: &State, palette: BauplyPalette) -> Element<'_, Message> {
    let progress = if state.duration.is_zero() {
        0.0
    } else {
        (state.position.as_secs_f32() / state.duration.as_secs_f32()).clamp(0.0, 1.0)
    };
    let interactive = !state.duration.is_zero() && state.engine.is_some();
    let bars = state.waveform_bars.clone();

    container(
        Canvas::new(ProgressWaveform {
            progress,
            interactive,
            bars,
            accent: palette.accent,
            wave_track: palette.wave_track,
        })
        .width(Fill)
        .height(WAVE_HEIGHT),
    )
    .width(Fill)
    .max_width(WAVE_MAX_WIDTH)
    .center_x(Fill)
    .into()
}

/// Vista de configuración: tema claro/oscuro.
fn settings_view(state: &State, palette: BauplyPalette) -> Element<'_, Message> {
    let header = row![
        button(icons::list(20.0, palette))
            .padding(10)
            .style(move |_, status| ghost_circle_style(status, palette))
            .on_press(Message::ShowLibrary),
        column![
            text("Configuración").size(22).color(palette.text),
            text("Apariencia y preferencias").size(13).color(palette.muted),
        ]
        .spacing(2)
        .width(Fill),
    ]
    .spacing(10)
    .align_y(Center);

    let theme_row = row![
        button(text("Claro").size(14))
            .padding([8, 16])
            .style(move |_, status| {
                theme_chip_style(state.theme == ThemeMode::Light, status, palette)
            })
            .on_press(Message::SetTheme(ThemeMode::Light)),
        button(text("Oscuro").size(14))
            .padding([8, 16])
            .style(move |_, status| {
                theme_chip_style(state.theme == ThemeMode::Dark, status, palette)
            })
            .on_press(Message::SetTheme(ThemeMode::Dark)),
    ]
    .spacing(8)
    .align_y(Center);

    let body = container(
        column![
            text("Tema").size(13).color(palette.muted),
            theme_row,
        ]
        .spacing(10)
        .width(Fill),
    )
    .padding(16)
    .width(Fill)
    .style(move |_| container::Style {
        background: Some(palette.surface.into()),
        border: Border::default().rounded(22).color(palette.line).width(1.0),
        ..Default::default()
    });

    column![header, body]
        .spacing(16)
        .padding([22, 20])
        .width(Fill)
        .height(Fill)
        .into()
}

/// Vista del editor de metadatos: título, artista y portada.
fn editor_view(state: &State, palette: BauplyPalette) -> Element<'_, Message> {
    let Some(editor) = state.editor.as_ref() else {
        return centered_message("No hay pista en edición.", palette);
    };

    let header = row![
        button(icons::list(20.0, palette))
            .padding(10)
            .style(move |_, status| ghost_circle_style(status, palette))
            .on_press(Message::EditorCancel),
        column![
            text("Editor").size(22).color(palette.text),
            text("Metadatos de la canción").size(13).color(palette.muted),
        ]
        .spacing(2)
        .width(Fill),
    ]
    .spacing(10)
    .align_y(Center);

    // Preview 1:1 (cuadrado fijo), centrado en el formulario.
    const EDITOR_COVER: f32 = 180.0;
    let cover_inner = match editor.cover_handle.clone() {
        Some(handle) => container(
            image(handle)
                .width(EDITOR_COVER)
                .height(EDITOR_COVER)
                .content_fit(ContentFit::Cover),
        )
        .width(EDITOR_COVER)
        .height(EDITOR_COVER)
        .style(move |_| container::Style {
            background: Some(palette.surface.into()),
            border: Border::default().rounded(16).color(palette.line).width(1.0),
            ..Default::default()
        }),
        None => container(text("B").size(48.0).color(palette.muted))
            .width(EDITOR_COVER)
            .height(EDITOR_COVER)
            .align_x(Center)
            .align_y(Center)
            .style(move |_| container::Style {
                background: Some(palette.surface.into()),
                border: Border::default().rounded(16).color(palette.line).width(1.0),
                ..Default::default()
            }),
    };
    let cover_preview = container(cover_inner)
        .width(Fill)
        .align_x(Center);

    let saving = editor.saving;
    let form = column![
        cover_preview,
        button(text("Cambiar portada").size(14))
            .padding([8, 16])
            .style(move |_, status| ghost_pill_style(status, palette))
            .on_press_maybe((!saving).then_some(Message::EditorPickCover)),
        field_label("Título", palette),
        text_input("Nombre de la canción", &editor.title)
            .padding(12)
            .size(14)
            .style(editor_input_style(palette))
            .on_input(Message::EditorTitleChanged),
        field_label("Artista", palette),
        text_input("Nombre del artista", &editor.artist)
            .padding(12)
            .size(14)
            .style(editor_input_style(palette))
            .on_input(Message::EditorArtistChanged),
    ]
    .spacing(10)
    .width(Fill);

    let actions = row![
        button(text("Cancelar").size(14))
            .padding([8, 16])
            .style(move |_, status| ghost_pill_style(status, palette))
            .on_press_maybe((!saving).then_some(Message::EditorCancel)),
        space().width(Fill),
        button(text(if saving { "Guardando…" } else { "Guardar" }).size(14))
            .padding([8, 16])
            .style(move |_, status| ghost_pill_style(status, palette))
            .on_press_maybe((!saving).then_some(Message::EditorSave)),
    ]
    .align_y(Center);

    let mut page = Column::new()
        .spacing(16)
        .padding([22, 20])
        .width(Fill)
        .height(Fill)
        .push(header)
        .push(scrollable(form).width(Fill).height(Fill))
        .push(actions);

    if !editor.error.is_empty() {
        page = page.push(text(editor.error.clone()).size(12).color(palette.danger));
    }

    page.into()
}

/// Etiqueta de campo del editor.
fn field_label(label: &'static str, palette: BauplyPalette) -> Element<'static, Message> {
    text(label).size(12).color(palette.muted).into()
}

/// Controles de transporte con SVG.
fn transport_row(state: &State, palette: BauplyPalette) -> Element<'_, Message> {
    let can = !state.tracks.is_empty() && state.engine.is_some() && !state.loading;
    let play_icon = if state.playing {
        icons::pause(22.0, palette.play_fg)
    } else {
        icons::play(22.0, palette.play_fg)
    };

    row![
        button(icons::repeat(20.0, state.repeat, palette))
            .padding(12)
            .style(move |_, status| ghost_circle_style(status, palette))
            .on_press(Message::ToggleRepeat),
        button(icons::prev(20.0, palette.text))
            .padding(12)
            .style(move |_, status| ghost_circle_style(status, palette))
            .on_press_maybe(can.then_some(Message::Previous)),
        button(play_icon)
            .padding(18)
            .style(move |_, status| play_circle_style(status, palette))
            .on_press_maybe(can.then_some(Message::TogglePlay)),
        button(icons::next(20.0, palette.text))
            .padding(12)
            .style(move |_, status| ghost_circle_style(status, palette))
            .on_press_maybe(can.then_some(Message::Next)),
        button(icons::shuffle(20.0, state.shuffle, palette))
            .padding(12)
            .style(move |_, status| ghost_circle_style(status, palette))
            .on_press(Message::ToggleShuffle),
    ]
    .spacing(12)
    .align_y(Center)
    .into()
}

/// Columna de filas clicables para cada pista.
fn track_column(
    tracks: &Arc<Vec<Track>>,
    current: Option<usize>,
    palette: BauplyPalette,
) -> Column<'static, Message> {
    let mut list = Column::new().spacing(2).width(Fill);
    for (index, track) in tracks.iter().enumerate() {
        list = list.push(track_row(
            index,
            track,
            current == Some(index),
            palette,
        ));
    }
    list
}

/// Ancho del botón de opciones (icono 16 + padding 6×2).
const OPTIONS_SLOT: f32 = 28.0;

/// Fila de biblioteca; al pulsar emite [`Message::PlayTrack`].
/// A la derecha: menú de opciones (tres puntos).
fn track_row(
    index: usize,
    track: &Track,
    selected: bool,
    palette: BauplyPalette,
) -> Element<'static, Message> {
    let title_color = if selected { palette.accent } else { palette.text };
    let subtitle = format!(
        "{} | {}",
        display_artist(&track.artist),
        library::format_track_length(track.duration)
    );
    let title = track.title.clone();
    let content = row![
        text(format!("{}", index + 1))
            .size(12)
            .width(28)
            .color(palette.muted),
        column![
            track_title_line(title, title_color),
            text(subtitle).size(11).color(palette.muted),
        ]
        .spacing(2)
        .width(Fill),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    row![
        button(content)
            .width(Fill)
            .padding([8, 8])
            .on_press(Message::PlayTrack(index))
            .style(move |_theme, status| row_button_style(selected, status, palette)),
        button(icons::more(16.0, palette.muted))
            .padding(6)
            .width(OPTIONS_SLOT)
            .style(move |_, status| ghost_circle_style(status, palette))
            .on_press(Message::OpenTrackMenu(index)),
    ]
    .spacing(4)
    .align_y(Alignment::Center)
    .into()
}

/// Título de pista en una sola línea; si no cabe, añade «…».
fn track_title_line(title: String, color: Color) -> Element<'static, Message> {
    responsive(move |size| {
        let shown = ellipsize_to_width(&title, size.width, 14.0);
        text(shown)
            .size(14)
            .color(color)
            .wrapping(Wrapping::None)
            .width(Fill)
            .into()
    })
    .width(Fill)
    .height(18)
    .into()
}

/// Acorta `text` para que quepa en `max_width` (aprox. por tamaño de fuente) y añade «…».
fn ellipsize_to_width(text: &str, max_width: f32, font_size: f32) -> String {
    if max_width <= 0.0 || text.is_empty() {
        return String::new();
    }
    // Ancho medio de glifo UI ≈ 0.55×tamaño; deja margen para «…».
    let avg = (font_size * 0.55).max(1.0);
    let max_chars = ((max_width / avg).floor() as usize).max(1);
    let count = text.chars().count();
    if count <= max_chars {
        return text.to_string();
    }
    let take = max_chars.saturating_sub(1).max(1);
    let truncated: String = text.chars().take(take).collect();
    format!("{truncated}…")
}

/// Sheet inferior con acciones de la pista; el scrim bloquea la UI debajo y cierra al pulsar.
fn track_menu_sheet(state: &State, index: usize, palette: BauplyPalette) -> Element<'_, Message> {
    let title = state
        .tracks
        .get(index)
        .map(|track| track.title.clone())
        .unwrap_or_else(|| "Canción".to_string());

    let edit_row = button(
        text("Editar")
            .size(15)
            .color(palette.text)
            .width(Fill),
    )
    .padding([14, 12])
    .width(Fill)
    .style(move |_, status| sheet_action_style(status, palette))
    .on_press(Message::EditTrack(index));

    let sheet = container(
        column![
            text(title).size(16).color(palette.text).width(Fill),
            edit_row,
        ]
        .spacing(8)
        .width(Fill),
    )
    .padding(Padding {
        top: 18.0,
        right: 16.0,
        bottom: 20.0,
        left: 16.0,
    })
    .width(Fill)
    .style(move |_| container::Style {
        background: Some(palette.surface.into()),
        border: Border {
            radius: iced::border::Radius {
                top_left: 20.0,
                top_right: 20.0,
                bottom_right: 0.0,
                bottom_left: 0.0,
            },
            width: 1.0,
            color: palette.line,
        },
        ..Default::default()
    });

    // Absorbe clics/hover sobre el panel para que no filtren a la lista ni cierren el menú.
    let sheet = mouse_area(sheet)
        .interaction(mouse::Interaction::Idle)
        .on_press(Message::OpenTrackMenu(index));

    // `interaction` hace que el Stack «levite» el cursor y la lista debajo no reciba hover/clic.
    let scrim = mouse_area(
        container(space())
            .width(Fill)
            .height(Fill)
            .style(|_| container::Style {
                background: Some(Color::from_rgba(0.0, 0.0, 0.0, 0.45).into()),
                ..Default::default()
            }),
    )
    .interaction(mouse::Interaction::Idle)
    .on_press(Message::CloseTrackMenu);

    stack![
        scrim,
        column![space().height(Fill), sheet]
            .width(Fill)
            .height(Fill),
    ]
    .width(Fill)
    .height(Fill)
    .into()
}

fn centered_message(message: &'static str, palette: BauplyPalette) -> Element<'static, Message> {
    container(text(message).size(14).color(palette.muted))
        .width(Fill)
        .height(Fill)
        .align_x(Center)
        .align_y(Center)
        .into()
}

/// Texto bajo el título: ruta de carpeta, conteo de pistas y estado de carga.
fn folder_summary(state: &State) -> String {
    let Some(folder) = state.folder.as_ref() else {
        return "Ninguna carpeta abierta".to_string();
    };
    if state.loading {
        return format!("{} · leyendo…", folder.display());
    }
    let count = state.tracks.len();
    let noun = if count == 1 { "pista" } else { "pistas" };
    if state.truncated {
        format!("{} · {count} {noun} (límite)", folder.display())
    } else {
        format!("{} · {count} {noun}", folder.display())
    }
}

/// Waveform de progreso: barras verticales tipo píldora.
#[derive(Debug, Clone)]
struct ProgressWaveform {
    progress: f32,
    interactive: bool,
    /// Barras reales; `None` → placeholder suave mientras se analiza.
    bars: Option<Arc<[f32]>>,
    accent: Color,
    wave_track: Color,
}

impl ProgressWaveform {
    /// Convierte la posición X del cursor en fracción [0, 1].
    fn fraction_at(bounds: iced::Rectangle, cursor: Point) -> f32 {
        if bounds.width <= 0.0 {
            return 0.0;
        }
        (cursor.x / bounds.width).clamp(0.0, 1.0)
    }

    /// Amplitud de la barra `index` (datos reales o placeholder).
    fn bar_amplitude(&self, index: usize) -> f32 {
        if let Some(bars) = self.bars.as_ref() {
            if let Some(value) = bars.get(index) {
                return value.clamp(0.0, 1.0);
            }
        }
        waveform::placeholder_amplitude(index, BAR_COUNT)
    }
}

impl canvas::Program<Message> for ProgressWaveform {
    type State = ();

    fn update(
        &self,
        _state: &mut Self::State,
        event: &canvas::Event,
        bounds: iced::Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        if !self.interactive {
            return None;
        }
        let canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event else {
            return None;
        };
        let position = cursor.position_in(bounds)?;
        let fraction = Self::fraction_at(bounds, position);
        Some(canvas::Action::publish(Message::SeekFraction(fraction)).and_capture())
    }

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: iced::Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let progress = self.progress.clamp(0.0, 1.0);
        let n = BAR_COUNT;
        let gaps = WAVE_GAP * (n.saturating_sub(1) as f32);
        let bar_w = ((bounds.width - gaps) / n as f32).max(1.25);
        let max_h = bounds.height;

        for i in 0..n {
            let amp = self.bar_amplitude(i);
            let h = (max_h * amp).max(bar_w);
            let x = i as f32 * (bar_w + WAVE_GAP);
            let y = (max_h - h) * 0.5;
            let filled = (i as f32 + 0.5) / n as f32 <= progress;
            let color = if filled { self.accent } else { self.wave_track };
            let pill = Path::rounded_rectangle(
                Point::new(x, y),
                Size::new(bar_w, h),
                (bar_w * 0.5).into(),
            );
            frame.fill(&pill, color);
        }

        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        _state: &Self::State,
        bounds: iced::Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if self.interactive && cursor.is_over(bounds) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }
}
