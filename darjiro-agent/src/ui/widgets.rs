use eframe::egui;
use crate::app::AgentState;
use crate::ui::theme::Theme;

pub fn draw_info_panel(ui: &mut egui::Ui, state: &AgentState, last_text: &str) {
    ui.vertical(|ui| {
        // 1. Widget de Reloj / Estado superior
        ui.add_space(20.0);
        ui.label(
            egui::RichText::new(Theme::status_text(state))
                .size(18.0)
                .color(Theme::text_color()),
        );

        ui.add_space(15.0);

        // 2. Tarjeta Glassmorphism de diálogo
        egui::Frame::none()
            .fill(Theme::card_bg_color())
            .rounding(12.0)
            .inner_margin(egui::Margin::same(16.0))
            .show(ui, |ui| {
                ui.set_width(400.0);
                ui.set_min_height(160.0);

                ui.label(
                    egui::RichText::new("Darjiro Assistant")
                        .size(14.0)
                        .color(egui::Color32::from_rgb(160, 160, 180)),
                );
                ui.add_space(8.0);

                let text_display = if last_text.is_empty() {
                    "Hola Andy, haz clic en el botón de abajo o habla para interactuar."
                } else {
                    last_text
                };

                ui.label(
                    egui::RichText::new(text_display)
                        .size(16.0)
                        .color(Theme::text_color()),
                );
            });
    });
}
