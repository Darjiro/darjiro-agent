use chrono::{Timelike, Local};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CustomReminder {
    pub id: String,
    pub title: String,
    pub message: String,
    pub interval_minutes: u32, // Ej: Cada 60 minutos
    pub enabled: bool,
    pub last_triggered_epoch: u64, // Timestamp del último aviso
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProactiveConfig {
    pub quiet_start_hour: u32, // Hora inicio permitido (Ej: 9 -> 09:00 AM)
    pub quiet_end_hour: u32,   // Hora fin permitido (Ej: 21 -> 09:00 PM)
    pub english_phrases_enabled: bool,
    pub english_phrase_interval_minutes: u32, // Ej: Cada 45 min decir una frase en inglés
    pub last_english_phrase_epoch: u64,
    pub last_habit_warning_date: String, // Guardar la fecha "YYYY-MM-DD" del último aviso de hábito
    pub reminders: Vec<CustomReminder>,
}

impl Default for ProactiveConfig {
    fn default() -> Self {
        Self {
            quiet_start_hour: 9,  // Permitido de 9 AM
            quiet_end_hour: 21,  // Hasta las 9 PM (de noche NO habla)
            english_phrases_enabled: true,
            english_phrase_interval_minutes: 60, // Cada 1 hora una frase
            last_english_phrase_epoch: 0,
            last_habit_warning_date: String::new(),
            reminders: vec![
                CustomReminder {
                    id: "water".to_string(),
                    title: "Tomar Agua 💧".to_string(),
                    message: "Recuerda tomar un vaso de agua para mantenerte hidratado.".to_string(),
                    interval_minutes: 90,
                    enabled: true,
                    last_triggered_epoch: 0,
                },
                CustomReminder {
                    id: "stretch".to_string(),
                    title: "Pausa Activa 🧘".to_string(),
                    message: "Llevas un buen rato trabajando. Levántate y estira las piernas 2 minutos.".to_string(),
                    interval_minutes: 120,
                    enabled: true,
                    last_triggered_epoch: 0,
                },
            ],
        }
    }
}

pub struct RemindersStore {
    file_path: PathBuf,
    pub config: ProactiveConfig,
}

impl RemindersStore {
    pub fn load() -> Self {
        let file_path = PathBuf::from("proactive_reminders.json");
        let config = if file_path.exists() {
            fs::read_to_string(&file_path)
                .ok()
                .and_then(|content| serde_json::from_str::<ProactiveConfig>(&content).ok())
                .unwrap_or_default()
        } else {
            let default_cfg = ProactiveConfig::default();
            if let Ok(json) = serde_json::to_string_pretty(&default_cfg) {
                let _ = fs::write(&file_path, json);
            }
            default_cfg
        };

        Self { file_path, config }
    }

    pub fn save(&self) {
        if let Ok(json) = serde_json::to_string_pretty(&self.config) {
            let _ = fs::write(&self.file_path, json);
        }
    }

    /// Verifica si la hora actual está dentro del rango diurno permitido (soporta hasta las 24 hrs)
    pub fn is_within_allowed_hours(&self) -> bool {
        let now = Local::now();
        let current_hour = now.hour();

        if self.config.quiet_start_hour == 0 && self.config.quiet_end_hour >= 24 {
            return true; // 24 Horas activo para testeo
        }

        if self.config.quiet_start_hour <= self.config.quiet_end_hour {
            current_hour >= self.config.quiet_start_hour && current_hour <= self.config.quiet_end_hour
        } else {
            // Rango nocturno cruzado (ej: de 22 a 6)
            current_hour >= self.config.quiet_start_hour || current_hour <= self.config.quiet_end_hour
        }
    }
}
