use darjiro_agent::ui::avatar::enginev2::presets::OrbState;
use darjiro_agent::ui::avatar::enginev2::system::AvatarSystemV2;
use darjiro_agent::ui::theme::Theme;
use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([640.0, 520.0])
            .with_resizable(true),
        ..Default::default()
    };

    eframe::run_native(
        "Preview Particle Morphing & Voice Ribbon (V2) - Darjiro Agent",
        options,
        Box::new(|_cc| Ok(Box::new(AvatarPreviewAppV2::new()))),
    )
}

struct AvatarPreviewAppV2 {
    system: AvatarSystemV2,
    start_time: std::time::Instant,
    simulated_audio: f32,
    auto_pulse: bool,
}

impl AvatarPreviewAppV2 {
    fn new() -> Self {
        Self {
            system: AvatarSystemV2::new(OrbState::PulseCore),
            start_time: std::time::Instant::now(),
            simulated_audio: 0.7,
            auto_pulse: true,
        }
    }
}

impl eframe::App for AvatarPreviewAppV2 {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        Theme::apply(&ctx);
        ctx.request_repaint();

        let elapsed_seconds = self.start_time.elapsed().as_secs_f64();

        let frame = egui::Frame::new()
            .fill(Theme::bg_color())
            .inner_margin(egui::Margin::same(12));

        egui::CentralPanel::default().frame(frame).show(ui, |ui| {
            ui.add_space(8.0);

            // Controles de Selección de Estado
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("Seleccionar Estado:").strong().size(14.0));

                let active_target = self.system.target_state.unwrap_or(self.system.current_state);

                if ui.selectable_label(active_target == OrbState::PulseCore, "🎗️ Speaking (Voice Ribbon)").clicked() {
                    self.system.set_state(OrbState::PulseCore);
                }
                if ui.selectable_label(active_target == OrbState::Composing, "Composing").clicked() {
                    self.system.set_state(OrbState::Composing);
                }
                if ui.selectable_label(active_target == OrbState::Listening, "Listening").clicked() {
                    self.system.set_state(OrbState::Listening);
                }
                if ui.selectable_label(active_target == OrbState::Working, "Working").clicked() {
                    self.system.set_state(OrbState::Working);
                }
                if ui.selectable_label(active_target == OrbState::Searching, "Searching").clicked() {
                    self.system.set_state(OrbState::Searching);
                }
                if ui.selectable_label(active_target == OrbState::Solving, "Solving").clicked() {
                    self.system.set_state(OrbState::Solving);
                }
                if ui.selectable_label(active_target == OrbState::Shaping, "Shaping 2D").clicked() {
                    self.system.set_state(OrbState::Shaping);
                }
            });

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.auto_pulse, "Modulación Automática de Voz (Simulador)");
                if !self.auto_pulse {
                    ui.label("Nivel de Voz:");
                    ui.add(egui::Slider::new(&mut self.simulated_audio, 0.0..=1.0).text("audio"));
                }
            });

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label("Duración de Transición (s):");
                ui.add(egui::Slider::new(&mut self.system.transition_duration, 0.1..=3.0).text("segundos"));

                if let Some(target) = self.system.target_state {
                    ui.label(
                        egui::RichText::new(format!(
                            " Morphing a {:?}... ({:.0}%)",
                            target,
                            self.system.transition_progress * 100.0
                        ))
                        .color(egui::Color32::from_rgb(236, 72, 153)),
                    );
                } else {
                    ui.label(
                        egui::RichText::new(format!(" Estado Estable ({:?})", self.system.current_state))
                            .color(egui::Color32::from_rgb(34, 197, 94)),
                    );
                }
            });

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(10.0);

            // Renderizado V2 con Partículas e Interpolación en Tiempo Real
            let avatar_size = 260.0;
            let left_padding = ((ui.available_width() - avatar_size) / 2.0).max(0.0);

            ui.horizontal(|ui| {
                if left_padding > 0.0 {
                    ui.add_space(left_padding);
                }
                ui.vertical(|ui| {
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(avatar_size, avatar_size), egui::Sense::hover());
                    let painter = ui.painter_at(rect);
                    let time = elapsed_seconds as f32;

                    let effective_audio = if self.auto_pulse {
                        ((time * 3.5).sin() * 0.5 + 0.5) * ((time * 1.8).cos().abs())
                    } else {
                        self.simulated_audio
                    };

                    let active_orb = self.system.target_state.unwrap_or(self.system.current_state);
                    let accent = match active_orb {
                        OrbState::Composing => egui::Color32::from_rgb(129, 140, 248),
                        OrbState::Listening => egui::Color32::from_rgb(56, 189, 248),
                        OrbState::Working => egui::Color32::from_rgb(168, 85, 247),
                        OrbState::Searching => egui::Color32::from_rgb(34, 197, 94),
                        OrbState::Solving => egui::Color32::from_rgb(234, 179, 8),
                        OrbState::Shaping => egui::Color32::from_rgb(244, 114, 182),
                        OrbState::PulseCore => egui::Color32::from_rgb(236, 72, 153),
                    };

                    self.system.update_and_draw_with_audio(&painter, rect.center(), avatar_size, time, accent, effective_audio);
                });
            });
        });
    }
}
