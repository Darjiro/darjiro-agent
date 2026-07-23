pub mod core;
pub mod globe;
pub mod morph;
pub mod morph_3d;
pub mod orbits;
pub mod presets;
pub mod profiles;
pub mod ribbon;
pub mod rubik;
pub mod wave;

use crate::orchestrator::agent_pipeline::AgentState;
use eframe::egui;
use presets::{resolve_preset, OrbState};

pub fn render_orb(
    painter: &egui::Painter,
    center: egui::Pos2,
    size: f32,
    state: &AgentState,
    time: f32,
) {
    let (orb_state, accent) = match state {
        AgentState::Idle => (OrbState::Composing, egui::Color32::from_rgb(129, 140, 248)),
        AgentState::Listening => (OrbState::Listening, egui::Color32::from_rgb(56, 189, 248)),
        AgentState::Thinking => (OrbState::Working, egui::Color32::from_rgb(168, 85, 247)),
        AgentState::Speaking(_) => (OrbState::Shaping3D, egui::Color32::from_rgb(236, 72, 153)),
        AgentState::Error(_) => (OrbState::Searching, egui::Color32::from_rgb(239, 68, 68)),
    };

    let preset = resolve_preset(orb_state);
    let t_eff = time * preset.speed;

    match preset.mode {
        "orbits" => orbits::draw_orbits(painter, center, size, t_eff, accent, &preset.opts),
        "globe" => globe::draw_globe(painter, center, size, t_eff, accent, &preset.opts),
        "rubik" => rubik::draw_rubik(painter, center, size, t_eff, accent, &preset.opts),
        "wave" => wave::draw_wave(painter, center, size, t_eff, accent, &preset.opts),
        "ribbon" => ribbon::draw_ribbon(painter, center, size, t_eff, accent, &preset.opts),
        "morph" => morph::draw_morph(painter, center, size, t_eff, accent, &preset.opts),
        "morph_3d" => morph_3d::draw_morph_3d(painter, center, size, t_eff, accent, &preset.opts),
        _ => orbits::draw_orbits(painter, center, size, t_eff, accent, &preset.opts),
    }
}
