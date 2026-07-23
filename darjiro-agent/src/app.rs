use crate::config::Config;
pub use crate::orchestrator::agent_pipeline::{AgentPipeline, AgentState, UiEvent};
use crate::ui::avatar::AvatarWidget;
use crate::ui::theme::Theme;
use crate::ui::widgets::draw_info_panel;
use eframe::egui;
use std::sync::Arc;
use tokio::sync::mpsc;

pub struct AgentApp {
    pub state: AgentState,
    pub config: Config,
    pub last_speech_text: String,
    pub start_time: std::time::Instant,

    pipeline: Arc<AgentPipeline>,
    ui_event_rx: mpsc::Receiver<UiEvent>,
    ui_event_tx: mpsc::Sender<UiEvent>,
}

impl AgentApp {
    pub fn new(config: Config) -> Self {
        let (ui_event_tx, ui_event_rx) = mpsc::channel(100);
        let pipeline = Arc::new(AgentPipeline::new(&config));

        Self {
            state: AgentState::Idle,
            config,
            last_speech_text: String::new(),
            start_time: std::time::Instant::now(),
            pipeline,
            ui_event_rx,
            ui_event_tx,
        }
    }

    fn start_voice_interaction(&mut self) {
        self.pipeline.run_voice_interaction(self.ui_event_tx.clone());
    }
}

impl eframe::App for AgentApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint();

        while let Ok(event) = self.ui_event_rx.try_recv() {
            match event {
                UiEvent::StateChanged(new_state) => self.state = new_state,
                UiEvent::TextRecognized(text) => self.last_speech_text = format!("Tú: \"{}\"", text),
                UiEvent::ResponseReceived(text) => self.last_speech_text = format!("Darjiro: \"{}\"", text),
                UiEvent::AudioPlaybackFinished => self.state = AgentState::Idle,
                UiEvent::ErrorOccurred(err) => self.state = AgentState::Error(err),
            }
        }

        let elapsed_seconds = self.start_time.elapsed().as_secs_f64();
        let frame = egui::Frame::default().fill(Theme::bg_color());

        egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    let avatar = AvatarWidget {
                        state: &self.state,
                    };
                    avatar.ui(ui, elapsed_seconds);
                });

                ui.add_space(20.0);
                draw_info_panel(ui, &self.state, &self.last_speech_text);
            });

            ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                ui.add_space(15.0);

                if self.state == AgentState::Idle || matches!(self.state, AgentState::Error(_)) {
                    ui.vertical_centered(|ui| {
                        if ui
                            .add_sized(
                                [300.0, 45.0],
                                egui::Button::new(
                                    egui::RichText::new("🎙️ Hablar con Darjiro")
                                        .size(18.0)
                                        .color(egui::Color32::WHITE),
                                )
                                .fill(egui::Color32::from_rgb(67, 97, 238))
                                .rounding(10.0),
                            )
                            .clicked()
                        {
                            self.start_voice_interaction();
                        }
                    });
                } else {
                    ui.vertical_centered(|ui| {
                        ui.horizontal(|ui| {
                            let total_width = 310.0;
                            let left_padding = (ui.available_width() - total_width) / 2.0;
                            if left_padding > 0.0 {
                                ui.add_space(left_padding);
                            }

                            let status_text = match &self.state {
                                AgentState::Listening => "🎙️ Escuchando...",
                                AgentState::Thinking => "🧠 Pensando...",
                                AgentState::Speaking(_) => "🔊 Hablando...",
                                _ => "",
                            };

                            ui.add_sized(
                                [180.0, 45.0],
                                egui::Button::new(
                                    egui::RichText::new(status_text)
                                        .size(16.0)
                                        .color(egui::Color32::WHITE),
                                )
                                .fill(egui::Color32::from_rgb(100, 100, 120))
                                .rounding(10.0),
                            );

                            ui.add_space(10.0);

                            if ui
                                .add_sized(
                                    [120.0, 45.0],
                                    egui::Button::new(
                                        egui::RichText::new("⏹ Detener")
                                            .size(16.0)
                                            .color(egui::Color32::WHITE),
                                    )
                                    .fill(egui::Color32::from_rgb(220, 53, 69))
                                    .rounding(10.0),
                                )
                                .clicked()
                            {
                                self.pipeline.cancel();
                                self.state = AgentState::Idle;
                            }
                        });
                    });
                }
            });
        });
    }
}
