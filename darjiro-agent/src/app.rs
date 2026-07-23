use crate::config::Config;
pub use crate::orchestrator::agent_pipeline::{AgentPipeline, AgentState, UiEvent};
use crate::ui::main_view::draw_main_view;
use crate::ui::settings_modal::SettingsModal;
use crate::ui::theme::Theme;
use eframe::egui;
use std::sync::Arc;
use tokio::sync::mpsc;

pub struct AgentApp {
    pub state: AgentState,
    pub config: Config,
    pub last_speech_text: String,
    pub start_time: std::time::Instant,

    settings_modal: SettingsModal,
    pipeline: Arc<AgentPipeline>,
    ui_event_rx: mpsc::Receiver<UiEvent>,
    ui_event_tx: mpsc::Sender<UiEvent>,
}

impl AgentApp {
    pub fn new(config: Config) -> Self {
        let (ui_event_tx, ui_event_rx) = mpsc::channel(100);
        let pipeline = Arc::new(AgentPipeline::new(&config));
        let settings_modal = SettingsModal::new();

        Self {
            state: AgentState::Idle,
            config,
            last_speech_text: String::new(),
            start_time: std::time::Instant::now(),
            settings_modal,
            pipeline,
            ui_event_rx,
            ui_event_tx,
        }
    }
}

impl eframe::App for AgentApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 1. Aplicar tema visual oscuro de alta gama
        Theme::apply(ctx);
        ctx.request_repaint();

        // 2. Procesar eventos asíncronos recibidos en la cola UI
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

        // 3. Renderizar vista principal y modal de ajustes desacoplados
        egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
            draw_main_view(
                ui,
                &self.state,
                &self.last_speech_text,
                elapsed_seconds,
                &mut self.settings_modal,
                &mut self.config.settings,
                &self.pipeline,
                &self.ui_event_tx,
            );

            self.settings_modal.show(
                ctx,
                &mut self.config.settings,
                &self.pipeline,
                &self.ui_event_tx,
            );
        });
    }
}
