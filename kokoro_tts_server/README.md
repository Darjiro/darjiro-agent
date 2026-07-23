# Kokoro TTS Server (Streaming en tiempo real para Darjiro Agent)

Servidor basado en **Kokoro-82M**, **FastAPI** y **WebSocket** compatible con el cliente Rust de Darjiro Agent.

## Ventajas sobre Piper

- **Sample rate 24000 Hz** (igual que VibeVoice, sin cambios en el player)
- **Calidad superior** - 82M parámetros vs 15-28M de Piper
- **Descarga automática** - No hay que descargar modelos manualmente
- **Voces en español** - ef_dora, em_alex, em_santa

## Requisitos previos

1. **Crear entorno virtual:**
   ```bash
   cd kokoro_tts_server
   uv venv --python 3.11
   source .venv/bin/activate
   ```

2. **Instalar dependencias del sistema (espeak-ng):**
   ```bash
   # Ubuntu/Debian
   sudo apt-get install -y espeak-ng

   # macOS
   brew install espeak-ng
   ```

3. **Instalar dependencias Python:**
   ```bash
   uv pip install kokoro fastapi uvicorn numpy soundfile websockets
   ```

## Ejecución

```bash
uv run python server.py
```

El servidor iniciará en el puerto `8002`.

## Voces disponibles

### Español (lang_code='e')
- `ef_dora` - Femenina
- `em_alex` - Masculina
- `em_santa` - Masculina

### Inglés (lang_code='a'/'b')
- `af_heart`, `af_bella`, `af_nicole`, `af_sarah`, `af_sky`
- `am_adam`, `am_michael`
- `bf_emma`, `bf_isabella`
- `bm_george`, `bm_lewis`

## API

| Ruta | Método | Descripción |
|------|--------|-------------|
| `/voices` | GET | Lista voces disponibles |
| `/tts` | POST | Síntesis completa, retorna WAV |
| `/synthesize` | POST | Alias de /tts |
| `/stream` | WebSocket | Streaming en tiempo real |

## Ejemplo de uso

```bash
# Probar POST /tts
curl -X POST http://localhost:8002/tts \
  -H "Content-Type: application/json" \
  -d '{"text": "Hola, soy tu asistente", "voice": "ef_dora"}' \
  --output test.wav
```
