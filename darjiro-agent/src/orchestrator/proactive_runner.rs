use chrono::Timelike;
use crate::orchestrator::agent_pipeline::{AgentPipeline, AgentState, UiEvent};
use crate::utils::habits_store::HabitStore;
use crate::utils::reminders_store::RemindersStore;
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio::time::{sleep, Duration};

pub struct ProactiveRunner {
    pipeline: Arc<AgentPipeline>,
    ui_tx: mpsc::Sender<UiEvent>,
}

impl ProactiveRunner {
    pub fn start(pipeline: Arc<AgentPipeline>, ui_tx: mpsc::Sender<UiEvent>) {
        let runner = Self { pipeline, ui_tx };
        tokio::spawn(async move {
            runner.run_loop().await;
        });
    }

    async fn run_loop(&self) {
        println!("[PROACTIVE RUNNER] Servicio de recordatorios y LLM dinámico iniciado...");
        
        // Esperar 10 segundos al iniciar la app antes de la primera comprobación
        sleep(Duration::from_secs(10)).await;

        loop {
            let reminders_store = RemindersStore::load();
            let habits_store = HabitStore::load();

            // 1. Verificar si estamos dentro del Rango Horario Diurno (Ej: 9 AM - 9 PM)
            if reminders_store.is_within_allowed_hours() {
                let now_epoch = chrono::Local::now().timestamp() as u64;

                // --- A) PRÁCTICA DINÁMICA DE INGLÉS (Usando Ollama + ThinkMode) ---
                if reminders_store.config.english_phrases_enabled {
                    let interval_secs = (reminders_store.config.english_phrase_interval_minutes * 60) as u64;
                    if now_epoch - reminders_store.config.last_english_phrase_epoch >= interval_secs {
                        println!("[PROACTIVE RUNNER] Generating dynamic English practice phrase with Ollama...");
                        
                        let prompt = "Generate 1 useful intermediate English practice sentence followed by its brief Spanish translation in parentheses. Example: 'Consistency leads to mastery. (La consistencia lleva al dominio).' Keep it concise, exactly 1 sentence.";
                        let system_prompt = "You are Darjiro, a executive English tutor AI. Provide 1 short, high-value English sentence with its Spanish translation in parentheses.";

                        self.trigger_llm_speak(prompt, system_prompt).await;

                        // Actualizar timestamp
                        let mut mut_store = RemindersStore::load();
                        mut_store.config.last_english_phrase_epoch = now_epoch;
                        mut_store.save();
                    }
                }

                // --- B) RECORDATORIO DE HABITO DE INGLÉS (2 Avisos al día: 12:00 PM Mediodía y 19:00 PM Tarde) ---
                let current_hour = chrono::Local::now().hour();
                let today_str = chrono::Local::now().format("%Y-%m-%d").to_string();

                let slot_key = if current_hour >= 19 {
                    format!("{}_19pm", today_str)
                } else if current_hour >= 12 {
                    format!("{}_12pm", today_str)
                } else {
                    String::new()
                };

                if !slot_key.is_empty() && reminders_store.config.last_habit_warning_date != slot_key {
                    let today_done = habits_store.today_done_count();
                    let total_tasks = habits_store.tasks.len();
                    if today_done < total_tasks {
                        let streak = habits_store.calculate_streak();
                        let prompt = format!(
                            "The user completed {} of {} English goals today. Current streak: {} days. Announce this status to the user strictly in English. Keep it executive, concise, and professional in 1 sentence. Do NOT use motivational clichés or artificial enthusiasm.",
                            today_done, total_tasks, streak
                        );
                        let system_prompt = "You are Darjiro, a serious executive personal AI assistant. Deliver status updates strictly in clear, natural English without fake enthusiasm or motivational fluff.";

                        self.trigger_llm_speak(&prompt, system_prompt).await;

                        // Registrar que ya se envió el aviso de este bloque (12pm o 19pm)
                        let mut mut_store = RemindersStore::load();
                        mut_store.config.last_habit_warning_date = slot_key;
                        mut_store.save();
                    }
                }

                // --- C) RECORDATORIOS PERSONALIZADOS DINÁMICOS CON OLLAMA (Traducidos y expresados en Inglés) ---
                let mut mut_rem_store = RemindersStore::load();
                let mut updated = false;

                for rem in &mut mut_rem_store.config.reminders {
                    if rem.enabled {
                        let rem_interval_secs = (rem.interval_minutes * 60) as u64;
                        if now_epoch - rem.last_triggered_epoch >= rem_interval_secs {
                            println!("[PROACTIVE RUNNER] Triggering reminder in English: {}", rem.title);

                            let prompt = format!(
                                "Translate and reformulate the following user reminder into natural, spoken English: Title: '{}', Details: '{}'. Deliver the reminder in 1 clear, direct English sentence. Do NOT quote the user literally, rephrase it naturally in English.",
                                rem.title, rem.message
                            );
                            let system_prompt = "You are Darjiro, an executive personal AI. Always deliver user reminders strictly in clear, natural English, rephrasing any input into professional English speech.";

                            self.trigger_llm_speak(&prompt, system_prompt).await;

                            rem.last_triggered_epoch = now_epoch;
                            updated = true;

                            // ESCALONADO INTELIGENTE: Si hay varios recordatorios listos, espera 10 segundos entre uno y otro
                            sleep(Duration::from_secs(10)).await;
                        }
                    }
                }

                if updated {
                    mut_rem_store.save();
                }
            } else {
                println!("[PROACTIVE RUNNER] Fuera de rango diurno. En silencio (Modo Noche).");
            }

            // Chequear cada 30 segundos
            sleep(Duration::from_secs(30)).await;
        }
    }

    /// Invoca el LLM Ollama con ThinkMode para generar una respuesta hablada completamente dinámica
    async fn trigger_llm_speak(&self, prompt: &str, system_prompt: &str) {
        let _ = self.ui_tx.send(UiEvent::StateChanged(AgentState::Thinking)).await;

        let mut settings = crate::config::AppSettings::load();
        settings.think = true; // Activar ThinkMode para razonamiento dinámico

        self.pipeline
            .speak_custom_prompt(prompt, system_prompt, &settings, self.ui_tx.clone())
            .await;
    }
}
