use crate::utils::reminders_store::{CustomReminder, RemindersStore};
use eframe::egui;
use egui_taffy::bg::simple::{TuiBackground, TuiBuilderLogicWithBackground};
use egui_taffy::{tui, TuiBuilderLogic};
use taffy::prelude::{auto, length, percent, AlignItems, FlexDirection, Rect, Size, Style};

pub struct RemindersHubView {
    pub store: RemindersStore,
    pub new_title: String,
    pub new_message: String,
    pub new_interval: u32,
}

impl RemindersHubView {
    pub fn new() -> Self {
        Self {
            store: RemindersStore::load(),
            new_title: String::new(),
            new_message: String::new(),
            new_interval: 60,
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        let default_style = || Style {
            padding: length(4.0_f32),
            gap: length(4.0_f32),
            flex_grow: 1.0,
            ..Default::default()
        };

        tui(ui, "reminders_hub_flex")
            .reserve_available_space()
            .style(Style {
                flex_direction: FlexDirection::Column,
                align_items: Some(AlignItems::Stretch),
                size: Size {
                    width: percent(1.0_f32),
                    height: percent(1.0_f32),
                },
                padding: Rect {
                    left: length(8.0_f32),
                    right: length(8.0_f32),
                    top: length(4.0_f32),
                    bottom: length(8.0_f32),
                },
                gap: length(6.0_f32),
                ..default_style()
            })
            .show(|tui| {
                // 1. Header & Rango de Horas Permitidas
                tui.ui(|ui| {
                    ui.horizontal(|ui| {
                        ui.heading(
                            egui::RichText::new("⏰ Recordatorios & Práctica Proactiva")
                                .size(17.0)
                                .color(egui::Color32::from_rgb(241, 245, 249)),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let is_active = self.store.is_within_allowed_hours();
                            let status_text = if is_active { "🟢 En Horario Diurno" } else { "🌙 Horario Nocturno (Silencio)" };
                            let color = if is_active { egui::Color32::from_rgb(34, 197, 94) } else { egui::Color32::from_rgb(148, 163, 184) };
                            ui.label(egui::RichText::new(status_text).size(11.0).color(color));
                        });
                    });
                });

                // 2. Configuración de Rango Horario (Quiet Hours) + Frases en Inglés
                tui.style(Style {
                    flex_direction: FlexDirection::Column,
                    size: Size {
                        width: percent(1.0_f32),
                        height: auto(),
                    },
                    padding: length(8.0_f32),
                    flex_grow: 0.0,
                    ..default_style()
                })
                .bg_add(
                    TuiBackground::new()
                        .with_background_color(egui::Color32::from_rgb(15, 23, 42))
                        .with_border_color(egui::Color32::from_rgb(30, 41, 59))
                        .with_border_width(1.5_f32)
                        .with_corner_radius(12),
                    |tui| {
                        tui.ui(|ui| {
                            ui.label(
                                egui::RichText::new("⚙️ CONTROL DIURNO Y FRASES DE INGLÉS (VOZ)")
                                    .size(11.0)
                                    .color(egui::Color32::from_rgb(129, 140, 248)),
                            );
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new("Hora Inicio:").size(12.0));
                                if ui.add(egui::DragValue::new(&mut self.store.config.quiet_start_hour).range(0..=23).suffix(":00")).changed() {
                                    self.store.save();
                                }
                                ui.add_space(12.0);
                                ui.label(egui::RichText::new("Hora Fin:").size(12.0));
                                if ui.add(egui::DragValue::new(&mut self.store.config.quiet_end_hour).range(0..=24).suffix(":00")).changed() {
                                    self.store.save();
                                }
                                ui.add_space(16.0);
                                if ui.checkbox(&mut self.store.config.english_phrases_enabled, "Decir Frases en Inglés").changed() {
                                    self.store.save();
                                }
                            });
                        });
                    },
                );

                // 3. Añadir Nuevo Recordatorio Rápido
                tui.style(Style {
                    flex_direction: FlexDirection::Column,
                    size: Size {
                        width: percent(1.0_f32),
                        height: auto(),
                    },
                    padding: length(8.0_f32),
                    flex_grow: 0.0,
                    ..default_style()
                })
                .bg_add(
                    TuiBackground::new()
                        .with_background_color(egui::Color32::from_rgb(15, 23, 42))
                        .with_border_color(egui::Color32::from_rgb(30, 41, 59))
                        .with_border_width(1.5_f32)
                        .with_corner_radius(12),
                    |tui| {
                        tui.ui(|ui| {
                            ui.label(
                                egui::RichText::new("➕ CREAR NUEVO RECORDATORIO")
                                    .size(11.0)
                                    .color(egui::Color32::from_rgb(34, 197, 94)),
                            );
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.add(egui::TextEdit::singleline(&mut self.new_title).hint_text("Título (Ej: Tomar Agua)").desired_width(160.0));
                                ui.add(egui::TextEdit::singleline(&mut self.new_message).hint_text("Mensaje a decir en voz alta").desired_width(260.0));
                                ui.label("Cada:");
                                ui.add(egui::DragValue::new(&mut self.new_interval).range(1..=720).suffix(" min"));

                                if ui.button("Guardar").clicked() && !self.new_title.is_empty() {
                                    self.store.config.reminders.push(CustomReminder {
                                        id: format!("rem_{}", chrono::Local::now().timestamp_millis()),
                                        title: self.new_title.clone(),
                                        message: self.new_message.clone(),
                                        interval_minutes: self.new_interval,
                                        enabled: true,
                                        last_triggered_epoch: 0,
                                    });
                                    self.store.save();
                                    self.new_title.clear();
                                    self.new_message.clear();
                                }
                            });
                        });
                    },
                );

                // 4. Lista de Recordatorios Creados
                tui.ui(|ui| {
                    ui.label(
                        egui::RichText::new("LISTA DE RECORDATORIOS ACTIVOS:")
                            .size(11.0)
                            .color(egui::Color32::from_rgb(100, 116, 139)),
                    );
                });

                tui.style(Style {
                    flex_direction: FlexDirection::Column,
                    size: Size {
                        width: percent(1.0_f32),
                        height: auto(),
                    },
                    gap: length(6.0_f32),
                    flex_grow: 1.0,
                    ..default_style()
                })
                .add(|tui| {
                    let mut changed = false;
                    let mut delete_id: Option<String> = None;

                    for rem in &mut self.store.config.reminders {
                        let id_clone = rem.id.clone();
                        tui.style(Style {
                            size: Size {
                                width: percent(1.0_f32),
                                height: auto(),
                            },
                            padding: length(8.0_f32),
                            ..default_style()
                        })
                        .bg_add(
                            TuiBackground::new()
                                .with_background_color(if rem.enabled {
                                    egui::Color32::from_rgb(15, 23, 42)
                                } else {
                                    egui::Color32::from_rgb(30, 41, 59)
                                })
                                .with_border_color(if rem.enabled {
                                    egui::Color32::from_rgb(99, 102, 241)
                                } else {
                                    egui::Color32::from_rgb(51, 65, 85)
                                })
                                .with_border_width(1.0_f32)
                                .with_corner_radius(10),
                            |tui| {
                                tui.ui(|ui| {
                                    ui.horizontal(|ui| {
                                        if ui.checkbox(&mut rem.enabled, "").changed() {
                                            changed = true;
                                        }
                                        ui.label(egui::RichText::new(&rem.title).strong().size(13.0).color(egui::Color32::from_rgb(241, 245, 249)));
                                        ui.add_space(8.0);
                                        ui.label(egui::RichText::new(format!("\"{}\"", rem.message)).italics().size(12.0).color(egui::Color32::from_rgb(148, 163, 184)));

                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if ui.button("🗑").clicked() {
                                                delete_id = Some(id_clone);
                                            }
                                            ui.label(egui::RichText::new(format!("Cada {} min", rem.interval_minutes)).size(11.0).color(egui::Color32::from_rgb(129, 140, 248)));
                                        });
                                    });
                                });
                            },
                        );
                    }

                    if let Some(del) = delete_id {
                        self.store.config.reminders.retain(|r| r.id != del);
                        changed = true;
                    }

                    if changed {
                        self.store.save();
                    }
                });
            });
    }
}
