use darjiro_agent::ui::avatar::engine::presets::{resolve_preset, OrbState};
use darjiro_agent::ui::theme::Theme;
use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([540.0, 440.0])
            .with_resizable(true),
        ..Default::default()
    };

    eframe::run_native(
        "Preview Thinking Orbs - Darjiro Agent",
        options,
        Box::new(|_cc| Ok(Box::new(AvatarPreviewApp::new()))),
    )
}

struct AvatarPreviewApp {
    selected_orb: OrbState,
    start_time: std::time::Instant,
}

impl AvatarPreviewApp {
    fn new() -> Self {
        Self {
            selected_orb: OrbState::Composing,
            start_time: std::time::Instant::now(),
        }
    }
}

impl eframe::App for AvatarPreviewApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        Theme::apply(ctx);
        ctx.request_repaint();

        let elapsed_seconds = self.start_time.elapsed().as_secs_f64();
        let frame = egui::Frame::default().fill(Theme::bg_color());

        egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
            ui.add_space(8.0);

            // 1. Selector Manual de los Modos
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("Modo Orbe:").strong().size(14.0));

                if ui.selectable_label(self.selected_orb == OrbState::Composing, "Composing (Ribbon)").clicked() {
                    self.selected_orb = OrbState::Composing;
                }
                if ui.selectable_label(self.selected_orb == OrbState::Listening, "Listening (Wave)").clicked() {
                    self.selected_orb = OrbState::Listening;
                }
                if ui.selectable_label(self.selected_orb == OrbState::Working, "Working (Orbits)").clicked() {
                    self.selected_orb = OrbState::Working;
                }
                if ui.selectable_label(self.selected_orb == OrbState::Searching, "Searching (Globe)").clicked() {
                    self.selected_orb = OrbState::Searching;
                }
                if ui.selectable_label(self.selected_orb == OrbState::Solving, "Solving (Rubik)").clicked() {
                    self.selected_orb = OrbState::Solving;
                }
                if ui.selectable_label(self.selected_orb == OrbState::Shaping, "Shaping 2D").clicked() {
                    self.selected_orb = OrbState::Shaping;
                }
                if ui.selectable_label(self.selected_orb == OrbState::Shaping3D, "✨ Shaping 3D ✨").clicked() {
                    self.selected_orb = OrbState::Shaping3D;
                }
            });

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(10.0);

            // 2. Renderizado Central del Orbe 3D
            let avatar_size = 250.0;
            let left_padding = ((ui.available_width() - avatar_size) / 2.0).max(0.0);

            ui.horizontal(|ui| {
                if left_padding > 0.0 {
                    ui.add_space(left_padding);
                }
                ui.vertical(|ui| {
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(avatar_size, avatar_size), egui::Sense::hover());
                    let painter = ui.painter_at(rect);
                    let time = elapsed_seconds as f32;

                    let accent = match self.selected_orb {
                        OrbState::Composing => egui::Color32::from_rgb(129, 140, 248),
                        OrbState::Listening => egui::Color32::from_rgb(56, 189, 248),
                        OrbState::Working => egui::Color32::from_rgb(168, 85, 247),
                        OrbState::Searching => egui::Color32::from_rgb(34, 197, 94),
                        OrbState::Solving => egui::Color32::from_rgb(234, 179, 8),
                        OrbState::Shaping | OrbState::Shaping3D => egui::Color32::from_rgb(236, 72, 153),
                    };

                    let preset = resolve_preset(self.selected_orb);
                    let t_eff = time * preset.speed;

                    match preset.mode {
                        "orbits" => darjiro_agent::ui::avatar::engine::orbits::draw_orbits(&painter, rect.center(), avatar_size, t_eff, accent, &preset.opts),
                        "globe" => darjiro_agent::ui::avatar::engine::globe::draw_globe(&painter, rect.center(), avatar_size, t_eff, accent, &preset.opts),
                        "rubik" => darjiro_agent::ui::avatar::engine::rubik::draw_rubik(&painter, rect.center(), avatar_size, t_eff, accent, &preset.opts),
                        "wave" => darjiro_agent::ui::avatar::engine::wave::draw_wave(&painter, rect.center(), avatar_size, t_eff, accent, &preset.opts),
                        "ribbon" => darjiro_agent::ui::avatar::engine::ribbon::draw_ribbon(&painter, rect.center(), avatar_size, t_eff, accent, &preset.opts),
                        "morph" => darjiro_agent::ui::avatar::engine::morph::draw_morph(&painter, rect.center(), avatar_size, t_eff, accent, &preset.opts),
                        "morph_3d" => darjiro_agent::ui::avatar::engine::morph_3d::draw_morph_3d(&painter, rect.center(), avatar_size, t_eff, accent, &preset.opts),
                        _ => {}
                    }
                });
            });
        });
    }
}
