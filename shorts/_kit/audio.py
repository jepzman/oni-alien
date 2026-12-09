"""Music, sound effects and the final mix for a short: python3 shorts/_kit/audio.py <slug>
Everything is synthesised here (numpy), so there is nothing to license.
  music.wav  soft lo-fi bed: pad chords, plucked arpeggio (Karplus-Strong), brushed hat, soft kick
  sfx.wav    whoosh on every scene change + the cues listed under "sfx" in script.json
  mix.wav    voice (levelled) + music ducked under the voice + sfx, loudness-normalised to -14 LUFS
Needs out/timeline.json and out/words.json (voice.py, align.py)."""
import json, re, sys, pathlib, subprocess
import numpy as np, soundfile as sf

SR = 44100
kit = pathlib.Path(__file__).resolve().parent
short = kit.parent / sys.argv[1]; out = short / "out"
cfg = json.loads((short / "script.json").read_text())
tl = json.loads((out / "timeline.json").read_text())
words = json.loads((out / "words.json").read_text())
DUR = tl["duration"]
rng = np.random.default_rng(7)

def env(n, a, r):
    """attack / release envelope over n samples (a, r in samples)."""
    e = np.ones(n); a = max(1, min(a, n)); r = max(1, min(r, n - a))
    e[:a] = np.linspace(0, 1, a); e[n - r:] = np.linspace(1, 0, r) ** 2
    return e

def lowpass_fast(x, cutoff, passes=2):
    # cheap smoothing: repeated moving average with a window matched to the cutoff
    w = max(1, int(SR / cutoff / 2)); k = np.ones(w) / w
    for _ in range(passes): x = np.convolve(x, k, mode="same")
    return x

NOTE = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}
CHORD = {"maj7": [0, 4, 7, 11], "m7": [0, 3, 7, 10], "7": [0, 4, 7, 10], "6": [0, 4, 7, 9], "": [0, 4, 7],
         "m9": [0, 3, 7, 10, 14], "maj9": [0, 4, 7, 11, 14], "m": [0, 3, 7], "add9": [0, 4, 7, 14]}
def chord_notes(name, octave):
    acc = name[1] if len(name) > 1 and name[1] in "#b" else ""  # sharp or flat, e.g. C#m7, Bbmaj7
    root = NOTE[name[0]] + {"#": 1, "b": -1, "": 0}[acc]
    qual = name[1 + len(acc):]
    return [12 * (octave + 1) + root + iv for iv in CHORD[qual]]
hz = lambda m: 440 * 2 ** ((m - 69) / 12)

# ------------------------------------------------------------------ music
def music():
    m = cfg.get("music", {}); bpm = m.get("bpm", 72); beat = 60 / bpm; bar = 4 * beat
    chords = m.get("chords", ["Fmaj7", "Em7", "Dm7", "Cmaj7"]); lead = m.get("lead", "pluck")
    n = int((DUR + 1) * SR); pad = np.zeros(n); pl = np.zeros(n); drums = np.zeros(n)
    bars = int(np.ceil(DUR / bar)) + 1
    for b in range(bars):
        ch = chords[b % len(chords)]; t0 = int(b * bar * SR); L = int(bar * SR * 1.15)
        if t0 >= n: break
        L = min(L, n - t0); t = np.arange(L) / SR
        # pad: two slightly detuned triangle-ish voices per note
        for note in chord_notes(ch, 3):
            f = hz(note)
            for det in (-0.12, 0.12):
                ph = 2 * np.pi * f * 2 ** (det / 12) * t
                pad[t0:t0 + L] += (np.sin(ph) + 0.18 * np.sin(3 * ph)) * env(L, int(0.9 * SR), int(0.8 * SR)) * 0.05
        # lead arpeggio, eighth notes, octave 5: "pluck" (Karplus-Strong, default), "bell" or "marimba"
        arp = chord_notes(ch, 4); order = m.get("pattern", [0, 2, 1, 3, 2, 1, 3, 2])
        for k in range(8):
            if rng.random() < 0.18: continue  # leave some gaps so it breathes
            s = t0 + int(k * beat / 2 * SR); f = hz(arp[order[k] % len(arp)] + 12)
            if lead != "pluck":
                Ls = min(int(1.4 * SR), n - s)
                if Ls <= 0: continue
                tt = np.arange(Ls) / SR
                if lead == "bell":  # soft FM bell
                    y = np.sin(2 * np.pi * f * tt + 1.2 * np.exp(-tt * 3) * np.sin(2 * np.pi * f * 3.5 * tt)) * np.exp(-tt * 2.6)
                else:  # marimba: sine with a quick 4th-partial knock
                    y = (np.sin(2 * np.pi * f * tt) + 0.35 * np.sin(2 * np.pi * f * 4 * tt) * np.exp(-tt * 40)) * np.exp(-tt * 6)
                y *= env(Ls, int(0.004 * SR), int(0.05 * SR))
                pl[s:s + Ls] += y * (0.07 + 0.03 * rng.random())
                continue
            N = int(SR / f); buf = rng.uniform(-1, 1, N); Ls = int(1.2 * SR)
            if s + Ls > n: Ls = n - s
            if Ls <= 0: continue
            y = np.empty(Ls)
            for i in range(Ls):  # Karplus-Strong string
                y[i] = buf[i % N]; buf[i % N] = 0.497 * (buf[i % N] + buf[(i + 1) % N])
            pl[s:s + Ls] += y * (0.10 + 0.05 * rng.random())
        # soft kick on 1 and 3, brushed hat on the off-beats
        for k in range(4):
            s = t0 + int(k * beat * SR)
            if k in (0, 2):
                Lk = int(0.35 * SR); tk = np.arange(Lk) / SR
                if s + Lk <= n: drums[s:s + Lk] += np.sin(2 * np.pi * (50 + 60 * np.exp(-tk * 30)) * tk) * np.exp(-tk * 9) * 0.35
            s2 = s + int(beat / 2 * SR); Lh = int(0.09 * SR)
            if s2 + Lh <= n:
                h = rng.normal(0, 1, Lh); h = h - lowpass_fast(h, 3000)
                drums[s2:s2 + Lh] += h * np.exp(-np.arange(Lh) / SR * 45) * 0.05
    pad = lowpass_fast(pad, 1800); pl = lowpass_fast(pl, 3500, 1)
    mix = pad + pl + drums
    # gentle tape wobble feel: slow volume sway, fade in / out
    tt = np.arange(n) / SR
    mix *= 0.92 + 0.08 * np.sin(2 * np.pi * 0.2 * tt)
    mix *= np.clip(tt / 1.5, 0, 1) * np.clip((DUR + 0.6 - tt) / 2.0, 0, 1)
    mix = mix / np.max(np.abs(mix)) * 0.7
    return np.stack([mix, np.roll(mix, int(0.012 * SR))], axis=1)  # tiny delay = width

# ------------------------------------------------------------------ sfx
def whoosh():
    L = int(0.42 * SR); t = np.arange(L) / SR; x = rng.normal(0, 1, L)
    lo = lowpass_fast(x, 900, 1); hi = lowpass_fast(x, 3500, 1)
    sweep = np.sin(np.pi * t / t[-1]) ** 2
    return (lo * (1 - t / t[-1]) + hi * (t / t[-1])) * sweep * 0.35
def pop():
    L = int(0.09 * SR); t = np.arange(L) / SR
    return np.sin(2 * np.pi * (900 - 4000 * t) * t) * np.exp(-t * 45) * 0.45
def tick():
    L = int(0.05 * SR); t = np.arange(L) / SR
    return (np.sin(2 * np.pi * 1900 * t) + 0.5 * np.sin(2 * np.pi * 3100 * t)) * np.exp(-t * 90) * 0.35
def stamp():
    L = int(0.25 * SR); t = np.arange(L) / SR
    thud = np.sin(2 * np.pi * (70 + 80 * np.exp(-t * 40)) * t) * np.exp(-t * 18)
    slap = lowpass_fast(rng.normal(0, 1, L), 2500, 1) * np.exp(-t * 60)
    return (thud * 0.7 + slap * 0.5) * 0.7
SOUNDS = {"whoosh": whoosh, "pop": pop, "tick": tick, "stamp": stamp}

norm = lambda s: re.sub(r"[^a-z0-9']", "", s.lower())
def cue_time(at):
    scene, phrase = at.split(":", 1)
    b = next(x for x in words if x["scene"] == scene); ws = [norm(w["w"]) for w in b["words"]]; ph = [norm(x) for x in phrase.split()]
    for j in range(len(ws)):
        if ws[j:j + len(ph)] == ph: return b["words"][j]["start"]
    raise SystemExit(f"sfx cue not found: {at}")

def sfx():
    n = int((DUR + 1) * SR); y = np.zeros(n); events = []
    for b in tl["beats"][1:]:
        events.append((b["start"] - 0.42, "whoosh"))  # lands as the next scene slides in
    for e in cfg.get("sfx", []):
        events.append((cue_time(e["at"]) + e.get("offset", 0), e["sound"]))
    for t, name in events:
        s = SOUNDS[name](); i = int(max(0, t) * SR); y[i:i + len(s)] += s[: n - i]
    return np.stack([y, y], axis=1), events

mus = music(); fx, events = sfx()
sf.write(out / "music.wav", mus, SR); sf.write(out / "sfx.wav", fx, SR)
print(f"music {len(mus) / SR:.1f}s, {len(events)} sound effects")

# ------------------------------------------------------------------ mix
level = cfg.get("music", {}).get("level", 0.55)
graph = (
    "[0:a]aresample=44100,pan=stereo|c0=c0|c1=c0,highpass=f=70,acompressor=threshold=-20dB:ratio=3:attack=5:release=120,"
    "volume=1.6,asplit=2[v][key];"
    f"[1:a]volume={level * 0.22:.3f}[m];"
    "[m][key]sidechaincompress=threshold=0.03:ratio=6:attack=40:release=450[md];"
    "[2:a]volume=0.55[fx];"
    "[v][md][fx]amix=inputs=3:normalize=0:duration=first,loudnorm=I=-14:TP=-1.5:LRA=11[out]"
)
subprocess.run(["ffmpeg", "-loglevel", "error", "-y", "-i", str(out / "voice.wav"), "-i", str(out / "music.wav"), "-i", str(out / "sfx.wav"),
                "-filter_complex", graph, "-map", "[out]", "-ar", "44100", str(out / "mix.wav")], check=True)
print("wrote", out / "mix.wav")
