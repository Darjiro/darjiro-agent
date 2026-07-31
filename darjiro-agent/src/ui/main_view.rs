use crate::config::AppSettings;
use crate::orchestrator::agent_pipeline::{AgentPipeline, AgentState, UiEvent};
use crate::ui::avatar::enginev2::system::AvatarSystemV2;
use crate::ui::settings_modal::SettingsModal;
use crate::ui::theme::Theme;
use crate::ui::widgets::draw_clean_header;
use eframe::egui;
use egui_taffy::bg::simple::{TuiBackground, TuiBuilderLogicWithBackground};
use egui_taffy::{tui, TuiBuilderLogic};
use taffy::prelude::{auto, length, percent, AlignItems, FlexDirection, Size, Style};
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
    let default_style = || Style {
        padding: length(4.0_f32),
        gap: length(4.0_f32),
        ..Default::default()
    };

    // Layout Taffy Flexbox Column que expande al 100% de la pantalla (ID estático para persistencia entre tabs)
    tui(ui, "main_assistant_flex")
        .reserve_available_space()
        .style(Style {
            flex_direction: FlexDirection::Column,
            align_items: Some(AlignItems::Stretch),
            size: Size {
                width: percent(1.0_f32),
                height: percent(1.0_f32),
            },
            gap: length(6.0_f32),
            padding: length(4.0_f32),
            ..default_style()
        })
        .show(|tui| {
            // 1. BARRA SUPERIOR DE NAVEGACIÓN Y ESTADO
            tui.ui(|ui| {
                ui.horizontal(|ui| {
                    draw_clean_header(ui, state);

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        settings_modal.draw_gear_button(ui);
                        ui.add_space(6.0);

                        if *state == AgentState::Idle || matches!(state, AgentState::Error(_)) {
                            let mic_button = egui::Button::new(
                                egui::RichText::new("🎤")
                                    .size(16.0)
                                    .color(egui::Color32::WHITE),
                            )
                            .fill(egui::Color32::from_rgb(79, 70, 229))
                            .corner_radius(18);

                            if ui.add_sized([36.0, 36.0], mic_button).clicked() {
                                pipeline.run_voice_interaction_with_settings(settings, tx.clone());
                            }
                        } else {
                            let stop_button = egui::Button::new(
                                egui::RichText::new("⏹")
                                    .size(16.0)
                                    .color(egui::Color32::WHITE),
                            )
                            .fill(egui::Color32::from_rgb(220, 38, 38))
                            .corner_radius(18);

                            if ui.add_sized([36.0, 36.0], stop_button).clicked() {
                                pipeline.cancel();
                            }
                        }
                    });
                });
            });

            // 2. AVATAR 3D CENTRALIZADO
            tui.style(Style {
                flex_direction: FlexDirection::Column,
                align_items: Some(AlignItems::Center),
                flex_grow: 1.0,
                size: Size {
                    width: percent(1.0_f32),
                    height: auto(),
                },
                ..default_style()
            })
            .add(|tui| {
                tui.ui(|ui| {
                    let avatar_size = 190.0;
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

            // 3. TARJETA INFERIOR DE DIÁLOGO IMPLEMENTADA CON TuiBackground (Espaciosa, robusta y 100% de ancho)
            tui.style(Style {
                flex_direction: FlexDirection::Column,
                align_items: Some(AlignItems::Stretch),
                size: Size {
                    width: percent(1.0_f32),
                    height: length(120.0_f32), // Altura un poco más grande (120px)
                },
                padding: length(20.0_f32),
                flex_grow: 0.0,
                ..default_style()
            })
            .bg_add(
                TuiBackground::new()
                    .with_background_color(egui::Color32::from_rgb(15, 23, 42))
                    .with_border_color(egui::Color32::from_rgb(30, 41, 59))
                    .with_border_width(1.5_f32)
                    .with_corner_radius(14),
                |tui| {
                    tui.ui(|ui| {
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
                        ui.add_space(4.0);

                        let text_display = if last_speech_text.is_empty() {
                            match state {
                                AgentState::Idle => "Presiona el botón de micrófono para iniciar.",
                                AgentState::Listening => "Escuchando voz...",
                                AgentState::Thinking => "Generando respuesta...",
                                AgentState::Speaking(_) => "Reproduciendo respuesta...",
                                AgentState::Error(err) => err.as_str(),
                            }
                        } else {
                            last_speech_text
                        };

                        ui.label(
                            egui::RichText::new(text_display)
                                .size(15.0)
                                .color(Theme::text_color()),
                        );
                    });
                },
            );
        });
}
