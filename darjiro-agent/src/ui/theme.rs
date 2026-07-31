use crate::orchestrator::agent_pipeline::AgentState;
use eframe::egui;

pub struct Theme;

impl Theme {
    pub fn apply(ctx: &egui::Context) {
        let mut visuals = egui::Visuals::dark();

        // 1. Fondo principal y paneles
        visuals.panel_fill = egui::Color32::from_rgb(11, 15, 25); // Dark Slate #0B0F19
        visuals.window_fill = egui::Color32::from_rgb(15, 23, 42); // Window Fill #0F172A

        // 2. Bordes redondeados globales
        visuals.window_corner_radius = egui::CornerRadius::same(16);
        visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(12);
        visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(12);
        visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(12);
        visuals.widgets.active.corner_radius = egui::CornerRadius::same(12);

        // 3. Colores de widgets e interacción
        visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(30, 41, 59);
        visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(51, 65, 85);
        visuals.widgets.active.bg_fill = egui::Color32::from_rgb(79, 70, 229);

        // 4. Bordes finos
        visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(51, 65, 85));
        visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(71, 85, 105));
        visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(99, 102, 241));

        ctx.set_visuals(visuals);
    }

    pub fn bg_color() -> egui::Color32 {
        egui::Color32::from_rgb(11, 15, 25)
    }

    pub fn card_bg_color() -> egui::Color32 {
        egui::Color32::from_rgb(15, 23, 42)
    }

    pub fn text_color() -> egui::Color32 {
        egui::Color32::from_rgb(241, 245, 249)
    }

    pub fn status_text(state: &AgentState) -> &'static str {
        match state {
            AgentState::Idle => "En Espera • Toca para hablar",
            AgentState::Listening => "Escuchando voz...",
            AgentState::Thinking => "Procesando respuesta...",
            AgentState::Speaking(_) => "Respondiendo...",
            AgentState::Error(_) => "Error en la conexión",
        }
    }
}
