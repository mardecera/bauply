//! Análisis espectral de waveform: STFT + energía ponderada a graves → barras + cache.

use crate::settings::waveforms_dir;
use realfft::RealFftPlanner;
use rodio::{Decoder, Source};
use rustfft::num_complex::Complex;
use serde::{Deserialize, Serialize};
use std::collections::hash_map::DefaultHasher;
use std::fs::{self, File};
use std::hash::{Hash, Hasher};
use std::io::{BufReader, Write};
use std::path::Path;
use std::time::SystemTime;

/// Cantidad de barras del waveform en la UI.
pub const BAR_COUNT: usize = 52;

/// Versión del formato de cache en disco (v2 = STFT espectral).
const CACHE_VERSION: u32 = 2;

/// Tamaño de la FFT real (resolución ~21 Hz a 44.1 kHz).
const FFT_SIZE: usize = 2048;

/// Salto entre ventanas STFT (50 % de solape).
const HOP_SIZE: usize = 1024;

/// Frecuencia de referencia para el peso de graves (Hz).
const BASS_REF_HZ: f32 = 120.0;

/// Resultado cacheable de un análisis.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct DiskEntry {
    v: u32,
    bars: usize,
    mtime_ms: u128,
    len: u64,
    data: Vec<f32>,
}

/// Metadatos baratos para invalidar cache al cambiar el archivo.
#[derive(Debug, Clone, Copy)]
struct FileStamp {
    len: u64,
    mtime_ms: u128,
}

/// Analiza un archivo de audio y devuelve [`BAR_COUNT`] amplitudes en [0, 1].
///
/// Por tramo temporal calcula STFT (ventanas Hann) y un score de energía
/// espectral con más peso en graves que en agudas. Pensado para segundo plano.
///
/// # Parámetros
/// - `path`: ruta del archivo de audio.
///
/// # Retorno
/// Vector de amplitudes (longitud [`BAR_COUNT`]).
///
/// # Errores
/// Si no se puede abrir o decodificar el archivo, o no hay muestras.
pub fn analyze_path(path: &Path) -> Result<Vec<f32>, String> {
    let file = File::open(path).map_err(|err| format!("no se pudo abrir ({err})"))?;
    let decoder =
        Decoder::try_from(BufReader::new(file)).map_err(|err| format!("no se pudo decodificar ({err})"))?;
    let channels = decoder.channels().get() as usize;
    let sample_rate = decoder.sample_rate().get() as f32;
    if sample_rate < 1.0 {
        return Err("sample rate inválido".to_string());
    }
    let estimated_frames = decoder.total_duration().map(|duration| {
        ((duration.as_secs_f64() * f64::from(sample_rate)).ceil() as u64).max(1)
    });

    let mut planner = RealFftPlanner::<f32>::new();
    let fft = planner.plan_fft_forward(FFT_SIZE);
    let window = hann_window(FFT_SIZE);
    let weights = spectral_weights(sample_rate, FFT_SIZE);

    let mut ring = vec![0.0f32; FFT_SIZE];
    let mut ring_len = 0usize;
    let mut spectrum = fft.make_output_vec();
    let mut scratch = fft.make_input_vec();

    let mut bucket_sum = vec![0.0f64; BAR_COUNT];
    let mut bucket_count = vec![0u64; BAR_COUNT];
    let mut hop_scores: Vec<f32> = Vec::new();

    let mut channel_i = 0usize;
    let mut frame_acc = 0.0f32;
    let mut frame_index = 0u64;
    let mut saw_sample = false;
    let mut samples_since_hop = 0usize;

    for sample in decoder {
        saw_sample = true;
        frame_acc += sample;
        channel_i += 1;
        if channel_i < channels {
            continue;
        }
        channel_i = 0;
        let mono = frame_acc / channels as f32;
        frame_acc = 0.0;

        if ring_len < FFT_SIZE {
            ring[ring_len] = mono;
            ring_len += 1;
        } else {
            ring.copy_within(1..FFT_SIZE, 0);
            ring[FFT_SIZE - 1] = mono;
        }
        samples_since_hop += 1;

        let ready = ring_len == FFT_SIZE
            && (samples_since_hop >= HOP_SIZE || frame_index + 1 == FFT_SIZE as u64);
        if ready {
            samples_since_hop = 0;
            let score = stft_score(&ring, &window, &weights, fft.as_ref(), &mut scratch, &mut spectrum);
            if let Some(total) = estimated_frames {
                let center = frame_index.saturating_sub((FFT_SIZE as u64 / 2).saturating_sub(1));
                let bucket =
                    ((center * BAR_COUNT as u64) / total).min(BAR_COUNT as u64 - 1) as usize;
                bucket_sum[bucket] += f64::from(score);
                bucket_count[bucket] += 1;
            } else {
                hop_scores.push(score);
            }
        }
        frame_index += 1;
    }

    if !saw_sample {
        return Err("el archivo no tiene muestras de audio".to_string());
    }

    // Señal más corta que una ventana: zero-pad y una sola FFT.
    if ring_len > 0 && bucket_count.iter().all(|&c| c == 0) && hop_scores.is_empty() {
        let mut padded = vec![0.0f32; FFT_SIZE];
        padded[..ring_len].copy_from_slice(&ring[..ring_len]);
        let score = stft_score(
            &padded,
            &window,
            &weights,
            fft.as_ref(),
            &mut scratch,
            &mut spectrum,
        );
        if estimated_frames.is_some() {
            bucket_sum[0] = f64::from(score);
            bucket_count[0] = 1;
        } else {
            hop_scores.push(score);
        }
    }

    let bars = if estimated_frames.is_some() {
        let mut bars = vec![0.0f32; BAR_COUNT];
        for i in 0..BAR_COUNT {
            if bucket_count[i] > 0 {
                bars[i] = (bucket_sum[i] / bucket_count[i] as f64) as f32;
            }
        }
        fill_empty_buckets(&mut bars, &bucket_count);
        bars
    } else {
        downsample_scores(&hop_scores, BAR_COUNT)
    };

    Ok(normalize_bars(bars))
}

/// Carga barras cacheadas en disco si coinciden sello y versión.
///
/// # Parámetros
/// - `path`: ruta del archivo de audio.
///
/// # Retorno
/// Barras cacheadas, o `None` si no hay entrada válida.
pub fn load_cached(path: &Path) -> Option<Vec<f32>> {
    let stamp = file_stamp(path)?;
    let cache_path = cache_file_path(path, &stamp)?;
    let text = fs::read_to_string(cache_path).ok()?;
    let entry: DiskEntry = serde_json::from_str(&text).ok()?;
    if entry.v != CACHE_VERSION || entry.bars != BAR_COUNT {
        return None;
    }
    if entry.len != stamp.len || entry.mtime_ms != stamp.mtime_ms {
        return None;
    }
    if entry.data.len() != BAR_COUNT || entry.data.iter().any(|v| !v.is_finite()) {
        return None;
    }
    Some(entry.data)
}

/// Guarda barras en disco junto a la configuración (best-effort).
///
/// # Parámetros
/// - `path`: ruta del archivo de audio.
/// - `bars`: amplitudes normalizadas.
pub fn save_cached(path: &Path, bars: &[f32]) {
    if bars.len() != BAR_COUNT {
        return;
    }
    let Some(stamp) = file_stamp(path) else {
        return;
    };
    let Some(cache_path) = cache_file_path(path, &stamp) else {
        return;
    };
    if let Some(parent) = cache_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let entry = DiskEntry {
        v: CACHE_VERSION,
        bars: BAR_COUNT,
        mtime_ms: stamp.mtime_ms,
        len: stamp.len,
        data: bars.to_vec(),
    };
    let Ok(json) = serde_json::to_string(&entry) else {
        return;
    };
    let tmp = cache_path.with_extension("json.tmp");
    if fs::File::create(&tmp)
        .and_then(|mut file| file.write_all(json.as_bytes()))
        .is_ok()
    {
        let _ = fs::rename(tmp, cache_path);
    }
}

/// Amplitud suave de placeholder mientras se analiza.
///
/// # Parámetros
/// - `index`: índice de barra.
/// - `total`: cantidad de barras.
///
/// # Retorno
/// Factor bajo en [0, 1] con leve ondulación.
pub fn placeholder_amplitude(index: usize, total: usize) -> f32 {
    let x = index as f32 / total.max(1) as f32;
    0.16 + 0.07 * (x * std::f32::consts::TAU * 1.5).sin().abs()
}

/// Peso espectral: enfatiza graves y atenúa agudas.
///
/// # Parámetros
/// - `freq_hz`: frecuencia del bin (Hz).
///
/// # Retorno
/// Multiplicador ≥ 0.
pub fn bass_weight(freq_hz: f32) -> f32 {
    if !freq_hz.is_finite() || freq_hz < 1.0 {
        return 0.0;
    }
    // w ≈ (f_ref / (f + f_ref))^1.6 con boost extra bajo 250 Hz.
    let base = (BASS_REF_HZ / (freq_hz + BASS_REF_HZ)).powf(1.6);
    let boost = if freq_hz < 80.0 {
        1.45
    } else if freq_hz < 250.0 {
        1.2
    } else if freq_hz > 4_000.0 {
        0.55
    } else {
        1.0
    };
    base * boost
}

fn spectral_weights(sample_rate: f32, fft_size: usize) -> Vec<f32> {
    let bins = fft_size / 2 + 1;
    let mut weights = Vec::with_capacity(bins);
    for k in 0..bins {
        let freq = k as f32 * sample_rate / fft_size as f32;
        weights.push(bass_weight(freq));
    }
    weights
}

fn hann_window(len: usize) -> Vec<f32> {
    if len <= 1 {
        return vec![1.0; len];
    }
    (0..len)
        .map(|n| {
            0.5 * (1.0 - (std::f32::consts::TAU * n as f32 / (len - 1) as f32).cos())
        })
        .collect()
}

fn stft_score(
    samples: &[f32],
    window: &[f32],
    weights: &[f32],
    fft: &dyn realfft::RealToComplex<f32>,
    scratch: &mut [f32],
    spectrum: &mut [Complex<f32>],
) -> f32 {
    debug_assert_eq!(samples.len(), window.len());
    debug_assert_eq!(scratch.len(), samples.len());
    for i in 0..samples.len() {
        scratch[i] = samples[i] * window[i];
    }
    if fft.process(scratch, spectrum).is_err() {
        return 0.0;
    }
    let mut energy = 0.0f64;
    let n = spectrum.len().min(weights.len());
    for i in 1..n {
        // Omite DC; potencia |X|² ponderada.
        let re = f64::from(spectrum[i].re);
        let im = f64::from(spectrum[i].im);
        energy += (re * re + im * im) * f64::from(weights[i]);
    }
    // Escala estable frente al tamaño de FFT.
    let norm = (samples.len() as f64).max(1.0);
    ((energy / (norm * norm)).sqrt()) as f32
}

fn downsample_scores(scores: &[f32], bars: usize) -> Vec<f32> {
    let mut out = vec![0.0f32; bars];
    if scores.is_empty() || bars == 0 {
        return out;
    }
    let mut sums = vec![0.0f64; bars];
    let mut counts = vec![0u64; bars];
    for (i, &score) in scores.iter().enumerate() {
        let bucket = (i * bars) / scores.len();
        let bucket = bucket.min(bars - 1);
        sums[bucket] += f64::from(score);
        counts[bucket] += 1;
    }
    for i in 0..bars {
        if counts[i] > 0 {
            out[i] = (sums[i] / counts[i] as f64) as f32;
        }
    }
    fill_empty_buckets(&mut out, &counts);
    out
}

fn fill_empty_buckets(bars: &mut [f32], counts: &[u64]) {
    if bars.is_empty() {
        return;
    }
    // Propaga el vecino anterior/siguiente para huecos sin hops FFT.
    let mut last = 0.0f32;
    for i in 0..bars.len() {
        if counts[i] > 0 {
            last = bars[i];
        } else if last > 0.0 {
            bars[i] = last * 0.85;
        }
    }
    let mut next = 0.0f32;
    for i in (0..bars.len()).rev() {
        if counts[i] > 0 {
            next = bars[i];
        } else if bars[i] <= 0.0 && next > 0.0 {
            bars[i] = next * 0.85;
        }
    }
}

fn normalize_bars(mut bars: Vec<f32>) -> Vec<f32> {
    let max = bars
        .iter()
        .copied()
        .filter(|v| v.is_finite())
        .fold(0.0f32, f32::max);
    if max <= 1e-6 {
        bars.fill(0.15);
        return bars;
    }
    for value in &mut bars {
        let normalized = (*value / max).clamp(0.0, 1.0);
        // Suelo visible para barras casi silenciosas.
        *value = 0.12 + 0.88 * normalized;
    }
    bars
}

fn file_stamp(path: &Path) -> Option<FileStamp> {
    let meta = fs::metadata(path).ok()?;
    let mtime_ms = meta
        .modified()
        .ok()
        .and_then(|time| time.duration_since(SystemTime::UNIX_EPOCH).ok())
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    Some(FileStamp {
        len: meta.len(),
        mtime_ms,
    })
}

fn cache_file_path(path: &Path, stamp: &FileStamp) -> Option<std::path::PathBuf> {
    let mut hasher = DefaultHasher::new();
    path.hash(&mut hasher);
    stamp.len.hash(&mut hasher);
    stamp.mtime_ms.hash(&mut hasher);
    let key = format!("{:016x}", hasher.finish());
    Some(waveforms_dir().join(format!("{key}.json")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_scales_and_floors() {
        let bars = normalize_bars(vec![0.0, 0.5, 1.0, 0.25]);
        assert_eq!(bars.len(), 4);
        assert!((bars[2] - 1.0).abs() < 1e-5);
        assert!(bars[0] >= 0.12);
        assert!(bars[1] < bars[2]);
    }

    #[test]
    fn downsample_averages_hops() {
        let scores = vec![0.1, 0.9, 0.2, 0.3, 0.8, 0.1];
        let bars = downsample_scores(&scores, 3);
        assert_eq!(bars.len(), 3);
        assert!((bars[0] - 0.5).abs() < 1e-5);
        assert!((bars[1] - 0.25).abs() < 1e-5);
        assert!((bars[2] - 0.45).abs() < 1e-5);
    }

    #[test]
    fn bass_weight_favors_low_frequencies() {
        let low = bass_weight(60.0);
        let mid = bass_weight(1_000.0);
        let high = bass_weight(8_000.0);
        assert!(low > mid);
        assert!(mid > high);
        assert!(bass_weight(0.0) == 0.0);
    }

    #[test]
    fn spectral_score_bass_louder_than_treble() {
        let sample_rate = 8_000.0f32;
        let mut planner = RealFftPlanner::<f32>::new();
        let fft = planner.plan_fft_forward(FFT_SIZE);
        let window = hann_window(FFT_SIZE);
        let weights = spectral_weights(sample_rate, FFT_SIZE);
        let mut scratch = fft.make_input_vec();
        let mut spectrum = fft.make_output_vec();

        let bass = tone_window(60.0, sample_rate, FFT_SIZE);
        let treble = tone_window(3_000.0, sample_rate, FFT_SIZE);
        let bass_score = stft_score(
            &bass,
            &window,
            &weights,
            fft.as_ref(),
            &mut scratch,
            &mut spectrum,
        );
        let treble_score = stft_score(
            &treble,
            &window,
            &weights,
            fft.as_ref(),
            &mut scratch,
            &mut spectrum,
        );
        assert!(
            bass_score > treble_score * 1.5,
            "bass={bass_score} treble={treble_score}"
        );
    }

    #[test]
    fn analyze_wav_with_tone_produces_bars() {
        let dir = std::env::temp_dir().join(format!("bauply-wave-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("tono.wav");
        write_tone_wav(&path, 8_000, 1, 1, 110.0);
        let bars = analyze_path(&path).expect("análisis");
        assert_eq!(bars.len(), BAR_COUNT);
        assert!(bars.iter().all(|v| v.is_finite() && *v >= 0.12 && *v <= 1.0));
        assert!(bars.iter().copied().fold(0.0f32, f32::max) > 0.5);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn analyze_bass_section_taller_than_treble_section() {
        let dir = std::env::temp_dir().join(format!("bauply-wave-split-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("split.wav");
        // 2 s: graves → agudas, misma amplitud.
        write_split_tone_wav(&path, 8_000, 2, 80.0, 3_500.0);
        let bars = analyze_path(&path).expect("análisis");
        let mid = BAR_COUNT / 2;
        let bass_mean: f32 = bars[..mid].iter().sum::<f32>() / mid as f32;
        let treble_mean: f32 = bars[mid..].iter().sum::<f32>() / (BAR_COUNT - mid) as f32;
        assert!(
            bass_mean > treble_mean,
            "bass_mean={bass_mean} treble_mean={treble_mean}"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn disk_cache_roundtrip_and_rejects_old_version() {
        let dir = std::env::temp_dir().join(format!("bauply-wave-cache-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("cache.wav");
        write_tone_wav(&path, 8_000, 1, 1, 110.0);
        let bars = analyze_path(&path).unwrap();
        save_cached(&path, &bars);
        let loaded = load_cached(&path).expect("cache");
        assert_eq!(loaded.len(), bars.len());
        for (a, b) in bars.iter().zip(loaded.iter()) {
            assert!((a - b).abs() < 1e-5);
        }

        // Simula entrada v1 temporal: load_cached debe invalidar.
        let stamp = file_stamp(&path).unwrap();
        let cache_path = cache_file_path(&path, &stamp).unwrap();
        let old = DiskEntry {
            v: 1,
            bars: BAR_COUNT,
            mtime_ms: stamp.mtime_ms,
            len: stamp.len,
            data: bars.clone(),
        };
        fs::write(&cache_path, serde_json::to_string(&old).unwrap()).unwrap();
        assert!(load_cached(&path).is_none());

        let _ = fs::remove_file(&cache_path);
        let _ = fs::remove_dir_all(&dir);
    }

    fn tone_window(freq_hz: f32, sample_rate: f32, len: usize) -> Vec<f32> {
        (0..len)
            .map(|i| {
                let t = i as f32 / sample_rate;
                (t * freq_hz * std::f32::consts::TAU).sin() * 0.8
            })
            .collect()
    }

    fn write_tone_wav(path: &Path, sample_rate: u32, channels: u16, seconds: u32, freq_hz: f32) {
        let bits_per_sample = 16u16;
        let frames = sample_rate * seconds;
        let data_len = frames * u32::from(channels) * u32::from(bits_per_sample / 8);
        let mut bytes = Vec::with_capacity(44 + data_len as usize);
        write_wav_header(&mut bytes, sample_rate, channels, bits_per_sample, data_len);
        for i in 0..frames {
            let t = i as f32 / sample_rate as f32;
            let env = 0.35 + 0.65 * ((t * std::f32::consts::PI * 4.0).sin().abs());
            let sample = (t * freq_hz * std::f32::consts::TAU).sin() * env;
            let int = (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
            for _ in 0..channels {
                bytes.extend_from_slice(&int.to_le_bytes());
            }
        }
        fs::write(path, bytes).unwrap();
    }

    fn write_split_tone_wav(
        path: &Path,
        sample_rate: u32,
        seconds: u32,
        low_hz: f32,
        high_hz: f32,
    ) {
        let channels = 1u16;
        let bits_per_sample = 16u16;
        let frames = sample_rate * seconds;
        let half = frames / 2;
        let data_len = frames * u32::from(channels) * u32::from(bits_per_sample / 8);
        let mut bytes = Vec::with_capacity(44 + data_len as usize);
        write_wav_header(&mut bytes, sample_rate, channels, bits_per_sample, data_len);
        for i in 0..frames {
            let t = i as f32 / sample_rate as f32;
            let freq = if i < half { low_hz } else { high_hz };
            let sample = (t * freq * std::f32::consts::TAU).sin() * 0.75;
            let int = (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
            bytes.extend_from_slice(&int.to_le_bytes());
        }
        fs::write(path, bytes).unwrap();
    }

    fn write_wav_header(
        bytes: &mut Vec<u8>,
        sample_rate: u32,
        channels: u16,
        bits_per_sample: u16,
        data_len: u32,
    ) {
        bytes.extend_from_slice(b"RIFF");
        bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
        bytes.extend_from_slice(b"WAVE");
        bytes.extend_from_slice(b"fmt ");
        bytes.extend_from_slice(&16u32.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&channels.to_le_bytes());
        bytes.extend_from_slice(&sample_rate.to_le_bytes());
        let byte_rate = sample_rate * u32::from(channels) * u32::from(bits_per_sample / 8);
        bytes.extend_from_slice(&byte_rate.to_le_bytes());
        let block_align = channels * (bits_per_sample / 8);
        bytes.extend_from_slice(&block_align.to_le_bytes());
        bytes.extend_from_slice(&bits_per_sample.to_le_bytes());
        bytes.extend_from_slice(b"data");
        bytes.extend_from_slice(&data_len.to_le_bytes());
    }
}
