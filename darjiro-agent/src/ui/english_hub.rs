use crate::utils::habits_store::HabitStore;
use eframe::egui;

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

        ui.vertical(|ui| {
            ui.add_space(4.0);

            // 1. Encabezado del Hub
            ui.heading(
                egui::RichText::new("🇬🇧 Tracker Diario de Inglés")
                    .size(18.0)
                    .color(egui::Color32::from_rgb(241, 245, 249)),
            );

            ui.add_space(10.0);

            // 2. Tarjetas de Métricas (Fila de 2 columnas de ancho completo)
            ui.columns(2, |cols| {
                // Card 1: Racha Actual 🔥
                cols[0].group(|ui| {
                    ui.set_min_height(60.0);
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new("Racha actual")
                                .size(11.0)
                                .color(egui::Color32::from_rgb(148, 163, 184)),
                        );
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!("{}", streak))
                                    .size(22.0)
                                    .color(egui::Color32::from_rgb(241, 245, 249)),
                            );
                            ui.label(
                                egui::RichText::new("🔥")
                                    .size(18.0)
                                    .color(egui::Color32::from_rgb(249, 115, 22)),
                            );
                        });
                    });
                });

                // Card 2: Progreso Hoy 📊
                cols[1].group(|ui| {
                    ui.set_min_height(60.0);
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new("Progreso de Hoy")
                                .size(11.0)
                                .color(egui::Color32::from_rgb(148, 163, 184)),
                        );
                        ui.label(
                            egui::RichText::new(format!("{} / {}", done_count, total_tasks))
                                .size(22.0)
                                .color(if done_count == total_tasks {
                                    egui::Color32::from_rgb(34, 197, 94)
                                } else {
                                    egui::Color32::from_rgb(99, 102, 241)
                                }),
                        );
                    });
                });
            });

            ui.add_space(12.0);
            ui.separator();
            ui.add_space(10.0);

            // 3. Tareas Diarias (Checkboxes)
            ui.label(
                egui::RichText::new("METAS DIARIAS:")
                    .size(12.0)
                    .color(egui::Color32::from_rgb(203, 213, 225)),
            );
            ui.add_space(6.0);

            let tasks_clone = self.store.tasks.clone();
            for task in &tasks_clone {
                let mut is_checked = self.store.is_task_done_today(&task.id);

                ui.horizontal(|ui| {
                    ui.add_space(4.0);
                    if ui.checkbox(&mut is_checked, "").changed() {
                        self.store.toggle_task_today(&task.id);
                    }

                    ui.label(egui::RichText::new(&task.icon).size(15.0));
                    ui.add_space(6.0);

                    let label_text = if is_checked {
                        egui::RichText::new(&task.label)
                            .size(14.0)
                            .strikethrough()
                            .color(egui::Color32::from_rgb(100, 116, 139))
                    } else {
                        egui::RichText::new(&task.label)
                            .size(14.0)
                            .color(egui::Color32::from_rgb(226, 232, 240))
                    };

                    ui.label(label_text);
                });

                ui.add_space(6.0);
            }

            ui.add_space(12.0);
            ui.separator();
            ui.add_space(10.0);

            // 4. Progreso Semanal (7 días)
            ui.label(
                egui::RichText::new("PROGRESO ÚLTIMOS 7 DÍAS:")
                    .size(12.0)
                    .color(egui::Color32::from_rgb(203, 213, 225)),
            );
            ui.add_space(8.0);

            ui.horizontal(|ui| {
                let available_w = ui.available_width();
                let col_w = (available_w - 40.0) / 7.0;

                for (_k, weekday, count, is_today) in last_7 {
                    ui.vertical(|ui| {
                        ui.set_width(col_w);

                        ui.label(
                            egui::RichText::new(weekday)
                                .size(11.0)
                                .color(if is_today {
                                    egui::Color32::from_rgb(129, 140, 248)
                                } else {
                                    egui::Color32::from_rgb(100, 116, 139)
                                }),
                        );
                        ui.add_space(4.0);

                        let (bg, text_color) = if count == 0 {
                            (
                                egui::Color32::from_rgb(30, 41, 59),
                                egui::Color32::from_rgb(148, 163, 184),
                            )
                        } else if count == total_tasks {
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
                        .rounding(16.0);

                        ui.add_sized([32.0, 32.0], btn);
                    });
                }
            });
        });
    }
}
