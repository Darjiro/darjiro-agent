use crate::config::Config;
pub use crate::orchestrator::agent_pipeline::{AgentPipeline, AgentState, UiEvent};
use crate::ui::avatar::enginev2::presets::OrbState;
use crate::ui::avatar::enginev2::system::AvatarSystemV2;
use crate::ui::english_hub::EnglishHubView;
use crate::ui::main_view::draw_main_view;
use crate::ui::settings_modal::SettingsModal;
use crate::ui::theme::Theme;
use eframe::egui;
use std::sync::Arc;
use tokio::sync::mpsc;

use crate::ui::reminders_hub::RemindersHubView;

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum ActiveTab {
    MainAvatar,
    EnglishHub,
    RemindersHub,
}

pub struct AgentApp {
    pub state: AgentState,
    pub config: Config,
    pub last_speech_text: String,
    pub start_time: std::time::Instant,

    pub active_tab: ActiveTab,
    english_hub: EnglishHubView,
    reminders_hub: RemindersHubView,
    avatar_system: AvatarSystemV2,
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
        let avatar_system = AvatarSystemV2::new(OrbState::Composing);
        let english_hub = EnglishHubView::new();
        let reminders_hub = RemindersHubView::new();

        // Iniciar el ProactiveRunner en segundo plano con Ollama LLM + ThinkMode
        crate::orchestrator::proactive_runner::ProactiveRunner::start(
            Arc::clone(&pipeline),
            ui_event_tx.clone(),
        );

        Self {
            state: AgentState::Idle,
            config,
            last_speech_text: String::new(),
            start_time: std::time::Instant::now(),
            active_tab: ActiveTab::MainAvatar,
            english_hub,
            reminders_hub,
            avatar_system,
            settings_modal,
            pipeline,
            ui_event_rx,
            ui_event_tx,
        }
    }
}

impl eframe::App for AgentApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        // 1. Configurar Multipass rendering obligatorio para egui_taffy (del example.rs oficial)
        ui.options_mut(|options| {
            options.max_passes = std::num::NonZeroUsize::new(3).unwrap();
        });
        ui.global_style_mut(|style| {
            style.wrap_mode = Some(egui::TextWrapMode::Extend);
        });

        // 2. Aplicar tema visual oscuro de alta gama
        Theme::apply(&ctx);
        ctx.request_repaint();

        // 2. Procesar eventos asíncronos recibidos en la cola UI
        while let Ok(event) = self.ui_event_rx.try_recv() {
            match &event {
                UiEvent::StateChanged(new_state) => {
                    self.state = new_state.clone();
                }
                UiEvent::TextRecognized(text) => {
                    self.last_speech_text = format!("Tú: \"{}\"", text);
                }
                UiEvent::ResponseReceived(text) => {
                    self.last_speech_text = format!("Darjiro: \"{}\"", text);
                }
                UiEvent::AudioPlaybackFinished => {
                    self.state = AgentState::Idle;
                }
                UiEvent::ErrorOccurred(err) => {
                    self.state = AgentState::Error(err.clone());
                }
            }
        }

        let elapsed_seconds = self.start_time.elapsed().as_secs_f64();
        let frame = egui::Frame::new()
            .fill(Theme::bg_color())
            .inner_margin(egui::Margin::same(12));

        // 3. Renderizar vista principal y modal de ajustes desacoplados
        egui::CentralPanel::default().frame(frame).show(ui, |ui| {
            // Barra de Pestañas Superior Integrada
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.active_tab, ActiveTab::MainAvatar, "🤖 Asistente V2");
                ui.add_space(8.0);
                ui.selectable_value(&mut self.active_tab, ActiveTab::EnglishHub, "🇬🇧 Racha de Inglés");
                ui.add_space(8.0);
                ui.selectable_value(&mut self.active_tab, ActiveTab::RemindersHub, "⏰ Recordatorios");
            });

            ui.add_space(6.0);

            // Evitar recrear instancias de Taffy renderizando ambas pero ocultando la inactiva con ui.add_enabled_ui o condicional ui limpia
            ui.allocate_ui(ui.available_size(), |ui| {
                match self.active_tab {
                    ActiveTab::MainAvatar => {
                        draw_main_view(
                            ui,
                            &self.state,
                            &mut self.avatar_system,
                            &self.last_speech_text,
                            elapsed_seconds,
                            &mut self.settings_modal,
                            &mut self.config.settings,
                            &self.pipeline,
                            &self.ui_event_tx,
                        );
                    }
                    ActiveTab::EnglishHub => {
                        self.english_hub.ui(ui);
                    }
                    ActiveTab::RemindersHub => {
                        self.reminders_hub.ui(ui);
                    }
                }
            });

            self.settings_modal.show(
                &ctx,
                &mut self.config.settings,
                &self.pipeline,
                &self.ui_event_tx,
            );
        });
    }
}
