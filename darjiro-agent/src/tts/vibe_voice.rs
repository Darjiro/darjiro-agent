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

    /// Conecta a VibeVoice por WebSocket transmitiendo fragmentos PCM16.
    /// Retorna el total de bytes de audio PCM generados para poder calcular la duración exactísima.
    pub async fn stream_speech(
        &self,
        text: &str,
        cfg: f32,
        audio_chunk_tx: mpsc::Sender<Vec<u8>>,
    ) -> Result<usize, Box<dyn std::error::Error + Send + Sync>> {
        let encoded_text = urlencoding::encode(text);
        let url_str = format!(
            "{}?text={}&voice={}&cfg={}",
            self.base_ws_url, encoded_text, self.voice, cfg
        );

        println!("\n[VibeVoice DEBUG] Conectando WebSocket para: \"{}\"", text);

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
                        println!("[VibeVoice DEBUG] Error enviando chunk al altavoz: {}", e);
                        break;
                    }
                }
                Ok(Message::Close(_)) => break,
                Err(e) => {
                    println!("[VibeVoice DEBUG] Error en WebSocket: {}", e);
                    return Err(Box::new(e));
                }
                _ => {}
            }
        }

        println!("[VibeVoice DEBUG] Finalizado stream de audio: {} chunks, {} bytes en total.", chunks_count, total_bytes);
        Ok(total_bytes)
    }
}
