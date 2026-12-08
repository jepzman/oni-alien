"""Voice-over for a short: python3 shorts/_kit/voice.py <slug>
Renders each beat with Kokoro (free, local), joins them with a short gap and writes
out/voice.wav plus out/timeline.json (start/end of every beat, in seconds).
Model files: shorts/_kit/models/kokoro-v1.0.int8.onnx and voices-v1.0.bin
(from github.com/thewh1teagle/kokoro-onnx releases, tag model-files-v1.0)."""
import json, sys, pathlib
import numpy as np, soundfile as sf
from kokoro_onnx import Kokoro

kit = pathlib.Path(__file__).resolve().parent
short = kit.parent / sys.argv[1]
cfg = json.loads((short / "script.json").read_text())
out = short / "out"; (out / "voice").mkdir(parents=True, exist_ok=True)
k = Kokoro(str(kit / "models/kokoro-v1.0.int8.onnx"), str(kit / "models/voices-v1.0.bin"))

audio, beats, t, sr = [], [], 0.0, 24000
lead = 0.3  # a breath of silence before the first word
audio.append(np.zeros(int(lead * sr), dtype=np.float32)); t = lead
for i, b in enumerate(cfg["beats"]):
    a, sr = k.create(b["text"], voice=cfg["voice"], speed=cfg["speed"], lang="en-us")
    a = a.astype(np.float32)
    nz = np.flatnonzero(np.abs(a) > 0.01)  # trim leading/trailing silence
    a = a[max(nz[0] - 600, 0): nz[-1] + 2400]
    sf.write(out / "voice" / f"{i + 1:02d}-{b['scene']}.wav", a, sr)
    dur = len(a) / sr
    beats.append({"scene": b["scene"], "text": b["text"], "start": round(t, 3), "end": round(t + dur, 3)})
    audio.append(a); t += dur
    gap = cfg["gap"] if i < len(cfg["beats"]) - 1 else cfg["tail"]
    audio.append(np.zeros(int(gap * sr), dtype=np.float32)); t += gap

sf.write(out / "voice.wav", np.concatenate(audio), sr)
(out / "timeline.json").write_text(json.dumps({"duration": round(t, 3), "beats": beats}, indent=2))
for b in beats: print(f"{b['start']:6.2f}–{b['end']:6.2f}  {b['scene']}")
print(f"total {t:.2f} s")
