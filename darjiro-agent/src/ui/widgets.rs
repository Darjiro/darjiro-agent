use crate::app::AgentState;
use crate::ui::theme::Theme;
use eframe::egui;

/// Header limpio: Estado de la aplicación
pub fn draw_clean_header(ui: &mut egui::Ui, state: &AgentState) {
    ui.horizontal(|ui| {
        let (status_color, status_text) = match state {
            AgentState::Idle => (egui::Color32::from_rgb(34, 197, 94), "EN ESPERA"),
            AgentState::Listening => (egui::Color32::from_rgb(56, 189, 248), "ESCUCHANDO..."),
            AgentState::Thinking => (egui::Color32::from_rgb(168, 85, 247), "PROCESANDO..."),
            AgentState::Speaking(_) => (egui::Color32::from_rgb(236, 72, 153), "RESPONDIENDO..."),
            AgentState::Error(_) => (egui::Color32::from_rgb(239, 68, 68), "ERROR"),
        };

        ui.painter().circle_filled(
            ui.cursor().min + egui::vec2(6.0, 10.0),
            4.0,
            status_color,
        );
        ui.add_space(14.0);
        ui.label(
            egui::RichText::new(status_text)
                .size(12.0)
                .strong()
                .monospace()
                .color(status_color),
        );
    });
}

/// Tarjeta Glassmorphism de información de diálogo
pub fn draw_info_panel(ui: &mut egui::Ui, state: &AgentState, last_text: &str) {
    ui.vertical(|ui| {
        egui::Frame::new()
            .fill(egui::Color32::from_rgb(15, 23, 42))
            .corner_radius(14)
            .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(30, 41, 59)))
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_min_height(85.0);

                let header_title = match state {
                    AgentState::Idle => "ASISTENTE DARJIRO",
                    AgentState::Listening => "ESCUCHANDO VOZ",
                    AgentState::Thinking => "PROCESANDO RESPUESTA",
                    AgentState::Speaking(_) => "DARJIRO HABLANDO",
                    AgentState::Error(_) => "ERROR DE SISTEMA",
                };

                ui.label(
                    egui::RichText::new(header_title)
                        .size(11.0)
                        .monospace()
                        .strong()
                        .color(egui::Color32::from_rgb(129, 140, 248)),
                );
                ui.add_space(6.0);

                let text_display = if last_text.is_empty() {
                    match state {
                        AgentState::Idle => "Presiona el botón de micrófono para iniciar.",
                        AgentState::Listening => "Escuchando voz...",
                        AgentState::Thinking => "Generando respuesta...",
                        AgentState::Speaking(_) => "Reproduciendo respuesta...",
                        AgentState::Error(err) => err.as_str(),
                    }
                } else {
                    last_text
                };

                ui.label(
                    egui::RichText::new(text_display)
                        .size(15.0)
                        .color(Theme::text_color()),
                );
            });
    });
}
