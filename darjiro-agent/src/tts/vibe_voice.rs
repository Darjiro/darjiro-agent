use futures_util::StreamExt;
use tokio::sync::mpsc;
use tokio_tungstenite::{connect_async, tungstenite::Message};

pub struct VibeVoiceClient {
    base_ws_url: String,
    voice: String,
}

impl VibeVoiceClient {
    pub fn new(base_ws_url: String, voice: String) -> Self {
        Self { base_ws_url, voice }
    }

    /// Conecta al servidor TTS por WebSocket transmitiendo fragmentos PCM16.
    pub async fn stream_speech(
        &self,
        text: &str,
        cfg: f32,
        audio_chunk_tx: mpsc::Sender<Vec<u8>>,
    ) -> Result<usize, Box<dyn std::error::Error + Send + Sync>> {
        self.stream_speech_with_params(text, &self.voice, "e", cfg, audio_chunk_tx, None).await
    }

    /// Conecta con parámetros dinámicos de voz e idioma
    pub async fn stream_speech_with_params(
        &self,
        text: &str,
        voice: &str,
        lang: &str,
        _cfg: f32,
        audio_chunk_tx: mpsc::Sender<Vec<u8>>,
        ui_event_tx: Option<mpsc::Sender<crate::orchestrator::agent_pipeline::UiEvent>>,
    ) -> Result<usize, Box<dyn std::error::Error + Send + Sync>> {
        let encoded_text = urlencoding::encode(text);
        let encoded_voice = urlencoding::encode(voice);
        let url_str = format!(
            "{}?text={}&voice={}&lang={}",
            self.base_ws_url, encoded_text, encoded_voice, lang
        );

        println!("\n[TTS Client] Conectando WebSocket ({}, lang={}) para: \"{}\"", voice, lang, text);

        let (ws_stream, _) = connect_async(&url_str).await?;
        let (_, mut read) = ws_stream.split();

        let mut chunks_count = 0;
        let mut total_bytes = 0;

        while let Some(msg_result) = read.next().await {
            match msg_result {
                Ok(Message::Binary(pcm_chunk)) => {
                    if chunks_count == 0 {
                        // Cambiar el avatar a Speaking justo cuando llega el primer chunk binario de audio del servidor TTS
                        if let Some(ref ui_tx) = ui_event_tx {
                            let _ = ui_tx.send(crate::orchestrator::agent_pipeline::UiEvent::StateChanged(
                                crate::orchestrator::agent_pipeline::AgentState::Speaking(text.to_string())
                            )).await;
                        }
                    }
                    chunks_count += 1;
                    total_bytes += pcm_chunk.len();
                    if let Err(e) = audio_chunk_tx.send(pcm_chunk.to_vec()).await {
                        println!("[TTS Client] Error enviando chunk al altavoz: {}", e);
                        break;
                    }
                }
                Ok(Message::Close(_)) => break,
                Err(e) => {
                    println!("[TTS Client] Error en WebSocket: {}", e);
                    return Err(Box::new(e));
                }
                _ => {}
            }
        }

        println!("[TTS Client] Finalizado stream de audio: {} chunks, {} bytes en total.", chunks_count, total_bytes);
        Ok(total_bytes)
    }
}
