import asyncio
import io
import os
from pathlib import Path
from typing import Dict, Optional

# Configurar directorio local ./models para guardar el modelo kokoro y sus voces
MODELS_DIR = Path(__file__).parent / "models"
MODELS_DIR.mkdir(exist_ok=True)
os.environ["HF_HOME"] = str(MODELS_DIR)
os.environ["TORCH_HOME"] = str(MODELS_DIR)

import numpy as np
import soundfile as sf
import torch

from fastapi import FastAPI, Response, WebSocket
from starlette.websockets import WebSocketDisconnect, WebSocketState
from pydantic import BaseModel
import uvicorn

try:
    from kokoro import KPipeline
except ImportError:
    KPipeline = None

VOICES_DIR = Path(__file__).parent / "voices"

BLENDED_VOICES: Dict[str, torch.Tensor] = {}

def blend_voices(voice_names: list[str], weights: list[float]) -> torch.Tensor:
    if len(voice_names) != len(weights):
        raise ValueError("voice_names and weights must have the same length")
    tensors = []
    for name in voice_names:
        path = VOICES_DIR / f"{name}.pt"
        if not path.exists():
            raise FileNotFoundError(f"Voice file not found: {path}")
        tensors.append(torch.load(path, weights_only=True))
    total = sum(weights)
    blended = sum(w * t for w, t in zip(weights, tensors)) / total
    return blended

def get_jarvis_voice() -> torch.Tensor:
    if "jarvis" not in BLENDED_VOICES:
        BLENDED_VOICES["jarvis"] = blend_voices(
            ["em_alex", "am_adam"],
            [0.5, 0.5]
        )
    return BLENDED_VOICES["jarvis"]

app = FastAPI(title="Kokoro TTS Streaming Server for Darjiro Agent")

SAMPLE_RATE = 24000

VOICES = {
    "es": ["ef_dora", "em_alex", "em_santa"],
    "en": [
        "af_heart", "af_bella", "af_nicole", "af_sarah", "af_sky",
        "am_adam", "am_michael",
        "bf_emma", "bf_isabella",
        "bm_george", "bm_lewis"
    ],
}

PIPELINES: Dict[str, KPipeline] = {}

def get_pipeline(lang_code: str = "e") -> KPipeline:
    clean_lang = lang_code.lower().strip()
    # Traducir códigos manteniendo la fonética nativa que te funcionaba antes
    if clean_lang in ["es", "e"]:
        target_lang = "e"  # Fonética en español
    elif clean_lang in ["en", "a"]:
        target_lang = "a"  # Fonética en inglés americano
    elif clean_lang == "b":
        target_lang = "b"  # Fonética en inglés británico
    else:
        target_lang = "e"

    if target_lang not in PIPELINES:
        print(f"[KOKORO] Cargando pipeline fonético para lang='{target_lang}'...")
        PIPELINES[target_lang] = KPipeline(lang_code=target_lang)
    return PIPELINES[target_lang]

class TextRequest(BaseModel):
    text: str
    voice: Optional[str] = "bm_george"
    speed: Optional[float] = 1.0
    lang: Optional[str] = "e"

@app.get("/voices")
def list_voices():
    all_voices = []
    for lang, voices in VOICES.items():
        all_voices.extend(voices)
    return {"voices": sorted(all_voices)}

@app.post("/tts")
def synthesize(request: TextRequest):
    voice = request.voice or "bm_george"
    lang_code = request.lang or "e"
    print(f"[DEBUG] voice={repr(voice)}, lang_code={lang_code}, text={repr(request.text[:30])}")

    is_blended = voice == "jarvis"

    try:
        pipeline = get_pipeline(lang_code)
    except Exception as e:
        return Response(content=f"Error loading pipeline: {e}", status_code=500)

    voice_tensor = get_jarvis_voice() if is_blended else voice

    audio_chunks = []
    for _, _, audio in pipeline(request.text, voice=voice_tensor, speed=request.speed):
        if audio is not None and len(audio) > 0:
            if hasattr(audio, "detach"):
                audio = audio.detach().cpu().numpy()
            audio_chunks.append(np.asarray(audio))

    if not audio_chunks:
        return Response(content="No audio generated", status_code=422)

    full_audio = np.concatenate(audio_chunks)
    full_audio = np.clip(full_audio, -1.0, 1.0)
    audio_int16 = (full_audio * 32767).astype(np.int16)

    buffer = io.BytesIO()
    sf.write(buffer, audio_int16, SAMPLE_RATE, format='WAV')
    buffer.seek(0)

    return Response(content=buffer.read(), media_type="audio/wav")

@app.websocket("/stream")
async def websocket_stream(ws: WebSocket) -> None:
    await ws.accept()
    text = ws.query_params.get("text", "")
    voice_param = ws.query_params.get("voice")
    speed_param = ws.query_params.get("speed")
    lang_param = ws.query_params.get("lang") or ws.query_params.get("lang_code")

    voice = voice_param or "bm_george"
    lang_code = lang_param or "e"
    is_blended = voice == "jarvis"

    try:
        speed = float(speed_param) if speed_param else 1.0
    except ValueError:
        speed = 1.0

    if not text.strip():
        await ws.close(code=1000, reason="Empty text")
        return

    try:
        pipeline = get_pipeline(lang_code)
    except Exception as e:
        print(f"[KOKORO ERROR] {e}")
        await ws.close(code=1008, reason=str(e))
        return

    voice_tensor = get_jarvis_voice() if is_blended else voice

    try:
        loop = asyncio.get_event_loop()

        def resample_24k_to_48k(audio_np: np.ndarray) -> np.ndarray:
            if len(audio_np) == 0:
                return audio_np
            x_old = np.arange(len(audio_np))
            x_new = np.linspace(0, len(audio_np) - 1, len(audio_np) * 2)
            audio_48k = np.interp(x_new, x_old, audio_np)
            fade_len = min(480, len(audio_48k) // 10)
            if fade_len > 0:
                audio_48k[:fade_len] *= np.linspace(0.0, 1.0, fade_len)
                audio_48k[-fade_len:] *= np.linspace(1.0, 0.0, fade_len)
            return audio_48k

        def generate_chunks():
            chunks = []
            for _, _, audio in pipeline(text, voice=voice_tensor, speed=speed):
                if audio is not None and len(audio) > 0:
                    if hasattr(audio, "detach"):
                        audio = audio.detach().cpu().numpy()
                    audio_np = np.asarray(audio)
                    audio_np = np.clip(audio_np, -1.0, 1.0)
                    audio_48k = resample_24k_to_48k(audio_np)
                    audio_int16 = (audio_48k * 32767).astype(np.int16)
                    chunks.append(audio_int16.tobytes())
            return chunks

        chunks = await loop.run_in_executor(None, generate_chunks)

        for chunk in chunks:
            if ws.client_state != WebSocketState.CONNECTED:
                break
            await ws.send_bytes(chunk)
            await asyncio.sleep(0.001)

    except WebSocketDisconnect:
        print("[KOKORO WS] Cliente desconectado")
    except Exception as e:
        print(f"[KOKORO ERROR STREAMING] {e}")
    finally:
        try:
            if ws.client_state == WebSocketState.CONNECTED:
                await ws.close()
        except Exception:
            pass

if __name__ == "__main__":
    uvicorn.run(app, host="0.0.0.0", port=8002)
