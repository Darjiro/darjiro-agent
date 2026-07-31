use chrono::Datelike;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaskItem {
    pub id: String,
    pub label: String,
    pub icon: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct HabitData {
    // Mapa: "YYYY-MM-DD" -> Mapa: "task_id" -> completado (bool)
    pub days: HashMap<String, HashMap<String, bool>>,
}

pub struct HabitStore {
    file_path: PathBuf,
    pub data: HabitData,
    pub tasks: Vec<TaskItem>,
}

impl HabitStore {
    pub fn load() -> Self {
        let file_path = PathBuf::from("english_habits.json");
        let data = if file_path.exists() {
            fs::read_to_string(&file_path)
                .ok()
                .and_then(|content| serde_json::from_str::<HabitData>(&content).ok())
                .unwrap_or_default()
        } else {
            HabitData::default()
        };

        let tasks = vec![
            TaskItem {
                id: "lines".to_string(),
                label: "3 líneas escritas".to_string(),
                icon: "📝".to_string(),
            },
            TaskItem {
                id: "shadow".to_string(),
                label: "Shadowing (2 min)".to_string(),
                icon: "🎙️".to_string(),
            },
            TaskItem {
                id: "forum".to_string(),
                label: "Respuesta en foro/comunidad".to_string(),
                icon: "💬".to_string(),
            },
        ];

        Self {
            file_path,
            data,
            tasks,
        }
    }

    pub fn today_key() -> String {
        chrono::Local::now().format("%Y-%m-%d").to_string()
    }

    pub fn is_task_done_today(&self, task_id: &str) -> bool {
        let key = Self::today_key();
        self.data
            .days
            .get(&key)
            .and_then(|m| m.get(task_id))
            .copied()
            .unwrap_or(false)
    }

    pub fn toggle_task_today(&mut self, task_id: &str) {
        let key = Self::today_key();
        let day_map = self.data.days.entry(key).or_insert_with(HashMap::new);
        let current = day_map.get(task_id).copied().unwrap_or(false);
        day_map.insert(task_id.to_string(), !current);
        self.save();
    }

    pub fn today_done_count(&self) -> usize {
        let key = Self::today_key();
        if let Some(day_map) = self.data.days.get(&key) {
            self.tasks.iter().filter(|t| day_map.get(&t.id).copied().unwrap_or(false)).count()
        } else {
            0
        }
    }

    pub fn calculate_streak(&self) -> usize {
        let mut streak = 0;
        let mut cursor = chrono::Local::now().date_naive();

        loop {
            let key = cursor.format("%Y-%m-%d").to_string();
            if let Some(day_map) = self.data.days.get(&key) {
                let any_done = self.tasks.iter().any(|t| day_map.get(&t.id).copied().unwrap_or(false));
                if any_done {
                    streak += 1;
                    if let Some(prev) = cursor.pred_opt() {
                        cursor = prev;
                    } else {
                        break;
                    }
                } else {
                    break;
                }
            } else {
                break;
            }
        }

        streak
    }

    pub fn get_last_7_days(&self) -> Vec<(String, String, usize, bool)> {
        let mut result = Vec::new();
        let today_k = Self::today_key();
        let today_date = chrono::Local::now().date_naive();

        for i in (0..7).rev() {
            if let Some(d) = today_date.checked_sub_signed(chrono::Duration::days(i)) {
                let k = d.format("%Y-%m-%d").to_string();
                let weekday = match d.weekday() {
                    chrono::Weekday::Mon => "Lun",
                    chrono::Weekday::Tue => "Mar",
                    chrono::Weekday::Wed => "Mié",
                    chrono::Weekday::Thu => "Jue",
                    chrono::Weekday::Fri => "Vie",
                    chrono::Weekday::Sat => "Sáb",
                    chrono::Weekday::Sun => "Dom",
                }.to_string();

                let count = self.data.days.get(&k).map(|day_map| {
                    self.tasks.iter().filter(|t| day_map.get(&t.id).copied().unwrap_or(false)).count()
                }).unwrap_or(0);

                let is_today = k == today_k;
                result.push((k, weekday, count, is_today));
            }
        }

        result
    }

    pub fn save(&self) {
        if let Ok(content) = serde_json::to_string_pretty(&self.data) {
            let _ = fs::write(&self.file_path, content);
        }
    }
}
