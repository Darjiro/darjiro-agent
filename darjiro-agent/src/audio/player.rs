use rodio::{buffer::SamplesBuffer, OutputStream, Sink};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;

pub struct AudioPlayer {
    active_sink: Arc<Mutex<Option<Arc<Sink>>>>,
}

impl AudioPlayer {
    pub fn new() -> Self {
        Self {
            active_sink: Arc::new(Mutex::new(None)),
        }
    }

    pub fn get_active_sink(&self) -> Arc<Mutex<Option<Arc<Sink>>>> {
        Arc::clone(&self.active_sink)
    }

    pub fn stop(&self) {
        if let Some(sink) = self.active_sink.lock().unwrap().take() {
            sink.stop();
        }
    }

    /// Inicia el hilo reproductor de audio PCM streaming en segundo plano
    pub fn spawn_playback_thread(
        &self,
        mut pcm_rx: mpsc::Receiver<Vec<u8>>,
        cancel_signal: Arc<AtomicBool>,
    ) -> std::thread::JoinHandle<()> {
        let active_sink_clone = Arc::clone(&self.active_sink);

        std::thread::spawn(move || {
            if let Ok((_stream, stream_handle)) = OutputStream::try_default() {
                if let Ok(sink) = Sink::try_new(&stream_handle) {
                    let sink = Arc::new(sink);
                    *active_sink_clone.lock().unwrap() = Some(Arc::clone(&sink));
                    let sample_rate = 48000;
                    let channels = 1;

                    while let Some(pcm_bytes) = pcm_rx.blocking_recv() {
                        if cancel_signal.load(Ordering::Relaxed) {
                            sink.stop();
                            break;
                        }

                        let samples_pcm: Vec<f32> = pcm_bytes
                            .chunks_exact(2)
                            .map(|chunk| {
                                let sample_i16 = i16::from_le_bytes([chunk[0], chunk[1]]);
                                sample_i16 as f32 / 32768.0
                            })
                            .collect();

                        let source = SamplesBuffer::new(channels, sample_rate, samples_pcm);
                        sink.append(source);
                    }

                    if cancel_signal.load(Ordering::Relaxed) {
                        sink.stop();
                    } else {
                        sink.sleep_until_end();
                    }
                    *active_sink_clone.lock().unwrap() = None;
                }
            }
        })
    }
}
