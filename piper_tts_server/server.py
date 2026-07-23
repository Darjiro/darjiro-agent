import asyncio
import io
import os
import glob
from pathlib import Path
from typing import Dict, Optional
import numpy as np
import wave
import soundfile as sf

from fastapi import FastAPI, Response, WebSocket
from starlette.websockets import WebSocketDisconnect, WebSocketState
from pydantic import BaseModel
import uvicorn

# Intentar importar piper
try:
    from piper import PiperVoice
except ImportError:
    PiperVoice = None

app = FastAPI(title="Piper TTS Streaming Server for Darjiro Agent")

MODELS_DIR = Path("./models")
VOICE_CACHE: Dict[str, object] = {}

def get_piper_voice(model_name: Optional[str] = None):
    MODELS_DIR.mkdir(exist_ok=True)
    
    # Buscar el primer archivo .onnx en ./models si no se especifica modelo
    onnx_files = list(MODELS_DIR.glob("*.onnx"))
    
    selected_onnx = None
    if model_name:
        candidate = MODELS_DIR / f"{model_name}.onnx"
        if candidate.exists():
            selected_onnx = candidate
            
    if not selected_onnx and onnx_files:
        selected_onnx = onnx_files[0]

    if not selected_onnx:
        raise RuntimeError("No se encontraron modelos .onnx en la carpeta ./models")

    model_key = selected_onnx.stem
    if model_key not in VOICE_CACHE:
        print(f"[PIPER SERVER] Cargando modelo en memoria: {selected_onnx.name}...")
        voice = PiperVoice.load(str(selected_onnx))
        VOICE_CACHE[model_key] = voice

    return VOICE_CACHE[model_key]

class TextRequest(BaseModel):
    text: str
    voice: Optional[str] = None

@app.get("/voices")
def list_voices():
    MODELS_DIR.mkdir(exist_ok=True)
    voices = [p.stem for p in MODELS_DIR.glob("*.onnx")]
    return {"voices": sorted(voices)}

@app.post("/tts")
@app.post("/synthesize")
def synthesize(request: TextRequest):
    try:
        voice = get_piper_voice(request.voice)
    except Exception as e:
        return Response(content=str(e), status_code=400)

    audio_chunks = []
    for chunk in voice.synthesize(request.text.strip()):
        audio_chunks.append(chunk.audio_int16_bytes)

    full_audio_bytes = b"".join(audio_chunks)
    audio_array = np.frombuffer(full_audio_bytes, dtype=np.int16)

    buffer = io.BytesIO()
    sf.write(buffer, audio_array, voice.config.sample_rate, format='WAV')
    buffer.seek(0)

    return Response(content=buffer.read(), media_type="audio/wav")

@app.websocket("/stream")
async def websocket_stream(ws: WebSocket) -> None:
    await ws.accept()
    text = ws.query_params.get("text", "")
    voice_param = ws.query_params.get("voice")

    if not text.strip():
        await ws.close(code=1000, reason="Empty text")
        return

    try:
        voice = get_piper_voice(voice_param)
    except Exception as e:
        print(f"[PIPER ERROR] {e}")
        await ws.close(code=1008, reason=str(e))
        return

    try:
        # Piper genera chunks de audio nativo (sample_rate generalmente 22050Hz o 16000Hz)
        # Transmitimos trozo a trozo los bytes PCM16 en tiempo real por el WebSocket
        for chunk in voice.synthesize(text.strip()):
            if ws.client_state != WebSocketState.CONNECTED:
                break
            await ws.send_bytes(chunk.audio_int16_bytes)
            # Pequeño micro-sleep para ceder control en el loop asíncrono
            await asyncio.sleep(0.001)

    except WebSocketDisconnect:
        print("[PIPER WS] Cliente desconectado")
    except Exception as e:
        print(f"[PIPER ERROR STREAMING] {e}")
    finally:
        try:
            if ws.client_state == WebSocketState.CONNECTED:
                await ws.close()
        except Exception:
            pass

if __name__ == "__main__":
    uvicorn.run(app, host="0.0.0.0", port=8002)
