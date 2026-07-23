# Piper TTS Server (Streaming en tiempo real para Darjiro Agent)

Servidor ligero y de ultra-baja latencia basado en **Piper TTS**, **FastAPI** y **WebSocket** compatible con el cliente Rust de Darjiro Agent.

## 🚀 Requisitos previos y entorno

1. **Crear e inicializar el entorno virtual con Python 3.11:**
   ```bash
   cd piper_tts_server
   uv venv --python 3.11
   source .venv/bin/activate
   ```

2. **Instalar dependencias de Piper y FastAPI:**
   ```bash
   uv pip install piper-tts fastapi uvicorn numpy soundfile huggingface_hub
   ```

3. **Descargar voces oficiales en español e inglés:**
   ```bash
   mkdir -p models

   # Voz en Español (Davefx - Hombre neutro/asistente)
   uv run huggingface-cli download rhasspy/piper-voices --include "es/es_ES/davefx/medium/*" --local-dir ./tmp_models
   mv ./tmp_models/es/es_ES/davefx/medium/* ./models/
   rm -rf ./tmp_models
   ```

## 🏁 Ejecución

```bash
uv run python server.py
```

El servidor iniciará en el puerto `8002` (idéntico al endpoint `/stream` de WebSocket de Darjiro).
