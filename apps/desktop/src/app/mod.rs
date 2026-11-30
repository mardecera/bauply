//! Aplicación iced: arranque, mensajes y ciclo de actualización.

mod cover;
mod icons;
mod state;
mod theme;
mod view;

use crate::audio::AudioEngine;
use crate::library;
use crate::settings::{Settings, ThemeMode};
use iced::{keyboard, window, Size, Subscription, Task};
use std::sync::Arc;
use std::time::Duration;

use state::{
    current_track, display_artist, Loaded, MetadataSaveResult, Screen, State, WaveformLoaded,
};
use theme::{app_style, theme};
use view::view;

/// Ancho inicial (y mínimo razonable) de la ventana.
const WINDOW_WIDTH: f32 = 400.0;
/// Ancho mínimo al redimensionar.
const WINDOW_MIN_WIDTH: f32 = 320.0;
/// Altura mínima al redimensionar.
const WINDOW_MIN_HEIGHT: f32 = 640.0;

/// Lanza la ventana del reproductor.
///
/// # Retorno
/// `Ok(())` al cerrar la ventana.
///
/// # Errores
/// Error de iced si falla el arranque.
pub fn run() -> iced::Result {
    iced::application(boot, update, view)
        .title(window_title)
        .subscription(subscription)
        .theme(theme)
        .style(app_style)
        .window(window::Settings {
            // Ancho y altura libres (maximizar / redimensionar sin tope de ancho).
            size: Size::new(WINDOW_WIDTH, 820.0),
            min_size: Some(Size::new(WINDOW_MIN_WIDTH, WINDOW_MIN_HEIGHT)),
            position: window::Position::Centered,
            icon: window_icon(),
            ..Default::default()
        })
        .default_font(iced::Font::with_name("Segoe UI"))
        .run()
}

/// Icono de ventana incrustado desde `assets/bauply.png`.
///
/// # Retorno
/// Icono cargado, o `None` si los bytes no se pueden decodificar.
fn window_icon() -> Option<window::Icon> {
    window::icon::from_file_data(include_bytes!("../../assets/bauply.png"), None)
        .ok()
}

/// Eventos de UI, teclado y temporizador.
#[derive(Debug, Clone)]
enum Message {
    Tick,
    OpenFolder,
    FolderChosen(Option<std::path::PathBuf>),
    LibraryReady(Loaded),
    PlayTrack(usize),
    TogglePlay,
    Next,
    Previous,
    SeekFraction(f32),
    VolumeChanged(f32),
    VolumeReleased,
    ToggleRepeat,
    ToggleShuffle,
    ToggleFavorite,
    ShowLibrary,
    ShowPlayer,
    ShowSettings,
    EditTrack(usize),
    OpenTrackMenu(usize),
    CloseTrackMenu,
    EditorTitleChanged(String),
    EditorArtistChanged(String),
    EditorPickCover,
    EditorCoverChosen(Option<std::path::PathBuf>),
    EditorSave,
    MetadataSaved(MetadataSaveResult),
    EditorCancel,
    SetTheme(ThemeMode),
    Keyboard(keyboard::Event),
    WaveformLoaded(WaveformLoaded),
}

/// Estado inicial: carga ajustes, arranca el motor y reescanea la última carpeta si existe.
///
/// # Retorno
/// Par `(estado, tarea)` con el escaneo pendiente si hay carpeta guardada.
fn boot() -> (State, Task<Message>) {
    let settings = Settings::load();
    let volume = settings.volume;
    let theme = settings.theme;
    let (engine, audio_error) = match AudioEngine::start() {
        Ok(engine) => {
            engine.set_volume(volume);
            (Some(engine), None)
        }
        Err(err) => (None, Some(err)),
    };
    let folder = settings.last_folder.filter(|path| path.is_dir());
    let pending_last_track = settings
        .last_track
        .filter(|path| path.is_file());
    let mut state = State {
        engine,
        audio_error: audio_error.clone(),
        folder: folder.clone(),
        tracks: Arc::new(Vec::new()),
        library_generation: 0,
        current: None,
        playing: false,
        heard_audio: false,
        position: Duration::ZERO,
        duration: Duration::ZERO,
        volume,
        scrubbing: false,
        loading: folder.is_some(),
        truncated: false,
        status: audio_error.unwrap_or_default(),
        scan_id: 0,
        repeat: false,
        shuffle: false,
        favorites: std::collections::HashSet::new(),
        screen: Screen::Library,
        editor: None,
        cover_handle: None,
        cover_for: None,
        pending_last_track,
        waveform_bars: None,
        waveform_for: None,
        waveform_id: 0,
        waveform_memory: std::collections::HashMap::new(),
        theme,
        track_menu: None,
        replay_after_metadata: None,
    };
    let task = if let Some(path) = folder {
        state.scan_id = 1;
        state.status = "Leyendo la última carpeta…".to_string();
        scan_task(state.scan_id, path)
    } else {
        Task::none()
    };
    (state, task)
}

/// Aplica un [`Message`] al estado y opcionalmente encola una tarea.
///
/// # Parámetros
/// - `state`: estado mutable de la sesión.
/// - `message`: evento de UI, teclado o temporizador.
///
/// # Retorno
/// Tarea asíncrona a ejecutar, o [`Task::none`].
fn update(state: &mut State, message: Message) -> Task<Message> {
    match message {
        Message::Tick => state.on_tick(),
        Message::OpenFolder => {
            let start = state.folder.clone();
            Task::perform(async move { pick_folder(start) }, Message::FolderChosen)
        }
        Message::FolderChosen(Some(path)) => {
            state.folder = Some(path.clone());
            state.loading = true;
            state.tracks = Arc::new(Vec::new());
            state.current = None;
            state.playing = false;
            state.heard_audio = false;
            state.position = Duration::ZERO;
            state.duration = Duration::ZERO;
            state.truncated = false;
            state.library_generation = state.library_generation.wrapping_add(1);
            state.status = "Leyendo carpeta…".to_string();
            state.screen = Screen::Library;
            state.editor = None;
            state.track_menu = None;
            state.cover_handle = None;
            state.cover_for = None;
            state.waveform_bars = None;
            state.waveform_for = None;
            state.waveform_id = state.waveform_id.wrapping_add(1);
            state.waveform_memory.clear();
            state.pending_last_track = None;
            if let Some(engine) = state.engine.as_mut() {
                engine.stop(state.volume);
            }
            state.persist();
            state.scan_id = state.scan_id.wrapping_add(1);
            scan_task(state.scan_id, path)
        }
        Message::FolderChosen(None) => Task::none(),
        Message::LibraryReady(Loaded { id, scan }) => {
            if id != state.scan_id {
                return Task::none();
            }
            state.loading = false;
            state.truncated = scan.truncated;
            state.tracks = Arc::new(scan.tracks);
            state.editor = None;
            state.library_generation = state.library_generation.wrapping_add(1);
            state.status = if state.tracks.is_empty() {
                "No hay pistas mp3, flac, wav, ogg ni m4a en esa carpeta.".to_string()
            } else if state.truncated {
                format!("Se muestran las primeras {} pistas.", library::MAX_TRACKS)
            } else {
                String::new()
            };

            if let Some(last) = state.pending_last_track.take() {
                if let Some(index) = state.tracks.iter().position(|track| track.path == last) {
                    return state.select_index(index);
                }
                state.screen = Screen::Library;
            } else {
                state.screen = Screen::Library;
            }
            Task::none()
        }
        Message::PlayTrack(index) => state.play_index(index),
        Message::TogglePlay => state.toggle_play(),
        Message::Next => state.advance(1),
        Message::Previous => state.previous(),
        Message::SeekFraction(fraction) => {
            state.seek_fraction(fraction);
            Task::none()
        }
        Message::ToggleRepeat => {
            state.repeat = !state.repeat;
            Task::none()
        }
        Message::ToggleShuffle => {
            state.shuffle = !state.shuffle;
            Task::none()
        }
        Message::ToggleFavorite => {
            state.toggle_favorite_current();
            Task::none()
        }
        Message::ShowLibrary => {
            state.editor = None;
            state.track_menu = None;
            state.screen = Screen::Library;
            Task::none()
        }
        Message::ShowPlayer => {
            if state.current.is_some() {
                state.editor = None;
                state.track_menu = None;
                state.screen = Screen::Player;
            }
            Task::none()
        }
        Message::ShowSettings => {
            state.editor = None;
            state.track_menu = None;
            state.screen = Screen::Settings;
            Task::none()
        }
        Message::EditTrack(index) => {
            state.open_editor(index);
            Task::none()
        }
        Message::OpenTrackMenu(index) => {
            if index < state.tracks.len() {
                state.track_menu = Some(index);
            }
            Task::none()
        }
        Message::CloseTrackMenu => {
            state.track_menu = None;
            Task::none()
        }
        Message::EditorTitleChanged(value) => {
            if let Some(editor) = state.editor.as_mut() {
                editor.title = value;
            }
            Task::none()
        }
        Message::EditorArtistChanged(value) => {
            if let Some(editor) = state.editor.as_mut() {
                editor.artist = value;
            }
            Task::none()
        }
        Message::EditorPickCover => Task::perform(
            async { pick_cover_image() },
            Message::EditorCoverChosen,
        ),
        Message::EditorCoverChosen(Some(path)) => {
            state.apply_editor_cover_file(path);
            Task::none()
        }
        Message::EditorCoverChosen(None) => Task::none(),
        Message::EditorSave => state.save_editor(),
        Message::MetadataSaved(result) => state.apply_metadata_save(result),
        Message::EditorCancel => {
            state.cancel_editor();
            Task::none()
        }
        Message::VolumeChanged(volume) => {
            state.volume = if volume.is_finite() {
                volume.clamp(0.0, 1.0)
            } else {
                state.volume
            };
            if let Some(engine) = state.engine.as_ref() {
                engine.set_volume(state.volume);
            }
            Task::none()
        }
        Message::VolumeReleased => {
            state.persist();
            Task::none()
        }
        Message::SetTheme(mode) => {
            if state.theme != mode {
                state.theme = mode;
                state.persist();
            }
            Task::none()
        }
        Message::Keyboard(event) => state.on_key(event),
        Message::WaveformLoaded(loaded) => {
            state.apply_waveform(loaded);
            Task::none()
        }
    }
}

/// Tick cada 250 ms y escucha del teclado.
///
/// # Parámetros
/// - `_state`: estado actual (no usado; firma requerida por iced).
///
/// # Retorno
/// Suscripción combinada de temporizador y teclado.
fn subscription(_state: &State) -> Subscription<Message> {
    Subscription::batch([
        iced::time::every(Duration::from_millis(250)).map(|_| Message::Tick),
        keyboard::listen().map(Message::Keyboard),
    ])
}

/// Título de ventana: pista actual o el nombre de la app.
///
/// # Parámetros
/// - `state`: estado de la sesión.
///
/// # Retorno
/// Texto para la barra de título.
fn window_title(state: &State) -> String {
    match current_track(state) {
        Some(track) => format!("{} — {}", track.title, display_artist(&track.artist)),
        None => "Bauply".to_string(),
    }
}

/// Escanea una carpeta en segundo plano y emite [`Message::LibraryReady`].
///
/// # Parámetros
/// - `id`: identificador del escaneo ([`State::scan_id`]).
/// - `path`: carpeta a recorrer.
///
/// # Retorno
/// Tarea que produce [`Message::LibraryReady`] al terminar.
fn scan_task(id: u64, path: std::path::PathBuf) -> Task<Message> {
    Task::perform(
        async move {
            Loaded {
                id,
                scan: library::scan_folder(&path),
            }
        },
        Message::LibraryReady,
    )
}

/// Diálogo nativo para elegir carpeta; parte de `start` si es un directorio válido.
///
/// # Parámetros
/// - `start`: carpeta inicial del diálogo, si es válida.
///
/// # Retorno
/// Ruta elegida, o `None` si se cancela.
fn pick_folder(start: Option<std::path::PathBuf>) -> Option<std::path::PathBuf> {
    let mut dialog = rfd::FileDialog::new().set_title("Elegir carpeta de música");
    if let Some(dir) = start.filter(|path| path.is_dir()) {
        dialog = dialog.set_directory(dir);
    }
    dialog.pick_folder()
}

/// Diálogo nativo para elegir una imagen de portada.
///
/// # Retorno
/// Ruta elegida, o `None` si se cancela.
fn pick_cover_image() -> Option<std::path::PathBuf> {
    rfd::FileDialog::new()
        .set_title("Elegir portada")
        .add_filter("Imágenes", &["png", "jpg", "jpeg", "webp", "gif", "bmp"])
        .pick_file()
}
