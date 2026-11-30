use crate::audio::waveform::{self, BAR_COUNT};
use crate::audio::AudioEngine;
use crate::library::Track;
use crate::settings::{Settings, ThemeMode};
use iced::keyboard;
use iced::widget::image;
use iced::Task;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use super::cover;
use super::Message;

/// Pantalla activa de la app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// Lista de canciones / agregar carpeta.
    Library,
    /// Reproductor de la pista actual.
    Player,
    /// Editor de metadatos de una pista.
    Editor,
    /// Preferencias (tema, etc.).
    Settings,
}

/// Borrador del editor de metadatos (campos editables + portada).
#[derive(Debug, Clone)]
pub struct MetadataEditor {
    /// Índice en [`State::tracks`] al abrir el editor.
    pub track_index: usize,
    /// Ruta del archivo (estable aunque reordene la lista).
    pub path: PathBuf,
    pub title: String,
    pub artist: String,
    /// Portada actual o recién elegida.
    pub cover_bytes: Option<Arc<[u8]>>,
    pub cover_handle: Option<image::Handle>,
    /// Si el usuario eligió una imagen nueva para incrustar.
    pub cover_changed: bool,
    pub saving: bool,
    pub error: String,
}

/// Resultado asíncrono de guardar metadatos (y posible rename).
#[derive(Debug, Clone)]
pub struct MetadataSaveResult {
    /// Ruta antes del rename.
    pub old_path: PathBuf,
    /// Ruta efectiva tras el intento de rename (igual a [`Self::old_path`] si no cambió).
    pub path: PathBuf,
    pub title: String,
    pub artist: String,
    pub cover: Option<Arc<[u8]>>,
    pub cover_changed: bool,
    /// `true` si lofty escribió los tags (aunque el rename haya fallado).
    pub tags_written: bool,
    pub error: Option<String>,
}

/// Estado de la sesión: biblioteca, reproducción y mensajes de estado.
pub struct State {
    pub engine: Option<AudioEngine>,
    pub audio_error: Option<String>,
    pub folder: Option<std::path::PathBuf>,
    pub tracks: Arc<Vec<Track>>,
    /// Contador para invalidar la lista perezosa de la UI al cambiar pistas.
    pub library_generation: u64,
    pub current: Option<usize>,
    pub playing: bool,
    /// Indica que ya hubo audio en la pista actual (sirve para auto-siguiente al vaciar).
    pub heard_audio: bool,
    pub position: Duration,
    pub duration: Duration,
    pub volume: f32,
    /// Mientras el usuario arrastra el seek, no se sobrescribe la posición desde el motor.
    pub scrubbing: bool,
    pub loading: bool,
    pub truncated: bool,
    pub status: String,
    /// Identificador del escaneo en curso; descarta resultados obsoletos.
    pub scan_id: u64,
    /// Repetir la pista actual al terminar.
    pub repeat: bool,
    /// Avance aleatorio entre pistas.
    pub shuffle: bool,
    /// Rutas marcadas como favoritas en la sesión.
    pub favorites: HashSet<PathBuf>,
    /// Vista activa.
    pub screen: Screen,
    /// Editor de metadatos abierto, si hay.
    pub editor: Option<MetadataEditor>,
    /// Handle de portada cacheado (evita parpadeo).
    pub cover_handle: Option<image::Handle>,
    /// Ruta asociada a [`Self::cover_handle`].
    pub cover_for: Option<PathBuf>,
    /// Última pista a restaurar tras el escaneo inicial.
    pub pending_last_track: Option<PathBuf>,
    /// Barras del waveform de la pista actual (si ya se analizó).
    pub waveform_bars: Option<Arc<[f32]>>,
    /// Ruta asociada a [`Self::waveform_bars`] / placeholder pendiente.
    pub waveform_for: Option<PathBuf>,
    /// Identificador del análisis en curso; descarta resultados obsoletos.
    pub waveform_id: u64,
    /// Cache en memoria de waveforms por ruta.
    pub waveform_memory: HashMap<PathBuf, Arc<[f32]>>,
    /// Apariencia clara u oscura (persistida).
    pub theme: ThemeMode,
    /// Índice de la pista con el menú de opciones abierto (sheet inferior).
    pub track_menu: Option<usize>,
    /// Tras guardar metadatos de la pista en reproducción, reiniciar esta ruta.
    pub replay_after_metadata: Option<PathBuf>,
}

/// Resultado asíncrono de un escaneo, emparejado con su [`State::scan_id`].
#[derive(Debug, Clone)]
pub struct Loaded {
    pub id: u64,
    pub scan: crate::library::Scan,
}

/// Resultado asíncrono del análisis de waveform.
#[derive(Debug, Clone)]
pub struct WaveformLoaded {
    pub id: u64,
    pub path: PathBuf,
    pub bars: Option<Arc<[f32]>>,
}

impl State {
    /// Sincroniza posición con el motor; si termina una pista escuchada, avanza.
    ///
    /// # Retorno
    /// Tarea de waveform si el avance cambia de pista; si no, [`Task::none`].
    pub fn on_tick(&mut self) -> Task<Message> {
        if self.scrubbing {
            return Task::none();
        }
        let Some(engine) = self.engine.as_ref() else {
            return Task::none();
        };
        if engine.is_idle() {
            if self.playing && self.heard_audio {
                self.heard_audio = false;
                if self.repeat {
                    if let Some(index) = self.current {
                        return self.play_index(index);
                    }
                } else {
                    return self.advance(1);
                }
            }
            return Task::none();
        }
        self.position = engine.position();
        if !self.duration.is_zero() && self.position > self.duration {
            self.position = self.duration;
        }
        Task::none()
    }

    /// Atajos: Espacio (play/pausa), flechas (anterior/siguiente). Ignora modificadores y repeats.
    ///
    /// # Parámetros
    /// - `event`: evento de teclado recibido.
    ///
    /// # Retorno
    /// Tarea de waveform si el atajo cambia de pista.
    pub fn on_key(&mut self, event: keyboard::Event) -> Task<Message> {
        let keyboard::Event::KeyPressed {
            key,
            modifiers,
            repeat,
            ..
        } = event
        else {
            return Task::none();
        };
        if repeat || modifiers.control() || modifiers.alt() || modifiers.logo() {
            return Task::none();
        }
        match key {
            keyboard::Key::Named(keyboard::key::Named::Space) => self.toggle_play(),
            keyboard::Key::Named(keyboard::key::Named::ArrowRight) => self.advance(1),
            keyboard::Key::Named(keyboard::key::Named::ArrowLeft) => self.previous(),
            keyboard::Key::Named(keyboard::key::Named::Escape) => {
                if self.track_menu.is_some() {
                    self.track_menu = None;
                } else if self.screen == Screen::Editor {
                    self.cancel_editor();
                } else if self.screen != Screen::Library {
                    self.editor = None;
                    self.track_menu = None;
                    self.screen = Screen::Library;
                }
                Task::none()
            }
            _ => Task::none(),
        }
    }

    /// Alterna reproducción: pausa, reanuda o arranca la primera pista si no hay selección.
    ///
    /// # Retorno
    /// Tarea de waveform si arranca una pista.
    pub fn toggle_play(&mut self) -> Task<Message> {
        if self.tracks.is_empty() || self.engine.is_none() || self.loading {
            return Task::none();
        }
        let Some(index) = self.current else {
            return self.play_index(0);
        };
        let idle = self.engine.as_ref().is_some_and(AudioEngine::is_idle);
        if self.playing {
            if let Some(engine) = self.engine.as_ref() {
                engine.pause();
            }
            self.playing = false;
            return Task::none();
        }
        if idle {
            return self.play_index(index);
        }
        if let Some(engine) = self.engine.as_ref() {
            engine.resume();
            self.playing = true;
        }
        Task::none()
    }

    /// Si la posición supera 3 s, reinicia la pista; si no, va a la anterior (o al inicio).
    ///
    /// # Retorno
    /// Tarea de waveform si cambia de pista.
    pub fn previous(&mut self) -> Task<Message> {
        if self.current.is_some() && self.position.as_secs_f32() > 3.0 {
            self.position = Duration::ZERO;
            if let Some(engine) = self.engine.as_ref() {
                let _ = engine.try_seek(Duration::ZERO);
            }
            return Task::none();
        }
        match self.current {
            Some(index) if index > 0 => self.play_index(index - 1),
            Some(_) => {
                self.position = Duration::ZERO;
                if let Some(engine) = self.engine.as_ref() {
                    let _ = engine.try_seek(Duration::ZERO);
                }
                Task::none()
            }
            None if !self.tracks.is_empty() => self.play_index(0),
            None => Task::none(),
        }
    }

    /// Cambia de pista según el desplazamiento; al pasar el final, detiene la reproducción.
    ///
    /// # Parámetros
    /// - `delta`: desplazamiento relativo (+1 siguiente, −1 anterior, etc.).
    ///
    /// # Retorno
    /// Tarea de waveform si cambia de pista.
    pub fn advance(&mut self, delta: isize) -> Task<Message> {
        if self.tracks.is_empty() {
            return Task::none();
        }
        if self.shuffle && delta > 0 {
            let next = self.next_shuffled_index();
            return self.play_index(next);
        }
        let Some(current) = self.current else {
            if delta > 0 {
                return self.play_index(0);
            }
            return Task::none();
        };
        let next = current as isize + delta;
        if next < 0 {
            return self.play_index(0);
        }
        if next as usize >= self.tracks.len() {
            if self.repeat {
                return self.play_index(0);
            }
            self.playing = false;
            self.heard_audio = false;
            self.position = self.duration;
            if let Some(engine) = self.engine.as_mut() {
                engine.stop(self.volume);
            }
            return Task::none();
        }
        self.play_index(next as usize)
    }

    /// Índice aleatorio distinto del actual cuando hay más de una pista.
    ///
    /// # Retorno
    /// Siguiente índice a reproducir en modo aleatorio.
    fn next_shuffled_index(&self) -> usize {
        let len = self.tracks.len();
        if len <= 1 {
            return 0;
        }
        let current = self.current.unwrap_or(0);
        let tick = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as usize)
            .unwrap_or(0);
        let mut next = (current + 1 + tick % (len - 1)) % len;
        if next == current {
            next = (next + 1) % len;
        }
        next
    }

    /// Alterna favorito de la pista actual.
    pub fn toggle_favorite_current(&mut self) {
        let Some(track) = current_track(self) else {
            return;
        };
        let path = track.path.clone();
        if !self.favorites.remove(&path) {
            self.favorites.insert(path);
        }
    }

    /// Abre el editor de metadatos para la pista en `index`.
    ///
    /// # Parámetros
    /// - `index`: posición en [`State::tracks`].
    pub fn open_editor(&mut self, index: usize) {
        let Some(track) = self.tracks.get(index) else {
            return;
        };
        let cover_handle = track
            .cover
            .as_ref()
            .and_then(|bytes| cover::handle_from_bytes(bytes));
        self.editor = Some(MetadataEditor {
            track_index: index,
            path: track.path.clone(),
            title: track.title.clone(),
            artist: track.artist.clone(),
            cover_bytes: track.cover.clone(),
            cover_handle,
            cover_changed: false,
            saving: false,
            error: String::new(),
        });
        self.track_menu = None;
        self.screen = Screen::Editor;
        self.status.clear();
    }

    /// Cierra el editor sin guardar y vuelve a la lista.
    pub fn cancel_editor(&mut self) {
        self.editor = None;
        self.screen = Screen::Library;
    }

    /// Aplica una imagen elegida al borrador del editor.
    ///
    /// # Parámetros
    /// - `path`: archivo de imagen seleccionado.
    ///
    /// # Retorno
    /// `true` si se cargó; si no, deja el error en el editor.
    pub fn apply_editor_cover_file(&mut self, path: PathBuf) -> bool {
        let Some(editor) = self.editor.as_mut() else {
            return false;
        };
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(err) => {
                editor.error = format!("No se pudo leer la imagen: {err}");
                return false;
            }
        };
        let Some(handle) = cover::handle_from_bytes(&bytes) else {
            editor.error = "El archivo no es una imagen válida.".to_string();
            return false;
        };
        editor.cover_bytes = Some(Arc::from(bytes.into_boxed_slice()));
        editor.cover_handle = Some(handle);
        editor.cover_changed = true;
        editor.error.clear();
        true
    }

    /// Lanza el guardado asíncrono de metadatos y rename del editor.
    ///
    /// Escribe tags in-place y, si el título no está vacío, renombra el archivo en la
    /// misma carpeta. Si la pista editada está en reproducción, detiene el audio para
    /// liberar el archivo y marca reinicio tras un guardado exitoso.
    ///
    /// # Retorno
    /// Tarea que emite [`Message::MetadataSaved`], o [`Task::none`].
    pub fn save_editor(&mut self) -> Task<Message> {
        let (path, title, artist, cover_changed, cover) = {
            let Some(editor) = self.editor.as_mut() else {
                return Task::none();
            };
            if editor.saving {
                return Task::none();
            }
            editor.saving = true;
            editor.error.clear();
            let cover = if editor.cover_changed {
                editor.cover_bytes.clone()
            } else {
                None
            };
            (
                editor.path.clone(),
                editor.title.clone(),
                editor.artist.clone(),
                editor.cover_changed,
                cover,
            )
        };

        self.replay_after_metadata = None;
        // Liberar el archivo si el motor lo tiene abierto (Windows).
        if current_track(self).is_some_and(|track| track.path == path) {
            let was_playing = self.playing;
            if let Some(engine) = self.engine.as_mut() {
                engine.stop(self.volume);
            }
            self.playing = false;
            self.heard_audio = false;
            if was_playing {
                self.replay_after_metadata = Some(path.clone());
            }
        }

        Task::perform(
            async move {
                let cover_slice = cover.as_ref().map(|bytes| bytes.as_ref());
                let old_path = path.clone();
                let write_result =
                    crate::library::write_track_metadata(&path, &title, &artist, cover_slice);

                let display_title = |path: &std::path::Path| {
                    let trimmed = title.trim();
                    if trimmed.is_empty() {
                        crate::library::file_title(path)
                    } else {
                        trimmed.to_string()
                    }
                };

                match write_result {
                    Err(error) => {
                        let title = display_title(&old_path);
                        MetadataSaveResult {
                            old_path,
                            path,
                            title,
                            artist: artist.trim().to_string(),
                            cover,
                            cover_changed,
                            tags_written: false,
                            error: Some(error),
                        }
                    }
                    Ok(()) => match crate::library::rename_file_to_title(&path, title.trim()) {
                        Ok(new_path) => {
                            let title = display_title(&new_path);
                            MetadataSaveResult {
                                old_path,
                                path: new_path,
                                title,
                                artist: artist.trim().to_string(),
                                cover,
                                cover_changed,
                                tags_written: true,
                                error: None,
                            }
                        }
                        Err(error) => {
                            let title = display_title(&path);
                            MetadataSaveResult {
                                old_path,
                                path,
                                title,
                                artist: artist.trim().to_string(),
                                cover,
                                cover_changed,
                                tags_written: true,
                                error: Some(error),
                            }
                        }
                    },
                }
            },
            Message::MetadataSaved,
        )
    }

    /// Aplica el resultado del guardado: actualiza biblioteca/ruta o muestra error.
    ///
    /// Si los tags se escribieron pero el rename falló, deja el error en el editor
    /// (tags ya persistidos). Si todo OK y la pista estaba en reproducción, la reinicia.
    ///
    /// # Parámetros
    /// - `result`: datos escritos, ruta final y posible error.
    ///
    /// # Retorno
    /// Tarea de reinicio (`play_index`) si aplica; si no, [`Task::none`].
    pub fn apply_metadata_save(&mut self, result: MetadataSaveResult) -> Task<Message> {
        let Some(editor) = self.editor.as_mut() else {
            self.replay_after_metadata = None;
            return Task::none();
        };
        if editor.path != result.old_path {
            return Task::none();
        }
        if !result.tags_written {
            editor.saving = false;
            editor.error = result.error.unwrap_or_else(|| {
                "No se pudieron guardar los metadatos.".to_string()
            });
            self.replay_after_metadata = None;
            return Task::none();
        }

        let index = self
            .tracks
            .iter()
            .position(|track| track.path == result.old_path)
            .unwrap_or(editor.track_index);

        let renamed = result.path != result.old_path;
        if let Some(track) = Arc::make_mut(&mut self.tracks).get_mut(index) {
            track.title = result.title.clone();
            track.artist = result.artist.clone();
            if result.cover_changed {
                track.cover = result.cover.clone();
            }
            if renamed {
                track.path = result.path.clone();
            }
        }

        if renamed {
            if self.favorites.remove(&result.old_path) {
                self.favorites.insert(result.path.clone());
            }
            if let Some(bars) = self.waveform_memory.remove(&result.old_path) {
                self.waveform_memory.insert(result.path.clone(), bars);
            }
            if self.waveform_for.as_ref() == Some(&result.old_path) {
                self.waveform_for = Some(result.path.clone());
            }
            if self.cover_for.as_ref() == Some(&result.old_path) {
                self.cover_for = Some(result.path.clone());
            }
            if self.replay_after_metadata.as_ref() == Some(&result.old_path) {
                self.replay_after_metadata = Some(result.path.clone());
            }
            if let Some(pending) = self.pending_last_track.as_mut() {
                if *pending == result.old_path {
                    *pending = result.path.clone();
                }
            }
            if let Some(editor) = self.editor.as_mut() {
                editor.path = result.path.clone();
            }
        }

        self.library_generation = self.library_generation.wrapping_add(1);

        // Tags OK pero rename falló: deja el error visible y no cierra el editor.
        if let Some(error) = result.error {
            if let Some(editor) = self.editor.as_mut() {
                editor.saving = false;
                editor.error = error;
            }
            self.refresh_cover();
            self.persist();
            return Task::none();
        }

        self.editor = None;
        self.screen = Screen::Library;
        self.status.clear();

        // Forzar recarga de portada del player si es la pista actual.
        if self.cover_for.as_ref() == Some(&result.path)
            || self.cover_for.as_ref() == Some(&result.old_path)
        {
            self.cover_for = None;
        }
        self.refresh_cover();
        self.persist();

        let should_replay = self.replay_after_metadata.as_ref().is_some_and(|path| {
            path == &result.path || path == &result.old_path
        });
        self.replay_after_metadata = None;
        if should_replay {
            return self.play_index(index);
        }
        Task::none()
    }

    /// Salta a una fracción [0, 1] de la duración actual.
    ///
    /// # Parámetros
    /// - `fraction`: progreso relativo solicitado.
    pub fn seek_fraction(&mut self, fraction: f32) {
        if self.duration.is_zero() {
            return;
        }
        let fraction = if fraction.is_finite() {
            fraction.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.position = self.duration.mul_f32(fraction);
        self.scrubbing = false;
        if let Some(engine) = self.engine.as_ref() {
            if let Err(err) = engine.try_seek(self.position) {
                self.status = format!("No se pudo buscar en la pista: {err}");
            }
        }
    }

    /// Selecciona una pista sin iniciar audio (p. ej. restauración al abrir).
    ///
    /// # Parámetros
    /// - `index`: posición en [`State::tracks`].
    ///
    /// # Retorno
    /// Tarea de análisis de waveform si hace falta.
    pub fn select_index(&mut self, index: usize) -> Task<Message> {
        let Some(track) = self.tracks.get(index) else {
            return Task::none();
        };
        self.current = Some(index);
        self.duration = track.duration;
        self.position = Duration::ZERO;
        self.playing = false;
        self.heard_audio = false;
        self.scrubbing = false;
        self.screen = Screen::Player;
        self.refresh_cover();
        self.persist();
        self.request_waveform()
    }

    /// Actualiza el handle de portada solo si cambió la pista (anti-parpadeo).
    pub fn refresh_cover(&mut self) {
        let path = current_track(self).map(|track| track.path.clone());
        if path == self.cover_for {
            return;
        }
        self.cover_for = path;
        self.cover_handle = current_track(self)
            .and_then(|track| track.cover.as_ref())
            .and_then(|bytes| cover::handle_from_bytes(bytes));
    }

    /// Reproduce la pista en el índice dado; actualiza duración si el decoder la aporta.
    ///
    /// # Parámetros
    /// - `index`: posición en [`State::tracks`].
    ///
    /// # Retorno
    /// Tarea de análisis de waveform si hace falta.
    pub fn play_index(&mut self, index: usize) -> Task<Message> {
        let Some(track) = self.tracks.get(index) else {
            return Task::none();
        };
        let path = track.path.clone();
        let known = track.duration;
        let title = track.title.clone();
        let Some(engine) = self.engine.as_mut() else {
            self.status = self
                .audio_error
                .clone()
                .unwrap_or_else(|| "No hay dispositivo de audio.".to_string());
            return Task::none();
        };
        match engine.play_file(&path, self.volume) {
            Ok(decoded) => {
                let duration = if decoded.is_zero() { known } else { decoded };
                if known.is_zero() && !duration.is_zero() {
                    if let Some(track) = Arc::make_mut(&mut self.tracks).get_mut(index) {
                        track.duration = duration;
                    }
                    self.library_generation = self.library_generation.wrapping_add(1);
                }
                self.current = Some(index);
                self.position = Duration::ZERO;
                self.duration = duration;
                self.playing = true;
                self.heard_audio = true;
                self.scrubbing = false;
                self.status.clear();
                self.screen = Screen::Player;
                self.refresh_cover();
                self.persist();
                self.request_waveform()
            }
            Err(err) => {
                engine.stop(self.volume);
                self.current = Some(index);
                self.playing = false;
                self.heard_audio = false;
                self.position = Duration::ZERO;
                self.duration = known;
                self.status = format!("No se pudo reproducir «{title}»: {err}");
                self.screen = Screen::Player;
                self.refresh_cover();
                self.request_waveform()
            }
        }
    }

    /// Obtiene o solicita el waveform de la pista actual (cache → análisis async).
    ///
    /// # Retorno
    /// Tarea que emite [`Message::WaveformLoaded`], o [`Task::none`].
    pub fn request_waveform(&mut self) -> Task<Message> {
        let Some(track) = current_track(self) else {
            self.waveform_bars = None;
            self.waveform_for = None;
            return Task::none();
        };
        let path = track.path.clone();

        if self.waveform_for.as_ref() == Some(&path) && self.waveform_bars.is_some() {
            return Task::none();
        }

        if let Some(cached) = self.waveform_memory.get(&path).cloned() {
            self.waveform_bars = Some(cached);
            self.waveform_for = Some(path);
            return Task::none();
        }

        if let Some(bars) = waveform::load_cached(&path) {
            if bars.len() == BAR_COUNT {
                let bars: Arc<[f32]> = Arc::from(bars);
                self.waveform_memory.insert(path.clone(), bars.clone());
                self.waveform_bars = Some(bars);
                self.waveform_for = Some(path);
                return Task::none();
            }
        }

        // Placeholder mientras el análisis corre en segundo plano.
        self.waveform_bars = None;
        self.waveform_for = Some(path.clone());
        self.waveform_id = self.waveform_id.wrapping_add(1);
        let id = self.waveform_id;
        Task::perform(
            async move {
                let bars = waveform::analyze_path(&path).ok().map(|data| {
                    waveform::save_cached(&path, &data);
                    Arc::<[f32]>::from(data)
                });
                WaveformLoaded { id, path, bars }
            },
            Message::WaveformLoaded,
        )
    }

    /// Aplica un resultado de análisis si sigue siendo el vigente.
    ///
    /// # Parámetros
    /// - `loaded`: barras calculadas (o fallo) para una ruta.
    pub fn apply_waveform(&mut self, loaded: WaveformLoaded) {
        if loaded.id != self.waveform_id {
            return;
        }
        let Some(bars) = loaded.bars else {
            return;
        };
        if bars.len() != BAR_COUNT {
            return;
        }
        self.waveform_memory
            .insert(loaded.path.clone(), Arc::clone(&bars));
        if self.waveform_for.as_ref() == Some(&loaded.path) {
            self.waveform_bars = Some(bars);
        }
    }

    /// Guarda carpeta, última pista, volumen y tema; ante error, actualiza [`State::status`].
    pub fn persist(&mut self) {
        let last_track = current_track(self).map(|track| track.path.clone());
        let settings = Settings {
            last_folder: self.folder.clone(),
            last_track,
            volume: self.volume,
            theme: self.theme,
        };
        if let Err(err) = settings.save() {
            self.status = format!("No se pudo guardar la configuración: {err}");
        }
    }
}

impl Drop for State {
    fn drop(&mut self) {
        self.persist();
    }
}

/// Pista actualmente seleccionada, si el índice es válido.
///
/// # Parámetros
/// - `state`: estado de la sesión.
///
/// # Retorno
/// Referencia a la pista actual, o `None`.
pub fn current_track(state: &State) -> Option<&Track> {
    state.current.and_then(|index| state.tracks.get(index))
}

/// Artista para mostrar; «Artista desconocido» si el campo está vacío.
///
/// # Parámetros
/// - `artist`: nombre de artista (puede estar vacío).
///
/// # Retorno
/// Texto listo para la UI.
pub fn display_artist(artist: &str) -> &str {
    if artist.trim().is_empty() {
        "Artista desconocido"
    } else {
        artist
    }
}
