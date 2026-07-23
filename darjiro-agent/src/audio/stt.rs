use reqwest::multipart::{Form, Part};
use reqwest::Client;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct SttResponse {
    pub text: String,
}

pub struct SherpaSttClient {
    stt_url: String,
    client: Client,
}

impl SherpaSttClient {
    pub fn new(stt_url: String) -> Self {
        Self {
            stt_url,
            client: Client::new(),
        }
    }

    /// Convierte muestras de audio a WAV PCM16 (idéntico al formato probado en test_record_wav)
    /// y lo envía por HTTP POST al servidor Sherpa-ONNX
    pub async fn transcribe(
        &self,
        samples: &[f32],
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        if samples.is_empty() {
            return Ok(String::new());
        }

        // 1. Construir un buffer WAV PCM 16-bit Int a 16000Hz (igual que mic_test.wav)
        let wav_bytes = create_wav_buffer_int16(samples, 16000)?;

        // 2. Crear formulario multipart/form-data
        let file_part = Part::bytes(wav_bytes)
            .file_name("audio.wav")
            .mime_str("audio/wav")?;

        let form = Form::new().part("file", file_part);

        // 3. Enviar petición HTTP POST al stt_server
        let response = self
            .client
            .post(&self.stt_url)
            .multipart(form)
            .send()
            .await?;

        if !response.status().is_success() {
            let err_msg = response.text().await?;
            return Err(format!("Error en stt_server: {}", err_msg).into());
        }

        let stt_res: SttResponse = response.json().await?;
        Ok(stt_res.text.trim().to_string())
    }


}

/// Genera el buffer WAV PCM 16-bit Int a 16000Hz idéntico a test_record_wav.rs
fn create_wav_buffer_int16(samples: &[f32], sample_rate: u32) -> Result<Vec<u8>, std::io::Error> {
    let mut cursor = std::io::Cursor::new(Vec::new());

    let spec = hound::WavSpec {
        channels: 1,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };

    let mut writer = hound::WavWriter::new(&mut cursor, spec)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

    for &sample in samples {
        let sample_i16 = (sample.clamp(-1.0, 1.0) * 32767.0) as i16;
        writer
            .write_sample(sample_i16)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
    }

    writer
        .finalize()
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

    Ok(cursor.into_inner())
}
