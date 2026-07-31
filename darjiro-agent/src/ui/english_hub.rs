use crate::utils::habits_store::HabitStore;
use eframe::egui;
use egui_taffy::bg::simple::{TuiBackground, TuiBuilderLogicWithBackground};
use egui_taffy::{tui, TuiBuilderLogic};
use taffy::prelude::{auto, length, percent, AlignContent, AlignItems, FlexDirection, Rect, Size, Style};

pub struct EnglishHubView {
    pub store: HabitStore,
}

impl EnglishHubView {
    pub fn new() -> Self {
        Self {
            store: HabitStore::load(),
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        let streak = self.store.calculate_streak();
        let done_count = self.store.today_done_count();
        let total_tasks = self.store.tasks.len();
        let last_7 = self.store.get_last_7_days();

        let default_style = || Style {
            padding: length(4.0_f32),
            gap: length(4.0_f32),
            flex_grow: 1.0,
            ..Default::default()
        };

        // Layout Flexbox Column Ajustado para 480px Exactos sin Scroll
        tui(ui, ui.id().with("english_hub_flex"))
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
                gap: length(4.0_f32),
                ..default_style()
            })
            .show(|tui| {
                // 1. Encabezado del Hub
                tui.ui(|ui| {
                    ui.horizontal(|ui| {
                        ui.heading(
                            egui::RichText::new("🇬🇧 Tracker Diario de Inglés")
                                .size(18.0)
                                .color(egui::Color32::from_rgb(241, 245, 249)),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new("Raspberry Pi OS Lite")
                                    .size(11.0)
                                    .color(egui::Color32::from_rgb(148, 163, 184)),
                            );
                        });
                    });
                });

                // 2. Tarjetas de Métricas (Flexbox Row de 2 Columnas)
                tui.style(Style {
                    flex_direction: FlexDirection::Row,
                    size: Size {
                        width: percent(1.0_f32),
                        height: auto(),
                    },
                    gap: length(12.0_f32),
                    flex_grow: 1.0,
                    ..default_style()
                })
                .add(|tui| {
                    // Card 1: Racha Actual 🔥
                    tui.style(Style {
                        flex_grow: 1.0,
                        align_items: Some(AlignItems::Center),
                        padding: length(12.0_f32),
                        ..default_style()
                    })
                    .bg_add(
                        TuiBackground::new()
                            .with_background_color(egui::Color32::from_rgb(15, 23, 42))
                            .with_border_color(egui::Color32::from_rgb(30, 41, 59))
                            .with_border_width(1.5_f32)
                            .with_corner_radius(14),
                        |tui| {
                            tui.style(Style {
                                flex_direction: FlexDirection::Column,
                                align_items: Some(AlignItems::Center),
                                flex_grow: 1.0,
                                ..default_style()
                            })
                            .add(|tui| {
                                tui.ui(|ui| {
                                    ui.label(
                                        egui::RichText::new("RACHA ACTUAL")
                                            .size(11.0)
                                            .color(egui::Color32::from_rgb(148, 163, 184)),
                                    );
                                });
                                tui.ui(|ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            egui::RichText::new(format!("{}", streak))
                                                .size(26.0)
                                                .color(egui::Color32::from_rgb(241, 245, 249)),
                                        );
                                        ui.label(
                                            egui::RichText::new("🔥")
                                                .size(20.0)
                                                .color(egui::Color32::from_rgb(249, 115, 22)),
                                        );
                                    });
                                });
                            });
                        },
                    );

                    // Card 2: Progreso Hoy 📊
                    tui.style(Style {
                        flex_grow: 1.0,
                        align_items: Some(AlignItems::Center),
                        padding: length(12.0_f32),
                        ..default_style()
                    })
                    .bg_add(
                        TuiBackground::new()
                            .with_background_color(egui::Color32::from_rgb(15, 23, 42))
                            .with_border_color(egui::Color32::from_rgb(30, 41, 59))
                            .with_border_width(1.5_f32)
                            .with_corner_radius(14),
                        |tui| {
                            tui.style(Style {
                                flex_direction: FlexDirection::Column,
                                align_items: Some(AlignItems::Center),
                                flex_grow: 1.0,
                                ..default_style()
                            })
                            .add(|tui| {
                                tui.ui(|ui| {
                                    ui.label(
                                        egui::RichText::new("PROGRESO DE HOY")
                                            .size(11.0)
                                            .color(egui::Color32::from_rgb(148, 163, 184)),
                                    );
                                });
                                tui.ui(|ui| {
                                    ui.label(
                                        egui::RichText::new(format!("{} / {}", done_count, total_tasks))
                                            .size(26.0)
                                            .color(if done_count == total_tasks {
                                                egui::Color32::from_rgb(34, 197, 94)
                                            } else {
                                                egui::Color32::from_rgb(99, 102, 241)
                                            }),
                                    );
                                });
                            });
                        },
                    );
                });

                // 3. Título Metas
                tui.ui(|ui| {
                    ui.label(
                        egui::RichText::new("METAS DIARIAS:")
                            .size(11.0)
                            .color(egui::Color32::from_rgb(100, 116, 139)),
                    );
                });

                // 4. Lista de Tareas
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
                    let tasks_clone = self.store.tasks.clone();
                    for task in &tasks_clone {
                        let mut is_checked = self.store.is_task_done_today(&task.id);
                        let task_id = task.id.clone();
                        let task_icon = task.icon.clone();
                        let task_label = task.label.clone();

                        tui.style(Style {
                            size: Size {
                                width: percent(1.0_f32),
                                height: auto(),
                            },
                            padding: length(10.0_f32),
                            flex_grow: 1.0,
                            ..default_style()
                        })
                        .bg_add(
                            TuiBackground::new()
                                .with_background_color(if is_checked {
                                    egui::Color32::from_rgb(15, 23, 42)
                                } else {
                                    egui::Color32::from_rgb(30, 41, 59)
                                })
                                .with_border_color(if is_checked {
                                    egui::Color32::from_rgb(34, 197, 94)
                                } else {
                                    egui::Color32::from_rgb(51, 65, 85)
                                })
                                .with_border_width(1.0_f32)
                                .with_corner_radius(10),
                            |tui| {
                                tui.ui(|ui| {
                                    ui.horizontal(|ui| {
                                        if ui.checkbox(&mut is_checked, "").changed() {
                                            // toggle
                                        }
                                        ui.label(egui::RichText::new(&task_icon).size(15.0));
                                        ui.add_space(4.0);
                                        let text_style = if is_checked {
                                            egui::RichText::new(&task_label)
                                                .size(14.0)
                                                .strikethrough()
                                                .color(egui::Color32::from_rgb(100, 116, 139))
                                        } else {
                                            egui::RichText::new(&task_label)
                                                .size(14.0)
                                                .color(egui::Color32::from_rgb(241, 245, 249))
                                        };
                                        ui.label(text_style);
                                    });
                                });
                            },
                        );

                        if is_checked != self.store.is_task_done_today(&task_id) {
                            self.store.toggle_task_today(&task_id);
                        }
                    }
                });

                // 5. Título 7 días
                tui.ui(|ui| {
                    ui.label(
                        egui::RichText::new("PROGRESO ÚLTIMOS 7 DÍAS:")
                            .size(11.0)
                            .color(egui::Color32::from_rgb(100, 116, 139)),
                    );
                });

                // 6. Barras Semanales de 7 Días
                tui.style(Style {
                    flex_direction: FlexDirection::Row,
                    justify_content: Some(AlignContent::SpaceBetween),
                    align_items: Some(AlignItems::Center),
                    size: Size {
                        width: percent(1.0_f32),
                        height: auto(),
                    },
                    margin: Rect {
                        left: length(0.0_f32),
                        right: length(0.0_f32),
                        top: length(0.0_f32),
                        bottom: length(0.0_f32),
                    },
                    padding: length(6.0_f32),
                    flex_grow: 1.0,
                    ..default_style()
                })
                .bg_add(
                    TuiBackground::new()
                        .with_background_color(egui::Color32::from_rgb(15, 23, 42))
                        .with_border_color(egui::Color32::from_rgb(30, 41, 59))
                        .with_border_width(1.5_f32)
                        .with_corner_radius(12),
                    |tui| {
                        for (_k, weekday, count, is_today) in last_7 {
                            let total_t = total_tasks;
                            tui.style(Style {
                                flex_direction: FlexDirection::Column,
                                align_items: Some(AlignItems::Center),
                                flex_grow: 1.0,
                                ..default_style()
                            })
                            .add(|tui| {
                                tui.ui(|ui| {
                                    ui.label(
                                        egui::RichText::new(weekday)
                                            .size(11.0)
                                            .color(if is_today {
                                                egui::Color32::from_rgb(129, 140, 248)
                                            } else {
                                                egui::Color32::from_rgb(100, 116, 139)
                                            }),
                                    );
                                });
                                tui.ui(|ui| {
                                    let (bg, text_color) = if count == 0 {
                                        (
                                            egui::Color32::from_rgb(30, 41, 59),
                                            egui::Color32::from_rgb(148, 163, 184),
                                        )
                                    } else if count == total_t {
                                        (
                                            egui::Color32::from_rgb(22, 101, 52),
                                            egui::Color32::from_rgb(134, 239, 172),
                                        )
                                    } else {
                                        (
                                            egui::Color32::from_rgb(49, 46, 129),
                                            egui::Color32::from_rgb(199, 210, 254),
                                        )
                                    };

                                    let btn = egui::Button::new(
                                        egui::RichText::new(format!("{}", count))
                                            .size(12.0)
                                            .color(text_color),
                                    )
                                    .fill(bg)
                                    .stroke(if is_today {
                                        egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(99, 102, 241))
                                    } else {
                                        egui::Stroke::NONE
                                    })
                                    .corner_radius(16);

                                    ui.add_sized([32.0, 32.0], btn);
                                });
                            });
                        }
                    },
                );
            });
    }
}
