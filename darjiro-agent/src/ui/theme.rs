use eframe::egui;
use crate::app::AgentState;

pub struct Theme;

impl Theme {
    pub fn bg_color() -> egui::Color32 {
        egui::Color32::from_rgb(13, 14, 20) // Dark Mode Profundo estilo Kiosco
    }

    pub fn card_bg_color() -> egui::Color32 {
        egui::Color32::from_rgba_unmultiplied(255, 255, 255, 12) // Glassmorphism
    }

    pub fn text_color() -> egui::Color32 {
        egui::Color32::from_rgb(240, 240, 245)
    }

    pub fn status_text(state: &AgentState) -> &'static str {
        match state {
            AgentState::Idle => "Reposo • Listo para escuchar",
            AgentState::Listening => "🎙️ Escuchando...",
            AgentState::Thinking => "🧠 Pensando con Ollama...",
            AgentState::Speaking(_) => "🔊 Hablando...",
            AgentState::Error(_) => "⚠️ Error de conexión",
        }
    }
}
