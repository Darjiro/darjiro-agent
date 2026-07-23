use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub ollama_url: String,
    pub ollama_model: String,
    pub mac_mini_ip: String,
    pub stt_url: String,
    pub tts_ws_url: String,
    pub tts_voice: String,
}

impl Config {
    pub fn load() -> Self {
        dotenvy::dotenv().ok(); // Carga .env si existe

        let ollama_url = std::env::var("OLLAMA_URL")
            .unwrap_or_else(|_| "http://localhost:11434".to_string());

        let mac_mini_ip = ollama_url
            .trim_start_matches("http://")
            .trim_start_matches("https://")
            .split(':')
            .next()
            .unwrap_or("127.0.0.1")
            .to_string();

        Self {
            ollama_url,
            ollama_model: std::env::var("OLLAMA_MODEL")
                .unwrap_or_else(|_| "gemma3:4b".to_string()),
            mac_mini_ip,
            stt_url: std::env::var("STT_URL")
                .unwrap_or_else(|_| "http://localhost:8001/transcribe".to_string()),
            tts_ws_url: std::env::var("TTS_WS_URL")
                .unwrap_or_else(|_| "ws://127.0.0.1:8002/stream".to_string()),
            tts_voice: std::env::var("TTS_VOICE")
                .unwrap_or_else(|_| "sp-Spk1_man".to_string()),
        }
    }
}
