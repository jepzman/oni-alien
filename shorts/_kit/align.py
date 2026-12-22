"""Word timings + captions for a short: python3 shorts/_kit/align.py <slug>
Kokoro gives audio only, so the timings are measured from the audio:
  1. split each beat into phrases at punctuation;
  2. find the pauses in that beat's audio and match one to each phrase break;
  3. inside a phrase, share its speaking time between words by their number of phonemes.
Writes out/words.json (absolute word times) and out/<slug>.srt (caption chunks)."""
import json, re, sys, pathlib
import numpy as np, soundfile as sf
from kokoro_onnx import Kokoro

kit = pathlib.Path(__file__).resolve().parent
short = kit.parent / sys.argv[1]; out = short / "out"
tl = json.loads((out / "timeline.json").read_text())
k = Kokoro(str(kit / "models/kokoro-v1.0.int8.onnx"), str(kit / "models/voices-v1.0.bin"))
HOP = 0.01

def phon(word):
    w = re.sub(r"[^\w'’-]", "", word)
    return max(1, len(re.sub(r"[ˈˌː\s]", "", k.tokenizer.phonemize(w, "en-us")))) if w else 1

def pauses(a, sr):
    """(start, end) of silent stretches ≥ 80 ms, in seconds."""
    h = int(sr * HOP); n = len(a) // h
    rms = np.sqrt(np.mean(a[: n * h].reshape(n, h) ** 2, axis=1) + 1e-12)
    db = 20 * np.log10(rms / rms.max())
    quiet = db < -32
    out, s = [], None
    for i, q in enumerate(quiet):
        if q and s is None: s = i
        if not q and s is not None:
            if i - s >= 8: out.append((s * HOP, i * HOP))
            s = None
    return out, quiet

def speech_bounds(quiet):
    idx = np.flatnonzero(~quiet)
    return idx[0] * HOP, (idx[-1] + 1) * HOP

result = []
for i, b in enumerate(tl["beats"]):
    a, sr = sf.read(out / "voice" / f"{i + 1:02d}-{b['scene']}.wav")
    words = b["text"].split()
    # phrases: break after a word ending in punctuation
    phrases, cur = [], []
    for w in words:
        cur.append(w)
        if re.search(r"[,.?!;:]$", w): phrases.append(cur); cur = []
    if cur: phrases.append(cur)
    gaps, quiet = pauses(a, sr)
    s0, s1 = speech_bounds(quiet)
    inner = [g for g in gaps if g[0] > s0 + 0.05 and g[1] < s1 - 0.05]
    # expected break positions from phoneme share; then an ordered best match of breaks to pauses
    weights = [sum(phon(w) + 1 for w in ph) for ph in phrases]
    cum = np.cumsum(weights) / sum(weights)
    est = [s0 + (s1 - s0) * c for c in cum[:-1]]
    mid = [(g[0] + g[1]) / 2 for g in inner]
    nb, ng = len(est), len(inner)
    MISS_BREAK, MISS_PAUSE = 0.45, 0.8  # a real pause nearly always marks punctuation
    D = np.full((nb + 1, ng + 1), np.inf); D[0, 0] = 0; back_ = {}
    for x in range(nb + 1):
        for y in range(ng + 1):
            if x == y == 0: continue
            opts = []
            if x and y: opts.append((D[x - 1, y - 1] + abs(est[x - 1] - mid[y - 1]), (x - 1, y - 1, "m")))
            if x: opts.append((D[x - 1, y] + MISS_BREAK, (x - 1, y, "b")))
            if y: opts.append((D[x, y - 1] + MISS_PAUSE, (x, y - 1, "p")))
            D[x, y], back_[(x, y)] = min(opts, key=lambda o: o[0])
    match = [None] * nb; x, y = nb, ng
    while (x, y) != (0, 0):
        px, py, kind = back_[(x, y)]
        if kind == "m": match[x - 1] = inner[y - 1]
        x, y = px, py
    # unmatched breaks: place by phoneme share between the nearest matched neighbours
    breaks = []
    for j in range(nb):
        if match[j]: breaks.append(match[j]); continue
        lo = max([i for i in range(j) if match[i]], default=None); hi = min([i for i in range(j + 1, nb) if match[i]], default=None)
        t_lo, c_lo = (match[lo][1], cum[lo]) if lo is not None else (s0, 0.0)
        t_hi, c_hi = (match[hi][0], cum[hi]) if hi is not None else (s1, 1.0)
        t = t_lo + (t_hi - t_lo) * (cum[j] - c_lo) / (c_hi - c_lo)
        breaks.append((t, t))
    spans = [(s0 if j == 0 else breaks[j - 1][1], s1 if j == len(phrases) - 1 else breaks[j][0]) for j in range(len(phrases))]
    timed = []
    for ph, (ps, pe) in zip(phrases, spans):
        ws = [phon(w) + 1.5 for w in ph]; t = ps
        for w, wt in zip(ph, ws):
            d = (pe - ps) * wt / sum(ws)
            timed.append({"w": w, "start": round(b["start"] + t, 3), "end": round(b["start"] + t + d, 3)}); t += d
    result.append({"scene": b["scene"], "words": timed})
    print(f"{b['scene']:9s} {len(phrases)} phrases, {len(breaks)} breaks, {sum(1 for x in breaks if x[0] != x[1])} matched to pauses")

# caption chunks: up to 3 words / 18 characters, never across punctuation
def chunks(words):
    out, cur = [], []
    for w in words:
        if cur and (len(cur) >= 3 or len(" ".join(x["w"] for x in cur + [w])) > 18): out.append(cur); cur = []
        cur.append(w)
        if re.search(r"[,.?!;:]$", w["w"]): out.append(cur); cur = []
    if cur: out.append(cur)
    return out

def ts(t):
    ms = int(round(t * 1000)); return f"{ms // 3600000:02d}:{ms // 60000 % 60:02d}:{ms // 1000 % 60:02d},{ms % 1000:03d}"

srt, n = [], 0
for beat in result:
    cs = chunks(beat["words"]); beat["chunks"] = []
    for j, c in enumerate(cs):
        n += 1; end = cs[j + 1][0]["start"] if j + 1 < len(cs) else c[-1]["end"] + 0.25
        beat["chunks"].append({"start": c[0]["start"], "end": round(end, 3), "words": c})
        srt.append(f"{n}\n{ts(c[0]['start'])} --> {ts(end)}\n{' '.join(x['w'] for x in c)}\n")
(out / f"{sys.argv[1]}.srt").write_text("\n".join(srt))
(out / "words.json").write_text(json.dumps(result, indent=1))
print(f"{n} caption chunks")
