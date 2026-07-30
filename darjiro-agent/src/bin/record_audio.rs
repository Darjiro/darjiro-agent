use std::path::PathBuf;
use darjiro_agent::audio::capture::AudioRecorder;

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let args: Vec<String> = std::env::args().collect();
    let output_path = if args.len() > 1 {
        PathBuf::from(&args[1])
    } else {
        PathBuf::from("prueba.wav")
    };

    let recorder = AudioRecorder::new();
    println!("=== GRABADOR DE PRUEBA DE AUDIO ===");
    println!("Guardando archivo en: {}", output_path.display());
    println!("\n🎤 ESCUCHANDO... Hable ahora por el micrófono.");
    println!("👉 PRESIONA ENTER PARA DETENER Y GUARDAR EL AUDIO 👈\n");

    let stream = recorder.start_recording()?;

    let mut input = String::new();
    let _ = std::io::stdin().read_line(&mut input);

    let pcm_data = recorder.stop_recording();
    drop(stream);

    let duration_secs = pcm_data.len() as f32 / 16000.0;
    if pcm_data.is_empty() || duration_secs < 0.5 {
        println!("[!] Grabación demasiado corta o vacía. No se guardó nada.");
        return Ok(());
    }

    // Guardar a archivo WAV PCM 16bit 16kHz usando hound
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 16000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };

    let mut writer = hound::WavWriter::create(&output_path, spec)?;
    for &sample in &pcm_data {
        let sample_i16 = (sample.clamp(-1.0, 1.0) * 32767.0) as i16;
        writer.write_sample(sample_i16)?;
    }
    writer.finalize()?;

    println!("✅ Grabación guardada con éxito!");
    println!(" - Archivo: {}", output_path.display());
    println!(" - Duración: {:.2} segundos", duration_secs);

    Ok(())
}
