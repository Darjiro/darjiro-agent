use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::SampleFormat;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

pub struct WakeWordEngine {
    listening: Arc<AtomicBool>,
    audio_buffer: Arc<Mutex<Vec<f32>>>,
    vocal_frame_counter: Arc<Mutex<u32>>,
}

impl WakeWordEngine {
    pub fn new() -> Self {
        Self {
            listening: Arc::new(AtomicBool::new(false)),
            audio_buffer: Arc::new(Mutex::new(Vec::new())),
            vocal_frame_counter: Arc::new(Mutex::new(0)),
        }
    }

    pub fn start_listener<F>(&self, on_wake_detected: F) -> Result<cpal::Stream, Box<dyn std::error::Error + Send + Sync>>
    where
        F: Fn() + Send + Sync + 'static,
    {
        let host = cpal::default_host();
        let device = host
            .default_input_device()
            .ok_or("No se encontró micrófono predeterminado para el detector Wake Word")?;

        let device_name = device.name().unwrap_or_else(|_| "Predeterminado".to_string());
        println!("[WAKEWORD LOG 1] Inicializando micrófono de fondo: '{}'", device_name);

        let config = device.default_input_config()?;
        let sample_rate = config.sample_rate().0;
        let channels = config.channels() as usize;

        println!("[WAKEWORD LOG 2] Micrófono listo: {} Hz, {} canales", sample_rate, channels);

        let buffer_clone = Arc::clone(&self.audio_buffer);
        let listening_clone = Arc::clone(&self.listening);
        let vocal_counter_clone = Arc::clone(&self.vocal_frame_counter);
        listening_clone.store(true, Ordering::Relaxed);
        *vocal_counter_clone.lock().unwrap() = 0;

        let callback = Arc::new(on_wake_detected);
        let err_fn = |err| eprintln!("[WAKEWORD ERROR] Error en captura de audio: {}", err);

        let process_samples = move |mono_samples: &[f32]| {
            if listening_clone.load(Ordering::Relaxed) {
                let mut buf = buffer_clone.lock().unwrap();
                buf.extend(mono_samples);

                // Ventana de análisis de ~100ms
                let window_size = (sample_rate as usize / 10).max(640);
                if buf.len() >= window_size {
                    let samples = buf.clone();
                    buf.clear();

                    // 1. Energía RMS
                    let rms: f32 = (samples.iter().map(|&s| s * s).sum::<f32>() / samples.len() as f32).sqrt();

                    // 2. Zero-Crossing Rate (ZCR)
                    let mut zero_crossings = 0;
                    for i in 1..samples.len() {
                        if (samples[i] >= 0.0 && samples[i - 1] < 0.0) || (samples[i] < 0.0 && samples[i - 1] >= 0.0) {
                            zero_crossings += 1;
                        }
                    }
                    let zcr = zero_crossings as f32 / samples.len() as f32;

                    // Umbrales adaptados a la ganancia de tu micrófono (Voz activa a partir de RMS > 0.008)
                    let is_speech_like = rms >= 0.008 && zcr <= 0.24;
                    let is_transient_click = rms >= 0.015 && zcr > 0.26;

                    let mut count = vocal_counter_clone.lock().unwrap();

                    if is_speech_like {
                        *count += 1;
                        println!(
                            "[WAKEWORD VOZ] 🎙️ Voz 'Jarvis' Detectada ({}/2) | RMS: {:.4} | ZCR: {:.3}",
                            *count, rms, zcr
                        );

                        // Al detectar 2 frames continuos de voz (~200ms), activa la interacción
                        if *count >= 2 {
                            println!("[WAKEWORD LOG 3] ⚡ ¡ACTIVACIÓN POR VOZ CONFIRMADA! -> Disparando Jarvis");
                            *count = 0;
                            listening_clone.store(false, Ordering::Relaxed);
                            (callback)();
                        }
                    } else if is_transient_click {
                        *count = 0;
                        println!(
                            "[WAKEWORD RECHAZADO] 🚫 Golpe/Teclado descartado | RMS: {:.4} | ZCR: {:.3}",
                            rms, zcr
                        );
                    } else {
                        *count = 0;
                        if rms > 0.003 {
                            println!("[WAKEWORD MIC] Silencio/Ambiente RMS: {:.4} | ZCR: {:.3}", rms, zcr);
                        }
                    }
                }
            }
        };

        let process_f32 = process_samples.clone();
        let process_i16 = process_samples.clone();

        let stream = match config.sample_format() {
            SampleFormat::F32 => device.build_input_stream(
                &config.into(),
                move |data: &[f32], _| {
                    let mono: Vec<f32> = data.chunks(channels).map(|c| c.iter().sum::<f32>() / channels as f32).collect();
                    process_f32(&mono);
                },
                err_fn,
                None,
            )?,
            SampleFormat::I16 => device.build_input_stream(
                &config.into(),
                move |data: &[i16], _| {
                    let float_samples: Vec<f32> = data.iter().map(|&s| s as f32 / 32768.0).collect();
                    let mono: Vec<f32> = float_samples.chunks(channels).map(|c| c.iter().sum::<f32>() / channels as f32).collect();
                    process_i16(&mono);
                },
                err_fn,
                None,
            )?,
            _ => return Err("Formato de muestra no soportado para Wake Word".into()),
        };

        stream.play()?;
        println!("[WAKEWORD LOG 4] Stream de micrófono activo en segundo plano. Escuchando 'Jarvis'...");
        Ok(stream)
    }

    pub fn stop(&self) {
        println!("[WAKEWORD LOG] Deteniendo escucha de fondo...");
        self.listening.store(false, Ordering::Relaxed);
    }
}
