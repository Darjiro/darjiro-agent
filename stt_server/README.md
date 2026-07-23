# STT Server (Sherpa-ONNX)

Servidor ultra ligero de reconocimiento de voz (Speech-to-Text) en español basado en FastAPI y Sherpa-ONNX.

## 🚀 Requisitos previos

- [`uv`](https://github.com/astral-sh/uv) (Recomendado para gestionar entornos virtuales y dependencias ultrarrápidas)

## 📦 Instalación desde cero con `uv`

1. **Clonar e ingresar al directorio:**
   ```bash
   cd stt_server
   ```

2. **Crear e inicializar el entorno virtual con Python 3.11 usando `uv`:**
   ```bash
   uv venv --python 3.11
   source .venv/bin/activate
   ```

3. **Instalar dependencias con `uv`:**
   ```bash
   uv pip install fastapi uvicorn soundfile sherpa-onnx huggingface_hub
   ```

4. **Descargar el modelo en español de Sherpa-ONNX:**
   El modelo utilizado es [`csukuangfj/sherpa-onnx-streaming-zipformer-es-kroko-2025-08-06`](https://huggingface.co/csukuangfj/sherpa-onnx-streaming-zipformer-es-kroko-2025-08-06).

   Descárgalo automáticamente a la carpeta `./modelo_es`:
   ```bash
   uv run huggingface-cli download csukuangfj/sherpa-onnx-streaming-zipformer-es-kroko-2025-08-06 --local-dir ./modelo_es
   ```

   *O descargar manualmente los archivos a la carpeta `./modelo_es/`: `tokens.txt`, `encoder.onnx`, `decoder.onnx` y `joiner.onnx` desde HuggingFace.*

## 🏁 Ejecución

Para iniciar el servidor en el puerto `8001`:

```bash
python server.py
```

## 📡 Endpoints

### Transcribir Audio (`POST /transcribe`)

Envía un archivo de audio (WAV, MP3, OGG, etc.):

```bash
curl -X POST "http://localhost:8001/transcribe" \
     -F "file=@/ruta/a/tu_audio.wav"
```

**Respuesta JSON:**
```json
{
  "text": "hola esto es una prueba de transcripcion"
}
```
