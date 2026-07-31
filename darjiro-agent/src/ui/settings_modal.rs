use crate::config::AppSettings;
use crate::orchestrator::agent_pipeline::{AgentPipeline, UiEvent};
use eframe::egui;
use tokio::sync::mpsc;

pub struct SettingsModal {
    pub show_modal: bool,
    pub cached_voices: Vec<String>,
    pub last_fetch: Option<std::time::Instant>,
}

impl SettingsModal {
    pub fn new() -> Self {
        Self {
            show_modal: false,
            cached_voices: Vec::new(),
            last_fetch: None,
        }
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

        // Obtener la lista de voces cargadas en memoria al iniciar el programa
        let voices_guard = pipeline.available_voices.try_read();
        let display_voices: Vec<String> = match voices_guard {
            Ok(ref g) if !g.is_empty() => (*g).clone(),
            _ => vec![settings.tts_voice.clone()],
        };

        egui::Window::new("⚙️ Configuración de Darjiro")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .fixed_size([460.0, 340.0])
            .show(ctx, |ui| {
                ui.add_space(10.0);

                // 1. Selector de Voz Dinámico desde el servidor TTS
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("🎙️ Voz TTS:").strong().size(15.0));
                    ui.add_space(10.0);

                    let current_label = settings.tts_voice.as_str();

                    egui::ComboBox::from_id_salt("voice_select")
                        .selected_text(current_label)
                        .show_ui(ui, |ui| {
                            for voice_name in display_voices {
                                if ui.selectable_value(&mut settings.tts_voice, voice_name.clone(), &voice_name).clicked() {
                                    settings.save();
                                }
                            }
                        });
                });

                ui.add_space(12.0);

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
