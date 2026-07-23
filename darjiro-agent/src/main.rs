pub mod app;
pub mod audio;
pub mod brain;
pub mod config;
pub mod orchestrator;
pub mod scheduler;
pub mod tts;
pub mod ui;
pub mod utils;

use app::AgentApp;
use config::Config;

#[tokio::main]
async fn main() -> eframe::Result<()> {
    // Cargar variables de entorno desde .env o defaults
    let config = Config::load();
    println!("[CONFIG] Ollama URL: {}", config.ollama_url);
    println!("[CONFIG] STT URL: {}", config.stt_url);
    println!("[CONFIG] TTS WS URL: {}", config.tts_ws_url);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 480.0])
            .with_resizable(false),
        ..Default::default()
    };

    eframe::run_native(
        "Darjiro Habit Agent",
        options,
        Box::new(move |_cc| Ok(Box::new(AgentApp::new(config)))),
    )
}
