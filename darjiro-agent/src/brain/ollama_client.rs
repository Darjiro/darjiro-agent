use futures_util::StreamExt;
use reqwest::Client;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Serialize)]
pub struct OllamaChatRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    pub stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub think: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct OllamaChatResponse {
    pub message: ChatMessageResponse,
    pub done: bool,
}

#[derive(Debug, Deserialize)]
pub struct OllamaStreamChunk {
    pub message: Option<ChatMessageResponse>,
    pub done: bool,
}

#[derive(Debug, Deserialize)]
pub struct ChatMessageResponse {
    pub role: String,
    pub content: String,
}

pub struct OllamaClient {
    base_url: String,
    model: String,
    mac_mini_ip: String,
    client: Client,
}

impl OllamaClient {
    pub fn new(base_url: String, model: String, mac_mini_ip: String) -> Self {
        Self {
            base_url,
            model,
            mac_mini_ip,
            client: Client::new(),
        }
    }

    pub fn ping_ssh_wake(&self) {
        let addr_str = format!("{}:22", self.mac_mini_ip);
        if let Ok(addr) = addr_str.parse::<std::net::SocketAddr>() {
            let _ = std::net::TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(300));
        }
    }

    /// Envía consulta directa a Ollama (sin streaming) y retorna la respuesta en texto
    pub async fn chat(
        &self,
        prompt: &str,
        system_prompt: Option<&str>,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        self.ping_ssh_wake();

        let endpoint = format!("{}/api/chat", self.base_url);
        let mut messages = Vec::new();

        if let Some(sys) = system_prompt {
            messages.push(ChatMessage {
                role: "system".to_string(),
                content: sys.to_string(),
            });
        }

        messages.push(ChatMessage {
            role: "user".to_string(),
            content: prompt.to_string(),
        });

        let request_payload = OllamaChatRequest {
            model: self.model.clone(),
            messages,
            stream: false,
            think: Some(false),
        };

        let response = self
            .client
            .post(&endpoint)
            .json(&request_payload)
            .send()
            .await?;

        if !response.status().is_success() {
            let error_text = response.text().await?;
            return Err(format!("Error de Ollama: {}", error_text).into());
        }

        let chat_response: OllamaChatResponse = response.json().await?;
        let clean_text = clean_markdown(&chat_response.message.content);
        Ok(clean_text)
    }

    /// Método genérico y reutilizable de streaming
    pub async fn stream_tokens<F>(
        &self,
        prompt: &str,
        system_prompt: Option<&str>,
        on_token: F,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>>
    where
        F: FnMut(&str),
    {
        self.stream_tokens_with_think(prompt, system_prompt, false, on_token).await
    }

    /// Método de streaming con parámetro dinámico think
    pub async fn stream_tokens_with_think<F>(
        &self,
        prompt: &str,
        system_prompt: Option<&str>,
        think: bool,
        mut on_token: F,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>>
    where
        F: FnMut(&str),
    {
        self.ping_ssh_wake();

        let mut messages = Vec::new();

        if let Some(sys) = system_prompt {
            messages.push(ChatMessage {
                role: "system".to_string(),
                content: sys.to_string(),
            });
        }

        messages.push(ChatMessage {
            role: "user".to_string(),
            content: prompt.to_string(),
        });

        let request_payload = OllamaChatRequest {
            model: self.model.clone(),
            messages,
            stream: true,
            think: Some(think),
        };

        self.execute_stream_request(request_payload, on_token).await
    }

    /// Método de streaming con historial completo de conversación
    pub async fn stream_tokens_with_history<F>(
        &self,
        messages: Vec<ChatMessage>,
        think: bool,
        on_token: F,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>>
    where
        F: FnMut(&str),
    {
        self.ping_ssh_wake();

        let request_payload = OllamaChatRequest {
            model: self.model.clone(),
            messages,
            stream: true,
            think: Some(think),
        };

        self.execute_stream_request(request_payload, on_token).await
    }

    async fn execute_stream_request<F>(
        &self,
        request_payload: OllamaChatRequest,
        mut on_token: F,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>>
    where
        F: FnMut(&str),
    {
        let endpoint = format!("{}/api/chat", self.base_url);

        let response = self
            .client
            .post(&endpoint)
            .json(&request_payload)
            .send()
            .await?;

        if !response.status().is_success() {
            let error_text = response.text().await?;
            return Err(format!("Error de Ollama: {}", error_text).into());
        }

        let mut response_stream = response.bytes_stream();
        let mut full_response = String::new();

        while let Some(chunk_result) = response_stream.next().await {
            let bytes = chunk_result?;
            let chunk_str = String::from_utf8_lossy(&bytes);

            for line in chunk_str.lines() {
                if line.trim().is_empty() {
                    continue;
                }
                if let Ok(chunk_json) = serde_json::from_str::<OllamaStreamChunk>(line) {
                    if let Some(msg) = chunk_json.message {
                        let token = sanitize_text_for_speech(&msg.content);
                        full_response.push_str(&token);
                        on_token(&token);
                    }
                }
            }
        }

        Ok(full_response)
    }
}

pub fn sanitize_text_for_speech(text: &str) -> String {
    text.chars()
        .filter(|c| !is_emoji(*c))
        .collect()
}

pub fn clean_markdown(text: &str) -> String {
    text.replace('*', "")
        .replace('#', "")
        .replace('_', "")
        .replace('`', "")
        .replace('-', " ")
        .trim()
        .to_string()
}

fn is_emoji(c: char) -> bool {
    matches!(c,
        '\u{1F600}'..='\u{1F64F}' |
        '\u{1F300}'..='\u{1F5FF}' |
        '\u{1F680}'..='\u{1F6FF}' |
        '\u{2600}'..='\u{26FF}'   |
        '\u{2700}'..='\u{27BF}'
    )
}
