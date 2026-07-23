use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream};
use std::sync::{Arc, Mutex};

pub struct AudioRecorder {
    recording: Arc<Mutex<bool>>,
    audio_buffer: Arc<Mutex<Vec<f32>>>,
    detected_sample_rate: Arc<Mutex<u32>>,
}

impl AudioRecorder {
    pub fn new() -> Self {
        Self {
            recording: Arc::new(Mutex::new(false)),
            audio_buffer: Arc::new(Mutex::new(Vec::new())),
            detected_sample_rate: Arc::new(Mutex::new(44100)),
        }
    }

    /// Inicia la grabación usando el micrófono predeterminado del sistema operativo (100% multiplataforma)
    pub fn start_recording(&self) -> Result<Stream, Box<dyn std::error::Error + Send + Sync>> {
        let host = cpal::default_host();
        let device = host
            .default_input_device()
            .ok_or("No se encontró ningún micrófono predeterminado en el sistema operativo")?;

        let device_name = device.name().unwrap_or_else(|_| "Predeterminado".to_string());
        println!("[MIC] Grabando desde micrófono del SO: {}", device_name);

        let config = device.default_input_config()?;
        let sample_rate = config.sample_rate().0;
        let channels = config.channels() as usize;
        *self.detected_sample_rate.lock().unwrap() = sample_rate;

        let buffer_clone = Arc::clone(&self.audio_buffer);
        let recording_clone = Arc::clone(&self.recording);

        buffer_clone.lock().unwrap().clear();
        *recording_clone.lock().unwrap() = true;

        let err_fn = |err| eprintln!("[MIC Error] Error en captura: {}", err);

        let stream = match config.sample_format() {
            SampleFormat::F32 => device.build_input_stream(
                &config.into(),
                move |data: &[f32], _| {
                    if *recording_clone.lock().unwrap() {
                        let mono_samples = convert_to_mono(data, channels);
                        buffer_clone.lock().unwrap().extend(mono_samples);
                    }
                },
                err_fn,
                None,
            )?,
            SampleFormat::I16 => device.build_input_stream(
                &config.into(),
                move |data: &[i16], _| {
                    if *recording_clone.lock().unwrap() {
                        let float_samples: Vec<f32> = data.iter().map(|&s| s as f32 / 32768.0).collect();
                        let mono_samples = convert_to_mono(&float_samples, channels);
                        buffer_clone.lock().unwrap().extend(mono_samples);
                    }
                },
                err_fn,
                None,
            )?,
            SampleFormat::U16 => device.build_input_stream(
                &config.into(),
                move |data: &[u16], _| {
                    if *recording_clone.lock().unwrap() {
                        let float_samples: Vec<f32> = data.iter().map(|&s| (s as f32 - 32768.0) / 32768.0).collect();
                        let mono_samples = convert_to_mono(&float_samples, channels);
                        buffer_clone.lock().unwrap().extend(mono_samples);
                    }
                },
                err_fn,
                None,
            )?,
            _ => return Err("Formato de muestra no soportado".into()),
        };

        stream.play()?;
        Ok(stream)
    }

    /// Espera dinámicamente a que el usuario hable y detecta la pausa de silencio para finalizar la grabación
    pub fn wait_for_speech_end(&self, silence_duration: std::time::Duration, max_timeout: std::time::Duration) {
        let start_time = std::time::Instant::now();
        let mut speech_started = false;
        let mut silence_start: Option<std::time::Instant> = None;
        let speech_threshold = 0.015; // Umbral RMS para voz humana

        while start_time.elapsed() < max_timeout {
            std::thread::sleep(std::time::Duration::from_millis(50));

            if !*self.recording.lock().unwrap() {
                break;
            }

            // Tomar las muestras de los últimos 100ms de audio
            let current_rms = {
                let buffer = self.audio_buffer.lock().unwrap();
                let sample_rate = *self.detected_sample_rate.lock().unwrap() as usize;
                let window_size = sample_rate / 10; // ~100ms
                if buffer.len() < window_size {
                    0.0
                } else {
                    let recent_samples = &buffer[buffer.len() - window_size..];
                    let sum_sq: f32 = recent_samples.iter().map(|&s| s * s).sum();
                    (sum_sq / recent_samples.len() as f32).sqrt()
                }
            };

            if current_rms > speech_threshold {
                if !speech_started {
                    println!("[VAD] Voz detectada, escuchando...");
                }
                speech_started = true;
                silence_start = None;
            } else if speech_started {
                let silence_instant = *silence_start.get_or_insert_with(std::time::Instant::now);
                if silence_instant.elapsed() >= silence_duration {
                    println!("[VAD] Silencio de {:.2}s detectado tras hablar. Finalizando grabación.", silence_duration.as_secs_f32());
                    break;
                }
            } else {
                // Si transcurren 6s sin que el usuario diga nada, tiempo de espera agotado
                if start_time.elapsed() >= std::time::Duration::from_secs(6) {
                    println!("[VAD] Tiempo de espera agotado (no se detectó voz).");
                    break;
                }
            }
        }
    }

    /// Detiene la grabación y hace el remuestreo (resample) a 16000Hz dinámicamente
    pub fn stop_recording(&self) -> Vec<f32> {
        *self.recording.lock().unwrap() = false;
        let mut buffer = self.audio_buffer.lock().unwrap();
        let raw_samples = buffer.clone();
        buffer.clear();

        let source_rate = *self.detected_sample_rate.lock().unwrap();
        resample_to_16k(&raw_samples, source_rate, 16000)
    }
}

/// Convierte muestras de N canales (estéreo/multicanal) a 1 canal (Mono) promediando
fn convert_to_mono(samples: &[f32], channels: usize) -> Vec<f32> {
    if channels <= 1 {
        return samples.to_vec();
    }
    samples
        .chunks(channels)
        .map(|chunk| chunk.iter().sum::<f32>() / channels as f32)
        .collect()
}

/// Remuestra dinámicamente cualquier tasa de audio (44100Hz, 48000Hz, etc.) a 16000Hz mediante interpolación lineal
fn resample_to_16k(samples: &[f32], target_src_rate: u32, target_dst_rate: u32) -> Vec<f32> {
    if samples.is_empty() || target_src_rate == target_dst_rate {
        return samples.to_vec();
    }

    let ratio = target_src_rate as f64 / target_dst_rate as f64;
    let new_len = (samples.len() as f64 / ratio) as usize;
    let mut resampled = Vec::with_capacity(new_len);

    for i in 0..new_len {
        let src_index = i as f64 * ratio;
        let index_floor = src_index.floor() as usize;
        let index_ceil = (index_floor + 1).min(samples.len() - 1);
        let weight = src_index - index_floor as f64;

        let sample = samples[index_floor] as f64 * (1.0 - weight) + samples[index_ceil] as f64 * weight;
        resampled.push(sample as f32);
    }

    resampled
}
