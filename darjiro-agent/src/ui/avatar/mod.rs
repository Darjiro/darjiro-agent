pub mod engine;

use crate::orchestrator::agent_pipeline::AgentState;
use eframe::egui;

pub struct AvatarWidget<'a> {
    pub state: &'a AgentState,
}

impl<'a> AvatarWidget<'a> {
    pub fn ui(&self, ui: &mut egui::Ui, elapsed_seconds: f64) {
        let size = 260.0;
        let (rect, _response) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
        let painter = ui.painter_at(rect);

        let center = rect.center();
        let time = elapsed_seconds as f32;

        // Renderizar el orbe 3D usando el motor modular según el estado del agente
        engine::render_orb(&painter, center, size, self.state, time);
    }
}
