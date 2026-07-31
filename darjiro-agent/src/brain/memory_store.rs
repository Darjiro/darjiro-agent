use crate::brain::ollama_client::ChatMessage;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ChatHistory {
    pub messages: Vec<ChatMessage>,
}

pub struct MemoryStore {
    file_path: PathBuf,
    pub history: ChatHistory,
    pub max_messages: usize, // Límite de ventana de memoria (ej: últimos 20 mensajes)
}

impl MemoryStore {
    pub fn load() -> Self {
        let file_path = PathBuf::from("conversation_history.json");
        let history = if file_path.exists() {
            fs::read_to_string(&file_path)
                .ok()
                .and_then(|content| serde_json::from_str::<ChatHistory>(&content).ok())
                .unwrap_or_else(|| ChatHistory { messages: Vec::new() })
        } else {
            ChatHistory { messages: Vec::new() }
        };

        Self {
            file_path,
            history,
            max_messages: 20, // Guardar los últimos 20 turnos de conversación para contexto perfecto
        }
    }

    pub fn save(&self) {
        if let Ok(json) = serde_json::to_string_pretty(&self.history) {
            let _ = fs::write(&self.file_path, json);
        }
    }

    pub fn add_user_message(&mut self, text: &str) {
        self.history.messages.push(ChatMessage {
            role: "user".to_string(),
            content: text.to_string(),
        });
        self.trim_history();
        self.save();
    }

    pub fn add_assistant_message(&mut self, text: &str) {
        self.history.messages.push(ChatMessage {
            role: "assistant".to_string(),
            content: text.to_string(),
        });
        self.trim_history();
        self.save();
    }

    pub fn get_context_messages(&self, system_prompt: Option<&str>) -> Vec<ChatMessage> {
        let mut list = Vec::new();
        if let Some(sys) = system_prompt {
            list.push(ChatMessage {
                role: "system".to_string(),
                content: sys.to_string(),
            });
        }
        list.extend(self.history.messages.clone());
        list
    }

    fn trim_history(&mut self) {
        if self.history.messages.len() > self.max_messages {
            let overflow = self.history.messages.len() - self.max_messages;
            self.history.messages.drain(0..overflow);
        }
    }
}
