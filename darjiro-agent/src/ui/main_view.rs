use crate::config::AppSettings;
use crate::orchestrator::agent_pipeline::{AgentPipeline, AgentState, UiEvent};
use crate::ui::avatar::enginev2::system::AvatarSystemV2;
use crate::ui::settings_modal::SettingsModal;
use crate::ui::widgets::{draw_clean_header, draw_info_panel};
use eframe::egui;
use tokio::sync::mpsc;

pub fn draw_main_view(
    ui: &mut egui::Ui,
    state: &AgentState,
    avatar_system: &mut AvatarSystemV2,
    last_speech_text: &str,
    elapsed_seconds: f64,
    settings_modal: &mut SettingsModal,
    settings: &mut AppSettings,
    pipeline: &AgentPipeline,
    tx: &mpsc::Sender<UiEvent>,
) {
    // 1. Barra Superior Integrada: Estado a la izquierda | Botón Micrófono/Detener 🎤/⏹ + Ajustes ⚙ a la derecha
    ui.horizontal(|ui| {
        draw_clean_header(ui, state);

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            // a) Botón de Ajustes ⚙
            settings_modal.draw_gear_button(ui);

            ui.add_space(6.0);

            // b) Botón de Acción Principal 🎤 / ⏹ ubicado en el Header Superior (Máxima visibilidad)
            if *state == AgentState::Idle || matches!(state, AgentState::Error(_)) {
                let mic_button = egui::Button::new(
                    egui::RichText::new("🎤")
                        .size(16.0)
                        .color(egui::Color32::WHITE),
                )
                .fill(egui::Color32::from_rgb(79, 70, 229)) // Indigo #4F46E5
                .rounding(18.0); // Circular 36x36

                if ui.add_sized([36.0, 36.0], mic_button).clicked() {
                    pipeline.run_voice_interaction_with_settings(settings, tx.clone());
                }
            } else {
                let stop_button = egui::Button::new(
                    egui::RichText::new("⏹")
                        .size(16.0)
                        .color(egui::Color32::WHITE),
                )
                .fill(egui::Color32::from_rgb(220, 38, 38)) // Red #DC2626
                .rounding(18.0); // Circular 36x36

                if ui.add_sized([36.0, 36.0], stop_button).clicked() {
                    pipeline.cancel();
                }
            }
        });
    });

    ui.add_space(8.0);
    ui.separator();
    ui.add_space(12.0);

    // 2. Avatar 3D Centralizado
    let avatar_size = 230.0;
    let available_w = ui.available_width();
    let left_pad = ((available_w - avatar_size) / 2.0).max(0.0);

    ui.horizontal(|ui| {
        if left_pad > 0.0 {
            ui.add_space(left_pad);
        }
        ui.vertical(|ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(avatar_size, avatar_size), egui::Sense::hover());
            let painter = ui.painter_at(rect);

            let (target_orb, accent) = crate::ui::avatar::agent_state_to_orb_state(state);
            avatar_system.set_state(target_orb);
            avatar_system.update_and_draw(
                &painter,
                rect.center(),
                avatar_size,
                elapsed_seconds as f32,
                accent,
            );
        });
    });

    ui.add_space(14.0);

    // 3. Tarjeta Glassmorphism de Información de Pantalla Completa
    draw_info_panel(ui, state, last_speech_text);
}
