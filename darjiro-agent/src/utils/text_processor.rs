use tokio::sync::mpsc;

pub struct TwoPhaseTextSplitter {
    buffer: String,
    phase: Phase,
    sentence_tx: mpsc::Sender<String>,
}

enum Phase {
    FirstSentence,
    RestOfText,
}

impl TwoPhaseTextSplitter {
    pub fn new(sentence_tx: mpsc::Sender<String>) -> Self {
        Self {
            buffer: String::new(),
            phase: Phase::FirstSentence,
            sentence_tx,
        }
    }

    /// Procesa token a token recibido de la IA
    pub async fn push_token(&mut self, token: &str) {
        self.buffer.push_str(token);

        match self.phase {
            Phase::FirstSentence => {
                // FASE 1: Buscar la primera oración real (al menos 15 caracteres)
                if let Some(pos) = find_sentence_end_with_min_len(&self.buffer, 15) {
                    let first_sentence = self.buffer[..=pos].to_string();
                    let remaining = self.buffer[pos + 1..].to_string();

                    let cleaned = clean_text_for_speech(&first_sentence);
                    if !cleaned.is_empty() {
                        println!("\n[FASE 1 - ENVIADA AL TTS]: \"{}\"", cleaned);
                        let _ = self.sentence_tx.send(cleaned).await;
                    }

                    self.buffer = remaining;
                    self.phase = Phase::RestOfText;
                }
            }
            Phase::RestOfText => {
                // FASE 2: Dividir por oraciones terminadas en punto para no saturar a VibeVoice con bloques gigantes
                if let Some(pos) = find_sentence_end_with_min_len(&self.buffer, 30) {
                    let sentence = self.buffer[..=pos].to_string();
                    let remaining = self.buffer[pos + 1..].to_string();

                    let cleaned = clean_text_for_speech(&sentence);
                    if !cleaned.is_empty() {
                        println!("\n[FASE 2 SUB-FRASE - ENVIADA AL TTS]: \"{}\"", cleaned);
                        let _ = self.sentence_tx.send(cleaned).await;
                    }

                    self.buffer = remaining;
                }
            }
        }
    }

    /// Al finalizar el stream de la IA, envía cualquier resto final de texto
    pub async fn finish(&mut self) {
        let cleaned = clean_text_for_speech(&self.buffer);
        if !cleaned.is_empty() {
            println!("\n[FASE 2 FINAL - ENVIADA AL TTS]: \"{}\"", cleaned);
            let _ = self.sentence_tx.send(cleaned).await;
        }
    }
}

/// Encuentra el final de una oración ('.', '!', '?') que tenga al menos min_len caracteres
fn find_sentence_end_with_min_len(text: &str, min_len: usize) -> Option<usize> {
    if text.len() < min_len {
        return None;
    }
    text.char_indices()
        .skip(min_len)
        .find(|(_, c)| *c == '.' || *c == '!' || *c == '?' || *c == '\n')
        .map(|(idx, _)| idx)
}

/// Limpia Markdown, Emojis y saltos de línea que cuelgan a VibeVoice
pub fn clean_text_for_speech(text: &str) -> String {
    let no_emojis: String = text.chars().filter(|c| !is_emoji(*c)).collect();
    no_emojis
        .replace('\n', " ")
        .replace('\r', " ")
        .replace('*', "")
        .replace('#', "")
        .replace('_', "")
        .replace('`', "")
        .replace('-', " ")
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ")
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
