import io
import soundfile as sf
import sherpa_onnx
import uvicorn
from fastapi import FastAPI, UploadFile

app = FastAPI()

# Usar OnlineRecognizer para modelos de streaming
recognizer = sherpa_onnx.OnlineRecognizer.from_transducer(
    tokens="./modelo_es/tokens.txt",
    encoder="./modelo_es/encoder.onnx",
    decoder="./modelo_es/decoder.onnx",
    joiner="./modelo_es/joiner.onnx",
    num_threads=4,
    sample_rate=16000,
    feature_dim=80,
)

@app.post("/transcribe")
async def transcribe(file: UploadFile):
    audio_bytes = await file.read()
    data, sample_rate = sf.read(io.BytesIO(audio_bytes), dtype="float32")

    if len(data.shape) > 1:
        data = data[:, 0]

    stream = recognizer.create_stream()
    stream.accept_waveform(sample_rate, data.tolist())
    stream.input_finished()

    while recognizer.is_ready(stream):
        recognizer.decode_stream(stream)

    return {"text": recognizer.get_result(stream)}

if __name__ == "__main__":
    uvicorn.run(app, host="0.0.0.0", port=8001)
