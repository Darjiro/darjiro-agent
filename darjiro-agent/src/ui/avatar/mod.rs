pub mod enginev2;


use crate::orchestrator::agent_pipeline::AgentState;
use eframe::egui;
use enginev2::presets::OrbState;
use enginev2::system::AvatarSystemV2;

pub fn agent_state_to_orb_state(state: &AgentState) -> (OrbState, egui::Color32) {
    match state {
        AgentState::Idle => (OrbState::Composing, egui::Color32::from_rgb(129, 140, 248)),
        AgentState::Listening => (OrbState::Listening, egui::Color32::from_rgb(56, 189, 248)),
        AgentState::Thinking => (OrbState::Solving, egui::Color32::from_rgb(168, 85, 247)),
        AgentState::Speaking(_) => (OrbState::PulseCore, egui::Color32::from_rgb(236, 72, 153)),
        AgentState::Error(_) => (OrbState::Searching, egui::Color32::from_rgb(239, 68, 68)),
    }
}

pub struct AvatarWidget<'a> {
    pub state: &'a AgentState,
    pub system: &'a mut AvatarSystemV2,
}

impl<'a> AvatarWidget<'a> {
    pub fn ui(&mut self, ui: &mut egui::Ui, elapsed_seconds: f64) {
        let (target_orb, accent) = agent_state_to_orb_state(self.state);
        self.system.set_state(target_orb);

        let size = 260.0;
        let (rect, _response) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
        let painter = ui.painter_at(rect);

        let center = rect.center();
        let time = elapsed_seconds as f32;

        self.system.update_and_draw(&painter, center, size, time, accent);
    }
}
