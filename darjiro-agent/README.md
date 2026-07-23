# Darjiro Agent 🤖 (Orquestador en Rust)

Orquestador principal del **Asistente de Hábitos y Hogar Darjiro**, diseñado para ejecutarse en una **Raspberry Pi 5** con pantalla de 5" (800x480) o en cualquier sistema Linux/macOS.

## 🏗️ Arquitectura del Sistema

```text
┌────────────────────────────────────────────────────────────────────────┐
│                        RASPBERRY PI 5 (la cara)                        │
│                                                                        │
│  1. AudioRecorder (cpal)       ──► Captura Micrófono (16kHz Mono)      │
│  2. SherpaSttClient (HTTP)     ──► STT Server (FastAPI / Sherpa-ONNX)  │
│  3. OllamaClient (HTTP Stream) ──► Mac Mini M4 (Gemma 3 / Qwen)        │
│  4. TwoPhaseTextSplitter       ──► Fase 1 (300ms) + Fase 2 (Continuo)  │
│  5. VibeVoiceClient (WS Stream)──► TTS Server (VibeVoice 0.5B)         │
│  6. Audio Player (rodio)       ──► Reproducción por Altavoz en Vivo 🔊 │
└────────────────────────────────────────────────────────────────────────┘
```

---

## ⚡ Características Clave

* **Pipeline Ultra-Low Latency (~300ms):** Estrategia de 2 fases. La **Fase 1** extrae la primera oración para iniciar la reproducción de voz en ~300ms, mientras la **Fase 2** procesa el resto del texto sin cortes ni amontonamientos.
* **Microservicios Desacoplados:** Delegación pesada de modelos IA a servicios externos (Mac Mini M4 / Servidores dedicados).
* **Auto-Wake-on-Demand (macOS):** Realiza un ping TCP al puerto 22 (SSH) del Mac Mini antes de cada consulta para activar la función *Bonjour Sleep Proxy* por red si el Mac está suspendido.
* **Remuestreo Dinámico de Audio:** Captura a la tasa nativa del micrófono del sistema (44.1kHz / 48kHz, etc.) y realiza un resample dinámico por interpolación lineal a 16kHz Mono al finalizar la grabación (`stop_recording()`) antes de enviarlo al STT.
* **Sanitización de Texto:** Limpieza automática de Markdown (`*`, `**`, `#`) y emojis antes de enviar el texto al TTS para evitar ruidos de lectura.

---

## 📁 Estructura del Código Source (`src/`)

```text
src/
├── main.rs                 # Punto de entrada de la aplicación GUI (eframe / egui)
├── app.rs                  # Máquina de estados global (Idle, Listening, Thinking, Speaking)
├── config.rs               # Carga de variables de entorno (.env)
├── lib.rs                  # Exportación modular de librerías del proyecto
│
├── audio/                  # Módulo de Audio y Reconocimiento de Voz
│   ├── capture.rs          # Grabación de micrófono con cpal y resample a 16kHz
│   └── stt.rs              # Cliente HTTP para SherpaSttClient (Sherpa-ONNX /transcribe)
│
├── brain/                  # Módulo de Inteligencia Artificial (LLM)
│   └── ollama_client.rs    # Cliente HTTP/Streaming para Ollama (/api/chat)
│
├── tts/                    # Módulo de Síntesis de Voz
│   └── vibe_voice.rs       # Cliente WebSocket streaming para VibeVoice (/stream)
│
├── utils/                  # Utilidades y Procesadores Desacoplados
│   └── text_processor.rs   # Splitter de 2 Fases y limpiador de Markdown/Emojis
│
└── bin/                    # Executables independientes para pruebas de integración
    ├── test_mic_pipeline.rs# Demo interactiva completa (Mic -> STT -> LLM -> TTS -> Altavoz)
    ├── test_ollama.rs      # Prueba aislada de conexión con Ollama en el Mac Mini
    ├── test_tts.rs         # Prueba aislada de streaming WebSocket con VibeVoice
    └── test_record_wav.rs  # Prueba aislada de captura de micrófono a archivo WAV
```

---

## 🛠️ Variables de Entorno (`.env`)

Crea un archivo `.env` en la raíz del proyecto basándote en la plantilla `.env.example`:

```env
OLLAMA_URL=http://192.168.1.188:11434
OLLAMA_MODEL=gemma3:4b
MAC_MINI_MAC=1c:f6:4c:36:9c:d6
STT_URL=http://localhost:8001/transcribe
TTS_WS_URL=ws://127.0.0.1:8002/stream
TTS_VOICE=sp-Spk1_man
```

---

## 🚀 Ejecución de Pruebas

Para probar la interacción completa por micrófono e IA en tiempo real:

```bash
cargo run --bin test_mic_pipeline
```
