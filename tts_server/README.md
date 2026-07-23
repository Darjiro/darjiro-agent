# TTS Server (VibeVoice Realtime)

Servidor ligero y optimizado de síntesis de voz (Text-to-Speech) en tiempo real basado en Microsoft VibeVoice (`VibeVoice-Realtime-0.5B`), FastAPI y PyTorch.

## 🚀 Requisitos previos

- [`uv`](https://github.com/astral-sh/uv) (Gestor de entornos y paquetes ultrarrápido)
- GPU NVIDIA con soporte CUDA (Recomendado) o CPU.

## 📦 Instalación desde cero con `uv`

1. **Clonar e ingresar al directorio:**
   ```bash
   cd tts_server
   ```

2. **Crear e inicializar el entorno virtual con Python 3.11 usando `uv`:**
   ```bash
   uv venv --python 3.11
   source .venv/bin/activate
   ```

3. **Instalar dependencias con `uv`:**
   ```bash
   # Instalar PyTorch con CUDA (o versión CPU si no tienes GPU)
   uv pip install torch torchvision torchaudio --index-url https://download.pytorch.org/whl/cu121

   # Instalar dependencias del servidor y HuggingFace Hub
   uv pip install fastapi uvicorn soundfile numpy "transformers>=4.51.3,<5.0.0" diffusers accelerate pydantic huggingface_hub
   ```

4. **Descargar los presets de voz (`.pt`):**
   Descarga el paquete oficial de voces de VibeVoice a la carpeta `./voces`:
   ```bash
   mkdir -p voces

   # Descargar voces con huggingface-cli
   uv run huggingface-cli download microsoft/VibeVoice-Realtime-0.5B --include "voices/streaming_model/*.pt" --local-dir ./tmp_voices

   # Mover las voces a ./voces/ y limpiar
   mv ./tmp_voices/voices/streaming_model/*.pt ./voces/
   rm -rf ./tmp_voices
   ```

## 🏁 Ejecución

Para iniciar el servidor en el puerto `8002`:

```bash
uv run python server.py
```
*(El modelo `microsoft/VibeVoice-Realtime-0.5B` se descargará automáticamente desde HuggingFace la primera vez que arranques el servidor).*

## 📡 Endpoints

### 1. Listar voces disponibles (`GET /voices`)
```bash
curl http://localhost:8002/voices
```

### 2. Sintetizar Audio HTTP (`POST /synthesize` o `POST /tts`)
Devuelve un archivo de audio WAV completo:
```bash
curl -X POST "http://localhost:8002/synthesize" \
     -H "Content-Type: application/json" \
     -d '{"text": "Hola, este es un mensaje de prueba con voz en español.", "voice": "sp-Spk0_woman"}' \
     --output salida.wav
```

### 3. Transmisión en Tiempo Real por WebSocket (`WS /stream`)
Conéctate por WebSocket para recibir fragmentos de audio PCM 16-bit (24000Hz) en tiempo real:

**URL de conexión:**
`ws://localhost:8002/stream?text=Hola%20mundo&voice=sp-Spk0_woman`

**Ejemplo JavaScript:**
```javascript
const ws = new WebSocket("ws://localhost:8002/stream?text=Hola%20mundo&voice=sp-Spk0_woman");
ws.binaryType = "arraybuffer";

ws.onmessage = (event) => {
    const pcmChunks = new Int16Array(event.data);
    // Reproducir pcmChunks en Web Audio API
};
```

## 📄 Licencia y Atribución
Basado en [VibeVoice de Microsoft](https://github.com/microsoft/VibeVoice) bajo la licencia **MIT License**.
