use std::path::PathBuf;
use std::time::Instant;

use darjiro_agent::audio::capture::AudioRecorder;
use darjiro_agent::audio::stt::SherpaSttClient;
use darjiro_agent::config::Config;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let args: Vec<String> = std::env::args().collect();
    let wav_file_path = if args.len() > 1 {
        Some(PathBuf::from(&args[1]))
    } else {
        None
    };

    let config = Config::load();
    let stt_url = config.stt_url;

    println!("[Server STT] Conectando a: {}", stt_url);
    let stt_client = SherpaSttClient::new(stt_url);

    let pcm_data = if let Some(wav_path) = wav_file_path {
        println!("[Audio] Leyendo desde archivo: {}", wav_path.display());
        read_wav_samples(&wav_path)?
    } else {
        let recorder = AudioRecorder::new();
        println!("\n🎤 ESCUCHANDO... Hable ahora por el micrófono.");
        println!("👉 PRESIONA ENTER PARA DETENER LA GRABACIÓN Y TRANSCRIBIR 👈\n");

        let stream = recorder.start_recording()?;

        let mut input = String::new();
        let _ = std::io::stdin().read_line(&mut input);

        let data = recorder.stop_recording();
        drop(stream);
        data
    };

    let duration_secs = pcm_data.len() as f32 / 16000.0;
    if pcm_data.is_empty() || duration_secs < 0.5 {
        println!("[!] Grabación demasiado corta o vacía.");
        return Ok(());
    }

    print!("\n⚙️ Transcribiendo audio ({:.1}s) vía Server STT... ", duration_secs);
    use std::io::Write;
    std::io::stdout().flush()?;

    let inference_start = Instant::now();
    let transcription = stt_client.transcribe(&pcm_data).await?;
    let inference_elapsed = inference_start.elapsed();

    println!("Listo ({:.2?})\n", inference_elapsed);
    println!("📝 TRANSCRIPCIÓN (SERVER STT):");
    println!("> {}\n", transcription.trim());

    Ok(())
}

fn read_wav_samples(path: &std::path::Path) -> Result<Vec<f32>, Box<dyn std::error::Error + Send + Sync>> {
    let reader = hound::WavReader::open(path)?;
    let spec = reader.spec();
    let samples: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Int => {
            reader.into_samples::<i16>()
                .filter_map(|s| s.ok())
                .map(|s| s as f32 / 32768.0)
                .collect()
        }
        hound::SampleFormat::Float => {
            reader.into_samples::<f32>()
                .filter_map(|s| s.ok())
                .collect()
        }
    };
    Ok(samples)
}
