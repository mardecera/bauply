use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, Source};
use std::fs::File;
use std::path::Path;
use std::time::Duration;

/// Reproductor conectado al dispositivo de audio por defecto.
pub struct AudioEngine {
    player: Player,
    sink: MixerDeviceSink,
}

impl AudioEngine {
    /// Abre el sink por defecto y crea un [`Player`] conectado a su mezclador.
    ///
    /// # Retorno
    /// Motor listo para reproducir.
    ///
    /// # Errores
    /// Mensaje si no se puede abrir el dispositivo de audio.
    pub fn start() -> Result<Self, String> {
        let sink = DeviceSinkBuilder::open_default_sink()
            .map_err(|err| format!("no se pudo abrir el dispositivo de audio ({err})"))?;
        let player = Player::connect_new(sink.mixer());
        Ok(Self { player, sink })
    }

    /// Decodifica y reproduce el archivo al volumen indicado.
    ///
    /// Sustituye el [`Player`] actual.
    ///
    /// # Parámetros
    /// - `path`: ruta del archivo de audio.
    /// - `volume`: volumen lineal en el rango 0.0–1.0.
    ///
    /// # Retorno
    /// Duración del decodificador, o cero si no la conoce.
    ///
    /// # Errores
    /// Si no se puede abrir o decodificar el archivo.
    pub fn play_file(&mut self, path: &Path, volume: f32) -> Result<Duration, String> {
        let file =
            File::open(path).map_err(|err| format!("no se pudo abrir el archivo ({err})"))?;
        let decoder =
            Decoder::try_from(file).map_err(|err| format!("no se pudo decodificar ({err})"))?;
        let duration = decoder.total_duration().unwrap_or(Duration::ZERO);
        self.player = Player::connect_new(self.sink.mixer());
        self.player.append(decoder);
        self.player.set_volume(volume.clamp(0.0, 1.0));
        self.player.play();
        Ok(duration)
    }

    /// Descarta la cola actual y deja el reproductor en pausa.
    ///
    /// # Parámetros
    /// - `volume`: volumen lineal a aplicar (0.0–1.0).
    pub fn stop(&mut self, volume: f32) {
        self.player = Player::connect_new(self.sink.mixer());
        self.player.set_volume(volume.clamp(0.0, 1.0));
        self.player.pause();
    }

    /// Pausa la reproducción.
    pub fn pause(&self) {
        self.player.pause();
    }

    /// Reanuda la reproducción.
    pub fn resume(&self) {
        self.player.play();
    }

    /// Ajusta el volumen al rango 0.0–1.0.
    ///
    /// # Parámetros
    /// - `volume`: volumen lineal solicitado.
    pub fn set_volume(&self, volume: f32) {
        self.player.set_volume(volume.clamp(0.0, 1.0));
    }

    /// Intenta saltar a una posición en la pista actual.
    ///
/// # Parámetros
/// - `position`: instante de destino.
///
/// # Retorno
/// `Ok(())` si la posición se aplicó.
///
/// # Errores
/// Si el origen no admite seek o falla la operación.
    pub fn try_seek(&self, position: Duration) -> Result<(), String> {
        self.player
            .try_seek(position)
            .map_err(|err| err.to_string())
    }

    /// Posición de reproducción actual.
    ///
    /// # Retorno
    /// Tiempo transcurrido desde el inicio de la fuente.
    pub fn position(&self) -> Duration {
        self.player.get_pos()
    }

    /// Indica si el reproductor está vacío.
    ///
    /// # Retorno
    /// `true` si no hay fuentes en cola.
    pub fn is_idle(&self) -> bool {
        self.player.empty()
    }
}
