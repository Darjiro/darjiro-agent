use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AppSettings {
    pub tts_voice: String,
    pub tts_lang: String,
    pub think: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            tts_voice: "bm_george".to_string(),
            tts_lang: "e".to_string(),
            think: false,
        }
    }
}

impl AppSettings {
    pub fn load() -> Self {
        let path = Path::new("settings.json");
        if path.exists() {
            if let Ok(content) = fs::read_to_string(path) {
                if let Ok(settings) = serde_json::from_str::<AppSettings>(&content) {
                    return settings;
                }
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write("settings.json", json);
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub ollama_url: String,
    pub ollama_model: String,
    pub mac_mini_ip: String,
    pub stt_url: String,
    pub tts_ws_url: String,
    pub settings: AppSettings,
}

impl Config {
    pub fn load() -> Self {
        dotenvy::dotenv().ok();

        let ollama_url = std::env::var("OLLAMA_URL")
            .unwrap_or_else(|_| "http://localhost:11434".to_string());

        let mac_mini_ip = ollama_url
            .trim_start_matches("http://")
            .trim_start_matches("https://")
            .split(':')
            .next()
            .unwrap_or("127.0.0.1")
            .to_string();

        let settings = AppSettings::load();

        Self {
            ollama_url,
            ollama_model: std::env::var("OLLAMA_MODEL")
                .unwrap_or_else(|_| "gemma3:4b".to_string()),
            mac_mini_ip,
            stt_url: std::env::var("STT_URL")
                .unwrap_or_else(|_| "http://localhost:8001/transcribe".to_string()),
            tts_ws_url: std::env::var("TTS_WS_URL")
                .unwrap_or_else(|_| "ws://127.0.0.1:8002/stream".to_string()),
            settings,
        }
    }
}
