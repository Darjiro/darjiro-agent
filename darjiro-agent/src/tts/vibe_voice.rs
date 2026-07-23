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
        self.stream_speech_with_params(text, &self.voice, "e", cfg, audio_chunk_tx).await
    }

    /// Conecta con parámetros dinámicos de voz e idioma
    pub async fn stream_speech_with_params(
        &self,
        text: &str,
        voice: &str,
        lang: &str,
        _cfg: f32,
        audio_chunk_tx: mpsc::Sender<Vec<u8>>,
    ) -> Result<usize, Box<dyn std::error::Error + Send + Sync>> {
        let encoded_text = urlencoding::encode(text);
        let url_str = format!(
            "{}?text={}&voice={}&lang={}",
            self.base_ws_url, encoded_text, voice, lang
        );

        println!("\n[TTS Client] Conectando WebSocket ({}, lang={}) para: \"{}\"", voice, lang, text);

        let (ws_stream, _) = connect_async(&url_str).await?;
        let (_, mut read) = ws_stream.split();

        let mut chunks_count = 0;
        let mut total_bytes = 0;

        while let Some(msg_result) = read.next().await {
            match msg_result {
                Ok(Message::Binary(pcm_chunk)) => {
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
