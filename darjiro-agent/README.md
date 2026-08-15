# Darjiro Agent 🤖 (Orquestador en Rust)

Orquestador principal del **Asistente de Hábitos y Hogar Darjiro**, diseñado para ejecutarse en una **Raspberry Pi 5** con pantalla de 5" (800x480) o en cualquier sistema Linux/macOS.

## 🏗️ Arquitectura del Sistema

```text
┌────────────────────────────────────────────────────────────────────────┐
│                        RASPBERRY PI 5 (la cara)                        │
│                                                                        │
│  1. AudioRecorder (cpal)       ──► Captura Micrófono (16kHz Mono)      │
│  2. SherpaSttClient (HTTP)     ──► STT Server (FastAPI / Sherpa-ONNX)  │
│  3. OllamaClient (HTTP Stream) ──► Mac Mini M4 (Qwen / Gemma 3)        │
│  4. TwoPhaseTextSplitter       ──► Fase 1 (300ms) + Fase 2 (Continuo)  │
│  5. VibeVoiceClient (WS Stream)──► TTS Server (Kokoro ONNX 82M 48kHz)  │
│  6. Audio Player (rodio)       ──► Reproducción a 48kHz Nactivo 🔊     │
│  7. SettingsModal (egui GUI)   ──► Ajustes visuales en settings.json   │
└────────────────────────────────────────────────────────────────────────┘
```

---

## ⚡ Características Clave

* **Pipeline Ultra-Low Latency (~300ms):** Estrategia de 2 fases. La **Fase 1** extrae la primera oración para iniciar la reproducción de voz en ~300ms, mientras la **Fase 2** procesa el resto del texto sin cortes ni amontonamientos.
* **Kokoro TTS 48kHz Nactivo:** Integración streaming con servidor Kokoro ONNX emitiendo a 48,000 Hz nativos para máxima nitidez de audio sin filtros distorsionados.
* **Control de Voz e Idioma desde la GUI:** Ajustes en tiempo real de voz (`bm_george`, `am_adam`, `em_alex`, `af_sky`, `jarvis`), idioma de fonética y modo razonamiento `think` (ON/OFF).
* **Auto-Save de Ajustes (`settings.json`):** Persistencia de configuración gráfica de usuario.
* **Auto-Wake-on-Demand (macOS):** Ping SSH/TCP al Mac Mini antes de cada consulta para activar el equipo en red.

---

## 📁 Estructura del Código Source (`src/`)

```text
src/
├── main.rs                 # Punto de entrada de la aplicación GUI (eframe / egui)
├── app.rs                  # Coordinador de interfaz gráfica egui
├── config.rs               # Carga de variables de entorno (.env) y settings.json
├── lib.rs                  # Exportación modular de librerías del proyecto
│
├── audio/                  # Módulo de Audio y Reproducción
│   ├── capture.rs          # Grabación de micrófono con cpal y resample a 16kHz
│   ├── player.rs           # Reproductor PCM a 48kHz desacoplado con rodio
│   └── stt.rs              # Cliente HTTP para SherpaSttClient (Sherpa-ONNX /transcribe)
│
├── brain/                  # Módulo de Inteligencia Artificial (LLM)
│   └── ollama_client.rs    # Cliente HTTP/Streaming para Ollama (/api/chat) con opción think
│
├── orchestrator/           # Orquestador del Pipeline de Voz
│   └── agent_pipeline.rs   # Pipeline desacoplado (Mic -> STT -> Ollama -> Splitter -> TTS -> Player)
│
├── tts/                    # Módulo de Síntesis de Voz
│   └── vibe_voice.rs       # Cliente WebSocket streaming para Kokoro/VibeVoice (/stream)
│
├── ui/                     # Componentes Visuales de egui
│   ├── avatar.rs           # Avatar animado del agente
│   ├── settings_modal.rs   # Modal táctil de configuración (Voz, Idioma, Think, Probar Voz)
│   ├── theme.rs            # Tema y paleta de colores
│   └── widgets.rs          # Widgets informativos y botones
│
└── utils/                  # Utilidades y Procesadores
    └── text_processor.rs   # Splitter de 2 Fases y limpiador de Markdown/Emojis
```

---

## Configuración (.env)

Copia `.env.example` a `.env` y ajusta las URLs de tus servicios si no los corres en local:

```env
OLLAMA_URL=http://127.0.0.1:11434
OLLAMA_MODEL=gemma3:4b
STT_URL=http://localhost:8001/transcribe
TTS_WS_URL=ws://127.0.0.1:8002/stream
```

> Nota: La voz y el modo de pensamiento (`think`) se configuran y guardan directamente en `settings.json` desde el modal de ajustes de la interfaz.


---

## 🚀 Ejecución de la Aplicación

```bash
cargo run --release
```
