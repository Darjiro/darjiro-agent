use crate::audio::capture::AudioRecorder;
use crate::audio::player::AudioPlayer;
use crate::audio::stt::SherpaSttClient;
use crate::brain::ollama_client::OllamaClient;
use crate::config::{AppSettings, Config};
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
                config.settings.tts_voice.clone(),
            )),
            audio_player: Arc::new(AudioPlayer::new()),
            cancel_signal: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn cancel(&self) {
        println!("[PIPELINE LOG] Cancelación solicitada por el usuario.");
        self.cancel_signal.store(true, Ordering::Relaxed);
        self.audio_player.stop();
    }

    pub fn run_voice_interaction(&self, tx: mpsc::Sender<UiEvent>) {
        let default_settings = AppSettings::load();
        self.run_voice_interaction_with_settings(&default_settings, tx);
    }

    pub fn run_voice_interaction_with_settings(&self, settings: &AppSettings, tx: mpsc::Sender<UiEvent>) {
        self.cancel_signal.store(false, Ordering::Relaxed);
        self.audio_player.stop();

        let recorder = Arc::clone(&self.recorder);
        let stt = Arc::clone(&self.stt_client);
        let ollama = Arc::clone(&self.ollama_client);
        let vibe_voice = Arc::clone(&self.vibe_voice_client);
        let audio_player = Arc::clone(&self.audio_player);
        let cancel_signal = Arc::clone(&self.cancel_signal);

        let voice = settings.tts_voice.clone();
        let lang = settings.tts_lang.clone();
        let think = settings.think;

        let _ = tx.try_send(UiEvent::StateChanged(AgentState::Listening));

        tokio::spawn(async move {
            println!("\n[FLOW LOG 1] Grabando micrófono...");
            let samples = tokio::task::spawn_blocking(move || {
                let stream = match recorder.start_recording() {
                    Ok(s) => s,
                    Err(e) => {
                        eprintln!("[FLOW ERROR] No se pudo abrir micrófono: {}", e);
                        return Vec::new();
                    }
                };

                recorder.wait_for_speech_end(
                    std::time::Duration::from_millis(1500),
                    std::time::Duration::from_secs(15),
                );

                std::thread::sleep(std::time::Duration::from_millis(200));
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

            println!("[FLOW LOG 2] Transcribiendo con Sherpa/Whisper STT...");
            let _ = tx.send(UiEvent::StateChanged(AgentState::Thinking)).await;
            let prompt = match stt.transcribe(&samples).await {
                Ok(text) => text,
                Err(e) => {
                    eprintln!("[FLOW ERROR] Error en STT: {}", e);
                    let _ = tx.send(UiEvent::ErrorOccurred(e.to_string())).await;
                    return;
                }
            };

            if cancel_signal.load(Ordering::Relaxed) || prompt.is_empty() {
                println!("[FLOW LOG] Transcripción vacía o cancelada.");
                let _ = tx.send(UiEvent::StateChanged(AgentState::Idle)).await;
                return;
            }

            println!("[FLOW LOG 3] Pregunta reconocida: \"{}\"", prompt);
            let _ = tx.send(UiEvent::TextRecognized(prompt.clone())).await;

            let system_prompt = "Eres Darjiro, un asistente personal amigable para el hogar. Responde SIEMPRE en el MISMO IDIOMA en el que el usuario te habla (si te habla en inglés, responde en inglés; si te habla en español, en español). Responde de forma clara, breve y conversacional sin usar listas, viñetas, emojis ni formato markdown.";

            let (sentence_tx, mut sentence_rx) = mpsc::channel::<String>(50);
            let (pcm_tx, pcm_rx) = mpsc::channel::<Vec<u8>>(500);

            let speaker_handle = audio_player.spawn_playback_thread(pcm_rx, Arc::clone(&cancel_signal));

            let vibe_voice_clone = Arc::clone(&vibe_voice);
            let pcm_tx_clone = pcm_tx.clone();
            let cancel_signal_tts = Arc::clone(&cancel_signal);
            let voice_clone = voice.clone();
            let lang_clone = lang.clone();

            let tts_task = tokio::spawn(async move {
                while let Some(block) = sentence_rx.recv().await {
                    if cancel_signal_tts.load(Ordering::Relaxed) {
                        break;
                    }
                    let _ = vibe_voice_clone
                        .stream_speech_with_params(&block, &voice_clone, &lang_clone, 1.5, pcm_tx_clone.clone())
                        .await;
                }
                drop(pcm_tx_clone);
            });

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

            let token_tx_clone = token_tx.clone();
            let response_text = match ollama
                .stream_tokens_with_think(&prompt, Some(system_prompt), think, move |token| {
                    let _ = token_tx_clone.try_send(Some(token.to_string()));
                })
                .await
            {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("[FLOW ERROR] Error en Ollama LLM: {}", e);
                    let _ = tx.send(UiEvent::ErrorOccurred(e.to_string())).await;
                    return;
                }
            };

            let _ = token_tx.send(None).await;
            let _ = splitter_task.await;
            let _ = tts_task.await;
            drop(pcm_tx);

            let _ = tokio::task::spawn_blocking(move || speaker_handle.join()).await;

            if !cancel_signal.load(Ordering::Relaxed) {
                println!("[FLOW COMPLETE] ¡Respuesta completada! Volviendo a Idle.");
                let _ = tx.send(UiEvent::ResponseReceived(response_text)).await;
                let _ = tx.send(UiEvent::AudioPlaybackFinished).await;
            }
        });
    }

    pub fn preview_voice(&self, settings: &AppSettings, tx: mpsc::Sender<UiEvent>) {
        self.cancel_signal.store(false, Ordering::Relaxed);
        self.audio_player.stop();

        let vibe_voice = Arc::clone(&self.vibe_voice_client);
        let audio_player = Arc::clone(&self.audio_player);
        let cancel_signal = Arc::clone(&self.cancel_signal);

        let voice = settings.tts_voice.clone();
        let lang = settings.tts_lang.clone();

        let test_phrase = if lang == "e" {
            "Hola, esta es una prueba de la voz seleccionada."
        } else {
            "Hello, this is a test of the selected voice."
        };

        let _ = tx.try_send(UiEvent::StateChanged(AgentState::Speaking("Probando voz...".to_string())));

        tokio::spawn(async move {
            let (pcm_tx, pcm_rx) = mpsc::channel::<Vec<u8>>(500);
            let speaker_handle = audio_player.spawn_playback_thread(pcm_rx, Arc::clone(&cancel_signal));

            let _ = vibe_voice.stream_speech_with_params(test_phrase, &voice, &lang, 1.5, pcm_tx).await;
            let _ = tokio::task::spawn_blocking(move || speaker_handle.join()).await;

            if !cancel_signal.load(Ordering::Relaxed) {
                let _ = tx.send(UiEvent::AudioPlaybackFinished).await;
            }
        });
    }
}
