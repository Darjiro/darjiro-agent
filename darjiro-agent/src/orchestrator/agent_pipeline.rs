use crate::audio::capture::AudioRecorder;
use crate::audio::player::AudioPlayer;
use crate::audio::stt::SherpaSttClient;
use crate::brain::ollama_client::OllamaClient;
use crate::config::Config;
use crate::tts::vibe_voice::VibeVoiceClient;
use crate::utils::text_processor::TwoPhaseTextSplitter;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::sync::mpsc;

#[derive(Debug, Clone, PartialEq)]
pub enum AgentState {
    Idle,
    Listening,
    Thinking,
    Speaking(String),
    Error(String),
}

pub enum UiEvent {
    StateChanged(AgentState),
    TextRecognized(String),
    ResponseReceived(String),
    AudioPlaybackFinished,
    ErrorOccurred(String),
}

pub struct AgentPipeline {
    recorder: Arc<AudioRecorder>,
    stt_client: Arc<SherpaSttClient>,
    ollama_client: Arc<OllamaClient>,
    vibe_voice_client: Arc<VibeVoiceClient>,
    audio_player: Arc<AudioPlayer>,
    cancel_signal: Arc<AtomicBool>,
}

impl AgentPipeline {
    pub fn new(config: &Config) -> Self {
        Self {
            recorder: Arc::new(AudioRecorder::new()),
            stt_client: Arc::new(SherpaSttClient::new(config.stt_url.clone())),
            ollama_client: Arc::new(OllamaClient::new(
                config.ollama_url.clone(),
                config.ollama_model.clone(),
                config.mac_mini_ip.clone(),
            )),
            vibe_voice_client: Arc::new(VibeVoiceClient::new(
                config.tts_ws_url.clone(),
                config.tts_voice.clone(),
            )),
            audio_player: Arc::new(AudioPlayer::new()),
            cancel_signal: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn cancel(&self) {
        self.cancel_signal.store(true, Ordering::Relaxed);
        self.audio_player.stop();
    }

    pub fn run_voice_interaction(&self, tx: mpsc::Sender<UiEvent>) {
        self.cancel_signal.store(false, Ordering::Relaxed);
        self.audio_player.stop();

        let recorder = Arc::clone(&self.recorder);
        let stt = Arc::clone(&self.stt_client);
        let ollama = Arc::clone(&self.ollama_client);
        let vibe_voice = Arc::clone(&self.vibe_voice_client);
        let audio_player = Arc::clone(&self.audio_player);
        let cancel_signal = Arc::clone(&self.cancel_signal);

        let _ = tx.try_send(UiEvent::StateChanged(AgentState::Listening));

        tokio::spawn(async move {
            println!("\n[FLOW LOG 1] Grabando micrófono (VAD automático: 0.8s de silencio)...");
            let samples = tokio::task::spawn_blocking(move || {
                let stream = match recorder.start_recording() {
                    Ok(s) => s,
                    Err(_) => return Vec::new(),
                };

                recorder.wait_for_speech_end(
                    std::time::Duration::from_millis(800),
                    std::time::Duration::from_secs(15),
                );

                std::thread::sleep(std::time::Duration::from_millis(300));
                let s = recorder.stop_recording();
                drop(stream);
                s
            })
            .await
            .unwrap_or_default();

            if cancel_signal.load(Ordering::Relaxed) || samples.is_empty() {
                let _ = tx.send(UiEvent::StateChanged(AgentState::Idle)).await;
                return;
            }

            println!("[FLOW LOG 2] Transcribiendo...");
            let _ = tx.send(UiEvent::StateChanged(AgentState::Thinking)).await;
            let prompt = match stt.transcribe(&samples).await {
                Ok(text) => text,
                Err(e) => {
                    let _ = tx.send(UiEvent::ErrorOccurred(e.to_string())).await;
                    return;
                }
            };

            if cancel_signal.load(Ordering::Relaxed) || prompt.is_empty() {
                let _ = tx.send(UiEvent::StateChanged(AgentState::Idle)).await;
                return;
            }

            println!("[FLOW LOG 3] Pregunta: \"{}\"", prompt);
            let _ = tx.send(UiEvent::TextRecognized(prompt.clone())).await;

            let system_prompt = "Eres Darjiro, un asistente personal amigable para el hogar. Responde de forma clara y conversacional en español sin usar listas, viñetas, emojis ni formato markdown.";

            let (sentence_tx, mut sentence_rx) = mpsc::channel::<String>(50);
            let (pcm_tx, pcm_rx) = mpsc::channel::<Vec<u8>>(500);

            // Iniciar reproductor de audio desacoplado
            let speaker_handle = audio_player.spawn_playback_thread(pcm_rx, Arc::clone(&cancel_signal));

            // Tarea de TTS hacia VibeVoice
            let vibe_voice_clone = Arc::clone(&vibe_voice);
            let pcm_tx_clone = pcm_tx.clone();
            let cancel_signal_tts = Arc::clone(&cancel_signal);
            let tts_task = tokio::spawn(async move {
                while let Some(block) = sentence_rx.recv().await {
                    if cancel_signal_tts.load(Ordering::Relaxed) {
                        break;
                    }
                    let _ = vibe_voice_clone.stream_speech(&block, 1.5, pcm_tx_clone.clone()).await;
                }
                drop(pcm_tx_clone);
            });

            // Tarea de Splitter de 2 Fases
            let (token_tx, mut token_rx) = mpsc::channel::<Option<String>>(200);
            let cancel_signal_splitter = Arc::clone(&cancel_signal);
            let splitter_task = tokio::spawn(async move {
                let mut splitter = TwoPhaseTextSplitter::new(sentence_tx);
                while let Some(maybe_token) = token_rx.recv().await {
                    if cancel_signal_splitter.load(Ordering::Relaxed) {
                        break;
                    }
                    match maybe_token {
                        Some(token) => splitter.push_token(&token).await,
                        None => {
                            splitter.finish().await;
                            break;
                        }
                    }
                }
            });

            let _ = tx.send(UiEvent::StateChanged(AgentState::Speaking("Hablando...".to_string()))).await;

            // Stream de Ollama
            let token_tx_clone = token_tx.clone();
            let response_text = match ollama
                .stream_tokens(&prompt, Some(system_prompt), move |token| {
                    let _ = token_tx_clone.try_send(Some(token.to_string()));
                })
                .await
            {
                Ok(t) => t,
                Err(e) => {
                    let _ = tx.send(UiEvent::ErrorOccurred(e.to_string())).await;
                    return;
                }
            };

            let _ = token_tx.send(None).await;
            let _ = splitter_task.await;
            let _ = tts_task.await;
            drop(pcm_tx);

            // Esperar a que termine la reproducción de audio
            let _ = tokio::task::spawn_blocking(move || speaker_handle.join()).await;

            if !cancel_signal.load(Ordering::Relaxed) {
                println!("[FLOW COMPLETE] Volviendo la interfaz a IDLE automáticamente!");
                let _ = tx.send(UiEvent::ResponseReceived(response_text)).await;
                let _ = tx.send(UiEvent::AudioPlaybackFinished).await;
            }
        });
    }
}
