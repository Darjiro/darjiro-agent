# Darjiro Agent

Orquestador del asistente por voz Darjiro en Rust, pensado para correr en Raspberry Pi 5 (con pantalla táctil de 800x480) o en cualquier equipo Linux/macOS.

## Arquitectura

El sistema funciona con un pipeline desacoplado mediante canales asíncronos en Tokio:

1. **AudioRecorder (`cpal`):** Captura el micrófono con VAD por nivel RMS y remuestrea a 16 kHz mono.
2. **SherpaSttClient (`reqwest`):** Envía el audio grabado por HTTP POST a Sherpa-ONNX (`/transcribe`).
3. **OllamaClient (`reqwest` + streaming):** Consulta a Ollama (`/api/chat`) con soporte de streaming y modo `think`. Envía un ping de wake previo si el servidor está en red local.
4. **TwoPhaseTextSplitter:** Divide la respuesta en dos etapas: la primera frase rápida para bajar la latencia inicial (~300ms) y luego bloques continuos para no saturar el sintetizador.
5. **VibeVoiceClient (`tokio-tungstenite`):** Conecta por WebSocket al servidor Kokoro ONNX (`/stream`) y recibe audio PCM en streaming.
6. **AudioPlayer (`rodio`):** Reproduce el audio PCM a 48 kHz nativos en un hilo dedicado.
7. **Interfaz gráfica (`egui` / `eframe`):** Avatar interactivo, vistas de hábitos/recordatorios y modal de ajustes.

## Estructura del Proyecto

```text
src/
├── main.rs                 # Punto de entrada de la aplicación GUI
├── app.rs                  # Coordinador de vistas y estado en egui
├── config.rs               # Carga de .env y settings.json
├── lib.rs                  # Declaración de módulos
│
├── audio/                  # Captura de micrófono, STT y reproductor 48kHz
│   ├── capture.rs
│   ├── player.rs
│   └── stt.rs
│
├── brain/                  # Conexión con Ollama y memoria conversacional
│   ├── memory_store.rs
│   └── ollama_client.rs
│
├── orchestrator/           # Orquestación del pipeline y tareas en segundo plano
│   ├── agent_pipeline.rs
│   └── proactive_runner.rs
│
├── scheduler/              # Manejo de hábitos programados
├── tts/                    # Cliente WebSocket para Kokoro ONNX
│   └── vibe_voice.rs
│
├── ui/                     # Vistas, avatar y componentes gráficos
│   ├── avatar/
│   ├── english_hub.rs
│   ├── main_view.rs
│   ├── reminders_hub.rs
│   ├── settings_modal.rs
│   └── theme.rs
│
└── utils/                  # Splitter de texto, detector de idioma y persistencia
    ├── habits_store.rs
    ├── lang_detector.rs
    ├── reminders_store.rs
    └── text_processor.rs
```

## Configuración (.env)

Copia `.env.example` a `.env` y define las URLs de tus servicios:

```env
OLLAMA_URL=http://127.0.0.1:11434
OLLAMA_MODEL=gemma3:4b
STT_URL=http://localhost:8001/transcribe
TTS_WS_URL=ws://127.0.0.1:8002/stream
```

La voz del TTS y el modo `think` no van en el `.env`, se configuran desde la propia interfaz gráfica y se guardan automáticamente en `settings.json`.

## Ejecución

```bash
cargo run --release
```
