import io
import copy
import threading
import torch
import numpy as np
import soundfile as sf
import uvicorn
from fastapi import FastAPI, Response
from pydantic import BaseModel

# --- 1. PARCHE PARA HUGGING FACE ---
# Inyectamos exist_ok=True para evitar el colapso por las dobles importaciones de VibeVoice
from transformers.models.auto.auto_factory import _BaseAutoModelClass
from transformers.models.auto.configuration_auto import AutoConfig

_orig_model_reg = _BaseAutoModelClass.register
@classmethod
def _safe_model_reg(cls, config_class, model_class, exist_ok=False):
    _orig_model_reg.__func__(cls, config_class, model_class, exist_ok=True)
_BaseAutoModelClass.register = _safe_model_reg

_orig_conf_reg = AutoConfig.register
@classmethod
def _safe_conf_reg(cls, key, value, exist_ok=False):
    _orig_conf_reg.__func__(cls, key, value, exist_ok=True)
AutoConfig.register = _safe_conf_reg
# -----------------------------------

# 2. Importaciones de HuggingFace y VibeVoice (ahora seguras)
from transformers.cache_utils import DynamicCache
from transformers.modeling_outputs import BaseModelOutputWithPast
from vibevoice.modular.modeling_vibevoice_streaming_inference import VibeVoiceStreamingForConditionalGenerationInference
from vibevoice.processor.vibevoice_streaming_processor import VibeVoiceStreamingProcessor
from vibevoice.modular.streamer import AudioStreamer

app = FastAPI()

# Configuración básica
MODEL_PATH = "microsoft/VibeVoice-Realtime-0.5B"
DEVICE = "cuda" if torch.cuda.is_available() else "cpu"
VOICE_FILE = "./voces/en-Carter_man.pt" # Voz por defecto existente en la carpeta ./voces

print("Cargando modelo...")
processor = VibeVoiceStreamingProcessor.from_pretrained(MODEL_PATH)
model = VibeVoiceStreamingForConditionalGenerationInference.from_pretrained(
    MODEL_PATH,
    torch_dtype=torch.float32 if DEVICE != "cuda" else torch.bfloat16,
    device_map=DEVICE,
    attn_implementation="sdpa"
)
model.eval()

# Configurar el scheduler optimizado de VibeVoice
model.model.noise_scheduler = model.model.noise_scheduler.from_config(
    model.model.noise_scheduler.config,
    algorithm_type="sde-dpmsolver++",
    beta_schedule="squaredcos_cap_v2",
)
model.set_ddpm_inference_steps(num_steps=5)

from pathlib import Path
from typing import Dict, Optional

# Cargar catálogo de voces disponibles
VOICES_DIR = Path("./voces")
VOICE_CACHE: Dict[str, object] = {}

def get_voice_prompt(voice_name: Optional[str] = None):
    # Si no se especifica o no existe, usar por defecto
    if not voice_name or not (VOICES_DIR / f"{voice_name}.pt").exists():
        voice_name = "sp-Spk0_woman" if (VOICES_DIR / "sp-Spk0_woman.pt").exists() else "en-Carter_man"
    
    if voice_name not in VOICE_CACHE:
        file_path = VOICES_DIR / f"{voice_name}.pt"
        print(f"Cargando voz en caché: {voice_name}...")
        with torch.serialization.safe_globals([BaseModelOutputWithPast, DynamicCache]):
            VOICE_CACHE[voice_name] = torch.load(file_path, map_location=DEVICE, weights_only=False)
            
    return VOICE_CACHE[voice_name]

class TextRequest(BaseModel):
    text: str
    voice: Optional[str] = "sp-Spk0_woman"  # Ejemplos: "sp-Spk0_woman", "sp-Spk1_man", "en-Carter_man"

@app.get("/voices")
def list_voices():
    voices = [p.stem for p in VOICES_DIR.glob("*.pt")]
    return {"voices": sorted(voices)}

import asyncio
from fastapi import FastAPI, Response, WebSocket
from starlette.websockets import WebSocketDisconnect, WebSocketState

def chunk_to_pcm16(chunk: np.ndarray) -> bytes:
    chunk = np.clip(chunk, -1.0, 1.0)
    pcm = (chunk * 32767.0).astype(np.int16)
    return pcm.tobytes()

@app.post("/tts")
@app.post("/synthesize")
def synthesize(request: TextRequest):
    voice_prompt = get_voice_prompt(request.voice)
    
    inputs = processor.process_input_with_cached_prompt(
        text=request.text.strip(),
        cached_prompt=voice_prompt,
        padding=True,
        return_tensors="pt",
        return_attention_mask=True
    )
    inputs = {k: v.to(DEVICE) if hasattr(v, "to") else v for k, v in inputs.items()}

    audio_streamer = AudioStreamer(batch_size=1, stop_signal=None, timeout=None)

    def generate_audio():
        model.generate(
            **inputs,
            max_new_tokens=None,
            cfg_scale=1.5,
            tokenizer=processor.tokenizer,
            audio_streamer=audio_streamer,
            refresh_negative=True,
            all_prefilled_outputs=copy.deepcopy(voice_prompt)
        )
        audio_streamer.end()

    t = threading.Thread(target=generate_audio)
    t.start()

    chunks = []
    for chunk in audio_streamer.get_stream(0):
        if torch.is_tensor(chunk):
            chunk = chunk.detach().to(torch.float32).cpu().numpy()
        chunks.append(chunk.flatten())

    t.join()

    full_audio = np.concatenate(chunks)
    peak = np.max(np.abs(full_audio))
    if peak > 1.0:
        full_audio = full_audio / peak

    buffer = io.BytesIO()
    sf.write(buffer, full_audio, 24000, format='WAV')
    buffer.seek(0)

    return Response(content=buffer.read(), media_type="audio/wav")

@app.websocket("/stream")
async def websocket_stream(ws: WebSocket) -> None:
    await ws.accept()
    text = ws.query_params.get("text", "")
    voice_param = ws.query_params.get("voice")
    cfg_param = ws.query_params.get("cfg")
    
    try:
        cfg_scale = float(cfg_param) if cfg_param is not None else 1.5
    except ValueError:
        cfg_scale = 1.5

    if not text.strip():
        await ws.close(code=1000, reason="Empty text")
        return

    voice_prompt = get_voice_prompt(voice_param)

    inputs = processor.process_input_with_cached_prompt(
        text=text.strip(),
        cached_prompt=voice_prompt,
        padding=True,
        return_tensors="pt",
        return_attention_mask=True
    )
    inputs = {k: v.to(DEVICE) if hasattr(v, "to") else v for k, v in inputs.items()}

    stop_event = threading.Event()
    audio_streamer = AudioStreamer(batch_size=1, stop_signal=None, timeout=None)

    def generate_audio():
        try:
            model.generate(
                **inputs,
                max_new_tokens=None,
                cfg_scale=cfg_scale,
                tokenizer=processor.tokenizer,
                audio_streamer=audio_streamer,
                stop_check_fn=stop_event.is_set,
                refresh_negative=True,
                all_prefilled_outputs=copy.deepcopy(voice_prompt)
            )
        except Exception as exc:
            audio_streamer.end()

    t = threading.Thread(target=generate_audio)
    t.start()

    sentinel = object()
    stream_iter = audio_streamer.get_stream(0)

    try:
        while ws.client_state == WebSocketState.CONNECTED:
            chunk = await asyncio.to_thread(next, stream_iter, sentinel)
            if chunk is sentinel:
                break
            if torch.is_tensor(chunk):
                chunk = chunk.detach().to(torch.float32).cpu().numpy()
            
            pcm_bytes = chunk_to_pcm16(chunk.flatten())
            await ws.send_bytes(pcm_bytes)
    except WebSocketDisconnect:
        stop_event.set()
    except Exception as e:
        stop_event.set()
    finally:
        stop_event.set()
        audio_streamer.end()
        t.join()
        try:
            if ws.client_state == WebSocketState.CONNECTED:
                await ws.close()
        except Exception:
            pass

if __name__ == "__main__":
    uvicorn.run(app, host="0.0.0.0", port=8002)
