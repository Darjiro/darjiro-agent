use eframe::egui;
use crate::app::AgentState;

pub struct AvatarWidget<'a> {
    pub state: &'a AgentState,
}

impl<'a> AvatarWidget<'a> {
    pub fn ui(&self, ui: &mut egui::Ui, time: f64) {
        let (rect, _response) = ui.allocate_exact_size(
            egui::vec2(300.0, 300.0),
            egui::Sense::hover(),
        );

        let painter = ui.painter_at(rect);
        let center = rect.center();

        // 1. Color y escala según el Estado del Agente
        let (base_color, glow_color, scale) = match self.state {
            AgentState::Idle => (
                egui::Color32::from_rgb(0, 180, 216),    // Azul Cian Relajado
                egui::Color32::from_rgba_unmultiplied(0, 180, 216, 40),
                1.0 + (time * 1.5).sin() as f32 * 0.05, // Respiración sutil
            ),
            AgentState::Listening => (
                egui::Color32::from_rgb(144, 224, 239),  // Azul Brillante Alerta
                egui::Color32::from_rgba_unmultiplied(144, 224, 239, 80),
                1.15 + (time * 4.0).sin() as f32 * 0.08, // Expansión activa
            ),
            AgentState::Thinking => (
                egui::Color32::from_rgb(114, 9, 183),    // Púrpura/Violeta Pensando
                egui::Color32::from_rgba_unmultiplied(114, 9, 183, 70),
                1.05 + (time * 6.0).sin() as f32 * 0.1,  // Pulsación rápida
            ),
            AgentState::Speaking(_) => (
                egui::Color32::from_rgb(67, 97, 238),    // Azul Neón Hablando
                egui::Color32::from_rgba_unmultiplied(67, 97, 238, 90),
                1.10 + (time * 8.0).sin() as f32 * 0.12, // Modulación de habla
            ),
            AgentState::Error(_) => (
                egui::Color32::from_rgb(247, 37, 133),   // Magenta/Rojo Error
                egui::Color32::from_rgba_unmultiplied(247, 37, 133, 60),
                1.0,
            ),
        };

        // 2. Dibujar Resplandor/Glow Exterior
        for i in (1..=4).rev() {
            let glow_radius = 80.0 * scale + (i as f32 * 12.0);
            painter.circle_filled(center, glow_radius, glow_color);
        }

        // 3. Dibujar Esfera Central del Avatar
        let core_radius = 70.0 * scale;
        painter.circle_filled(center, core_radius, base_color);

        // 4. Dibujar Ojos / Expresión Minimalista
        let eye_offset_x = 22.0 * scale;
        let eye_offset_y = 8.0;
        let eye_radius = 7.0 * scale;

        let left_eye = center + egui::vec2(-eye_offset_x, -eye_offset_y);
        let right_eye = center + egui::vec2(eye_offset_x, -eye_offset_y);

        // Parpadeo automático cada 4 segundos
        let is_blinking = (time % 4.0) > 3.8 && *self.state == AgentState::Idle;

        if is_blinking {
            // Ojos como líneas horizontales cuando parpadea
            painter.line_segment(
                [left_eye - egui::vec2(6.0, 0.0), left_eye + egui::vec2(6.0, 0.0)],
                egui::Stroke::new(3.0_f32, egui::Color32::WHITE),
            );
            painter.line_segment(
                [right_eye - egui::vec2(6.0, 0.0), right_eye + egui::vec2(6.0, 0.0)],
                egui::Stroke::new(3.0_f32, egui::Color32::WHITE),
            );
        } else {
            // Ojos circulares brillantes
            painter.circle_filled(left_eye, eye_radius, egui::Color32::WHITE);
            painter.circle_filled(right_eye, eye_radius, egui::Color32::WHITE);
        }
    }
}
