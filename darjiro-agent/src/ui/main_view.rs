use crate::config::AppSettings;
use crate::orchestrator::agent_pipeline::{AgentPipeline, AgentState, UiEvent};
use crate::ui::avatar::AvatarWidget;
use crate::ui::settings_modal::SettingsModal;
use crate::ui::widgets::draw_info_panel;
use eframe::egui;
use tokio::sync::mpsc;

pub fn draw_main_view(
    ui: &mut egui::Ui,
    state: &AgentState,
    last_speech_text: &str,
    elapsed_seconds: f64,
    settings_modal: &mut SettingsModal,
    settings: &mut AppSettings,
    pipeline: &AgentPipeline,
    tx: &mpsc::Sender<UiEvent>,
) {
    // 1. Barra Superior con botón de Ajustes ⚙️
    ui.horizontal(|ui| {
        ui.add_space(ui.available_width() - 48.0);
        settings_modal.draw_gear_button(ui);
    });

    ui.add_space(5.0);

    // 2. Panel Central: Avatar + Información
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            let avatar = AvatarWidget { state };
            avatar.ui(ui, elapsed_seconds);
        });

        ui.add_space(20.0);
        draw_info_panel(ui, state, last_speech_text);
    });

    // 3. Barra Inferior de Acción
    ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
        ui.add_space(15.0);

        if *state == AgentState::Idle || matches!(state, AgentState::Error(_)) {
            ui.vertical_centered(|ui| {
                if ui
                    .add_sized(
                        [320.0, 48.0],
                        egui::Button::new(
                            egui::RichText::new("Hablar con Darjiro")
                                .size(18.0)
                                .strong()
                                .color(egui::Color32::WHITE),
                        )
                        .fill(egui::Color32::from_rgb(79, 70, 229)) // Blue/Indigo #4F46E5
                        .rounding(12.0),
                    )
                    .clicked()
                {
                    pipeline.run_voice_interaction_with_settings(settings, tx.clone());
                }
            });
        } else {
            ui.vertical_centered(|ui| {
                ui.horizontal(|ui| {
                    let total_width = 320.0;
                    let left_padding = (ui.available_width() - total_width) / 2.0;
                    if left_padding > 0.0 {
                        ui.add_space(left_padding);
                    }

                    let status_text = match state {
                        AgentState::Listening => "Escuchando...",
                        AgentState::Thinking => "Pensando...",
                        AgentState::Speaking(_) => "Hablando...",
                        _ => "",
                    };

                    ui.add_sized(
                        [190.0, 48.0],
                        egui::Button::new(
                            egui::RichText::new(status_text)
                                .size(16.0)
                                .strong()
                                .color(egui::Color32::WHITE),
                        )
                        .fill(egui::Color32::from_rgb(51, 65, 85))
                        .rounding(12.0),
                    );

                    ui.add_space(10.0);

                    if ui
                        .add_sized(
                            [120.0, 48.0],
                            egui::Button::new(
                                egui::RichText::new("Detener")
                                    .size(16.0)
                                    .strong()
                                    .color(egui::Color32::WHITE),
                            )
                            .fill(egui::Color32::from_rgb(220, 38, 38)) // Red #DC2626
                            .rounding(12.0),
                        )
                        .clicked()
                    {
                        pipeline.cancel();
                    }
                });
            });
        }
    });
}
