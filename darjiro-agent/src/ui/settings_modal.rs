use crate::config::AppSettings;
use crate::orchestrator::agent_pipeline::{AgentPipeline, UiEvent};
use eframe::egui;
use tokio::sync::mpsc;

pub struct SettingsModal {
    pub show_modal: bool,
}

impl SettingsModal {
    pub fn new() -> Self {
        Self { show_modal: false }
    }

    pub fn draw_gear_button(&mut self, ui: &mut egui::Ui) {
        let button = egui::Button::new(egui::RichText::new("⚙").size(16.0).color(egui::Color32::from_rgb(203, 213, 225)))
            .fill(egui::Color32::from_rgb(30, 41, 59))
            .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(51, 65, 85)))
            .rounding(18.0);

        if ui.add_sized([36.0, 36.0], button).clicked() {
            self.show_modal = !self.show_modal;
        }
    }


    pub fn show(
        &mut self,
        ctx: &egui::Context,
        settings: &mut AppSettings,
        pipeline: &AgentPipeline,
        tx: &mpsc::Sender<UiEvent>,
    ) {
        if !self.show_modal {
            return;
        }

        egui::Window::new("⚙️ Configuración de Darjiro")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .fixed_size([440.0, 320.0])
            .show(ctx, |ui| {
                ui.add_space(10.0);

                // 1. Selector de Voz
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("🎙️ Voz TTS:").strong().size(15.0));
                    ui.add_space(10.0);

                    let voices = vec![
                        ("bm_george", "🇬🇧 George (Británico)"),
                        ("am_adam", "🇺🇸 Adam (Americano)"),
                        ("em_alex", "🇪🇸 Alex (Español)"),
                        ("af_sky", "🇺🇸 Sky (Femenino)"),
                        ("jarvis", "🤖 Jarvis (Blend 50/50)"),
                        ("ef_dora", "🇪🇸 Dora (Español)"),
                        ("em_santa", "🇪🇸 Santa (Grave)"),
                    ];

                    let current_label = voices
                        .iter()
                        .find(|(k, _)| k == &settings.tts_voice)
                        .map(|(_, v)| *v)
                        .unwrap_or(&settings.tts_voice);

                    egui::ComboBox::from_id_salt("voice_select")
                        .selected_text(current_label)
                        .show_ui(ui, |ui| {
                            for (key, label) in voices {
                                if ui.selectable_value(&mut settings.tts_voice, key.to_string(), label).clicked() {
                                    settings.save();
                                }
                            }
                        });
                });

                ui.add_space(12.0);

                // 2. Selector de Idioma Fonético
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("🌐 Fonética:").strong().size(15.0));
                    ui.add_space(10.0);

                    if ui.selectable_label(settings.tts_lang == "e", "🇪🇸 Español").clicked() {
                        settings.tts_lang = "e".to_string();
                        settings.save();
                    }
                    if ui.selectable_label(settings.tts_lang == "a", "🇺🇸 Inglés US").clicked() {
                        settings.tts_lang = "a".to_string();
                        settings.save();
                    }
                    if ui.selectable_label(settings.tts_lang == "b", "🇬🇧 Inglés UK").clicked() {
                        settings.tts_lang = "b".to_string();
                        settings.save();
                    }
                });

                ui.add_space(12.0);

                // 3. Switch de Modo Razonamiento (Think Mode)
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("🧠 Modo Think (Qwen):").strong().size(15.0));
                    ui.add_space(10.0);

                    let think_label = if settings.think { "Activado (Lento)" } else { "Desactivado (Rápido)" };
                    if ui.checkbox(&mut settings.think, think_label).changed() {
                        settings.save();
                    }
                });

                ui.add_space(20.0);
                ui.separator();
                ui.add_space(10.0);

                // 4. Botones de Acción
                ui.horizontal(|ui| {
                    if ui
                        .add_sized(
                            [180.0, 38.0],
                            egui::Button::new(
                                egui::RichText::new("▶️ Probar Voz")
                                    .size(15.0)
                                    .color(egui::Color32::WHITE),
                            )
                            .fill(egui::Color32::from_rgb(67, 97, 238)),
                        )
                        .clicked()
                    {
                        pipeline.preview_voice(settings, tx.clone());
                    }

                    ui.add_space(15.0);

                    if ui
                        .add_sized(
                            [180.0, 38.0],
                            egui::Button::new(
                                egui::RichText::new("✓ Guardar y Cerrar")
                                    .size(15.0)
                                    .color(egui::Color32::WHITE),
                            )
                            .fill(egui::Color32::from_rgb(40, 167, 69)),
                        )
                        .clicked()
                    {
                        settings.save();
                        self.show_modal = false;
                    }
                });
            });
    }
}
