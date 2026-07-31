from contextlib import asynccontextmanager
import asyncio
import gc
import os
import tempfile
import time
from typing import Optional
from fastapi import FastAPI, File, Form, UploadFile
from fastapi.responses import JSONResponse
import torch
import whisper

MODELS_DIR = os.path.join(os.path.dirname(__file__), "models")
MODEL_NAME = os.getenv("WHISPER_MODEL", "large-v3-turbo")

# Estado global del modelo
model: Optional[whisper.Whisper] = None
last_active_time: float = 0.0
keep_alive_seconds: float = 300.0  # 5 minutos por defecto

def get_optimal_device():
    if torch.cuda.is_available():
        return "cuda", True
    elif hasattr(torch.backends, "mps") and torch.backends.mps.is_available():
        return "mps", False  # MPS usa FP32 en Whisper para máxima estabilidad
    else:
        return "cpu", False

DEVICE, USE_FP16 = get_optimal_device()

def load_model_if_needed():
    global model
    if model is None:
        print(f"[STT Server] 🔄 Cargando modelo '{MODEL_NAME}' en GPU/Dispositivo '{DEVICE}'...")
        start_t = time.time()
        model = whisper.load_model(MODEL_NAME, device=DEVICE, download_root=MODELS_DIR)
        print(f"[STT Server] ✅ Modelo cargado en {time.time() - start_t:.2f}s.")

def unload_model():
    global model
    if model is not None:
        print(f"[STT Server] 💤 Inactividad alcanzada. Descargando modelo de la memoria...")
        model = None
        gc.collect()
        if torch.cuda.is_available():
            torch.cuda.empty_cache()
        print(f"[STT Server] 🧹 Memoria RAM/VRAM liberada 100%.")

async def auto_unload_checker():
    global last_active_time, keep_alive_seconds
    while True:
        await asyncio.sleep(10)
        if model is not None and keep_alive_seconds > 0:
            elapsed = time.time() - last_active_time
            if elapsed >= keep_alive_seconds:
                unload_model()

@asynccontextmanager
async def lifespan(app: FastAPI):
    # Código al iniciar el servidor
    cleanup_task = asyncio.create_task(auto_unload_checker())
    print(f"[STT Server] Servidor listo (Model Lazy Loading, keep_alive por defecto: {keep_alive_seconds}s)")
    yield
    # Código al apagar el servidor
    cleanup_task.cancel()
    unload_model()

app = FastAPI(title="Whisper STT Server con Auto-Unload", lifespan=lifespan)

@app.post("/transcribe")
async def transcribe_audio(
    file: UploadFile = File(...),
    keep_alive: Optional[float] = Form(None)
):
    global last_active_time, keep_alive_seconds
    try:
        if keep_alive is not None:
            keep_alive_seconds = keep_alive

        # Cargar el modelo solo si no está en memoria
        load_model_if_needed()
        last_active_time = time.time()

        with tempfile.NamedTemporaryFile(delete=False, suffix=".wav") as temp_audio:
            content = await file.read()
            temp_audio.write(content)
            temp_path = temp_audio.name

        # 1. Cargar mel spectrogram y detectar el idioma forzando la elección entre 'es' e 'en'
        audio = whisper.load_audio(temp_path)
        audio = whisper.pad_or_trim(audio)
        mel = whisper.log_mel_spectrogram(audio, n_mels=model.dims.n_mels).to(model.device)

        _, probs = model.detect_language(mel)
        prob_es = probs.get("es", 0.0)
        prob_en = probs.get("en", 0.0)

        # Elegir estrictamente entre Español e Inglés según cuál probabilidad sea mayor
        detected_lang = "es" if prob_es >= prob_en else "en"
        print(f"[STT] Idioma detectado estrictamente (es={prob_es:.2f}, en={prob_en:.2f}) -> Usando '{detected_lang}'")

        # 2. Transcribir literalmente (task='transcribe') en el idioma detectado
        result = model.transcribe(
            temp_path,
            fp16=USE_FP16,
            language=detected_lang,
            task="transcribe"
        )
        text = result.get("text", "").strip()

        if os.path.exists(temp_path):
            os.remove(temp_path)

        last_active_time = time.time()
        print(f"[STT] Transcrito: '{text}' (Próximo unload en {keep_alive_seconds}s)")
        return JSONResponse(content={"text": text, "keep_alive": keep_alive_seconds})

    except Exception as e:
        print(f"[STT Error]: {e}")
        return JSONResponse(status_code=500, content={"error": str(e)})

if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8001)
