# Handoff: Pattern Shorts (animated vertical videos)

Status as of 2026-12-09: **Four shorts made for the design-pattern shelf (Series 1, Vol. 1). Next: a set for
the Solution Architect series (Series 2, Book 1).**

- Watch them (artifact "Pattern Shorts", private until shared by the owner): https://claude.ai/artifact/KyZxTtcThPtSpne4WiD7Db
- Plan and build log: `docs/PLAN-shorts.md`
- Kit: `shorts/_kit/` · shorts: `shorts/<slug>/` · build: `npm run short -- <slug>`

This file is self-contained: a new session can make the next short, or the architect set, from it.

## 1. What a short is

A 1080×1920, 30 fps YouTube Short, under 60 s, made from one journal note. Hand-drawn bullet-journal
look, animated in Chromium, voiced by a free local TTS voice, with word-highlight captions, a synthesised
lo-fi music bed and small sound effects. Everything is scripted in this repo; there are no paid services
and no manual editing.

Six beats, about 130 words of voice-over:

| Beat | Job | Typical drawing |
| --- | --- | --- |
| 1 Hook | a question or a pain the viewer knows | the problem in one picture |
| 2 Problem | why the obvious move hurts | the failure animated |
| 3 Analogy | a real-world picture of the idea | tree, pizza place, out-tray, ship |
| 4 How | the pattern, step by step | boxes and arrows, cued to words |
| 5 Trade-off | what you gain, what you pay | `gainPay` layout |
| 6 Close | name + one-line tagline | `closeTitle` layout, "Jef's Notes" stamp |

## 2. Shorts made

| Short | Note | Length | Analogy |
| --- | --- | --- | --- |
| `strangler-fig` | Vol. 1 · 19 Strangler Fig | 53.4 s | the strangler fig tree |
| `retry-backoff` | Vol. 1 · 01 Retry with Backoff | 57.4 s | calling a busy pizza place |
| `transactional-outbox` | Vol. 1 · 06 Transactional Outbox | 57.6 s | the office out-tray and mail clerk |
| `bulkhead` | Vol. 1 · 03 Bulkhead | 56.3 s | a ship's watertight compartments |

All mixes measure about −14 LUFS. Nobody in a session can listen: the owner should check music and sound
levels by ear (music level is `music.level` in `script.json`, 0.75 now).

## 3. The kit (`shorts/_kit/`)

| File | Does |
| --- | --- |
| `kit.js` | Drawing helpers on SVG: `group`, `text`, `box`, `arrow` (draw-on, bend, label), `highlight`, `washi`, `stamp`, `db`, `envelope`; timing helpers `seg`, `ease`, `easeOut`, `back`, `lerp`; page setup `setupStage` (wobble filter, dot grid), `chrome` (washi volume label + title, auto-shrinks past 660 px), `caption`; layouts `gainPay`, `closeTitle`. Colours `C`, fonts `F`. |
| `stage.html` | Loads fonts, the short's `scenes.js` and `script.json`; exposes `window.paint(i, p, cap, hi, alpha, dx, pop)`. |
| `serve.mjs` | Tiny static server for Playwright. |
| `voice.py` | Kokoro per beat → `out/voice/NN-*.wav`, `out/voice.wav`, `out/timeline.json`. |
| `align.py` | Word times → `out/words.json` (words + caption chunks), `out/<slug>.srt`. |
| `audio.py` | Music, sound effects, ducked mix → `out/music.wav`, `out/sfx.wav`, `out/mix.wav`. |
| `storyboard.mjs` | One still per scene + `out/storyboard/contact-sheet.png`. |
| `render.mjs` | Every frame → ffmpeg → `out/<slug>.mp4`. `--from s --to s` → `preview.mp4`; `--no-captions`. |
| `build.sh` | All of the above in order. |
| `fonts/` | Local OFL woff2: Amatic SC, Kalam, Caveat, Patrick Hand. |

A short is two files:

- `script.json`: `voice` (`am_michael`), `speed` 1.05, `gap` 0.35, `tail` 1.2, six `beats` (`scene`, `text`),
  `music` (`bpm`, `chords`, `level`), `sfx` (`[{ "at": "beat:phrase", "kind": "tick|pop|stamp" }]`; a
  whoosh is added at every scene change).
- `scenes.js`: `meta` (`vol`, `title`), six scenes `{ draw(g, p, c), cues: { name: "phrase in beat" } }`,
  and a `storyboard` list. `p` runs 0..1 over the beat; `c.name` is the cue's time as a fraction of `p`,
  measured from `words.json`, so a drawing lands on the spoken word.

Layout rules: content in y 440–1300; captions near y 1430 (size 70, up to 3 words / 18 chars per chunk,
current word in mustard); keep clear of the top 220 px and bottom 380 px (Shorts UI).

## 4. Setup in a fresh session

```bash
pip install kokoro-onnx soundfile numpy
```

Model files (git-ignored) go in `shorts/_kit/models/`, from GitHub releases of `thewh1teagle/kokoro-onnx`,
tag `model-files-v1.0`: `kokoro-v1.0.int8.onnx` and `voices-v1.0.bin`. ffmpeg and Playwright Chromium are
already in the container.

```bash
npm run short -- strangler-fig
```

About 3 minutes per short. Outputs in `shorts/<slug>/out/` (git-ignored).

## 5. Gotchas (learned the hard way)

- **Blocked hosts**: huggingface.co, openaipublic (Whisper) and alphacephei (Vosk) are blocked; GitHub and
  PyPI work. That's why alignment is home-made: phrases split at punctuation, phrase breaks matched to
  audio pauses (RMS < −32 dB for ≥ 80 ms) by an ordered DP, words share a phrase's time by phoneme count.
  It's good to a word or so; punctuation in the script is what makes it work, so write with commas.
- **Under 60 s**: voice the script first (`python shorts/_kit/voice.py <slug>`) and read the total from
  `timeline.json`; trim words if over ~58 s. After a trim, re-check `sfx` cue phrases still exist.
- **Words, not symbols** in `text`: "five oh three", not "503"; spell out acronyms the way they're said.
- **Wobble filter**: uses `filterUnits="userSpaceOnUse"` with a big region; don't change it, or straight
  lines and translated groups vanish.
- **Playwright from ESM**: load it with `createRequire(import.meta.url)("playwright")`.
- **Checking work**: sample frames with ffmpeg (drawtext timestamp) into a sheet in the scratchpad, and
  measure loudness with `ebur128`. Look for label collisions; they were the most common bug.
- **Workflow the owner wants**: one phase at a time (storyboard → animatic → voice + captions → polish +
  music), stop for review after each unless told to run several. Push only when asked in the latest
  message; commit and push as separate commands; don't `rm` with globs.
- **Artifact page**: `shorts/_site/` (git-ignored) holds `index.html` + MP4, poster JPG and VTT per short;
  republish to the same artifact slug `99aa74ff-6af6-4f29-877d-e68e3d0dfc82` with `publish_files`.

## 6. Next: Solution Architect shorts

### What to adapt in the kit

The kit is hard-wired to the Vol. 1 skin. Add a theme (e.g. `meta.theme = "architect"` read by
`setupStage`/`chrome`, or a `theme` field in `script.json`) rather than forking the kit:

| Piece | Vol. 1 skin (now) | Architect skin (`.theme-architect` in `public/assets/bujo.css` ~line 699) |
| --- | --- | --- |
| Paper | cream, dot grid (`#dots` pattern in `setupStage`) | paper `#FFFDF7`, **blueprint grid**: lines every 24 px (`rgba(39,83,201,.07)`) and 120 px (`rgba(39,83,201,.13)`), scaled up for 1080 px |
| Ink | `C.pen` etc. | ink `#24211E`, ink-soft `#6B645A`, pen (cobalt) `#2753C9`, red `#D64545`, green (teal) `#0E9A8A` |
| Accent | mustard | orange `#EE6A2F` (`--mustard`); highlighter `rgba(255,214,0,.45)` |
| Washi | mustard tape | orange `rgba(238,106,47,.42)`, teal `rgba(14,154,138,.36)`, yellow `rgba(255,196,30,.52)` |
| Headline font | Amatic SC | **Architects Daughter** (OFL; site loads it from Google Fonts, so download the woff2 into `_kit/fonts/` and add to `fonts.css`) |
| Extras | — | a drafting **title block** (small boxed table in a corner: series, vol., note no.) fits the blueprint look |

Caption highlight should switch to the orange accent too. Keep `am_michael` and the music engine; pick
cooler chords if the owner wants the series to sound different.

### Content

- Notes: `content/architect-1/` … `content/architect-6/` (Python content files, 15 notes per volume);
  volumes and ★ notes are listed in `docs/HANDOFF-solution-architect.md` §2.
- Case study: **Larder** (`docs/larder-casebook.md`), an Amsterdam grocery dark-store startup. Ana is the
  solution architect and the book's narrator; Series B demands six cities by end of 2027; King's Day 2025
  checkout outage (40 min at 5× peak); the second store took 5 months of code changes. Use these as the
  hooks: architect notes are about decisions and documents, so the "problem" beat is often a meeting or a
  surprise, not a crash.
- Don't redo pattern-shelf topics. Note `architect-4` has a Strangler Fig *Migration* note: either skip it or
  make it about planning the migration (transition architectures), not the pattern.

### Suggested first set (★ notes, visual)

| Short | Analogy idea |
| --- | --- |
| Architecture Decision Records | a ship's log / "why is this wall here?" in an old house |
| One-way vs Two-way Doors | a revolving door vs a door that locks behind you |
| C4 Model | zooming a map: country → city → street → house |
| Back-of-the-Envelope Estimation | counting jelly beans in a jar |
| Anti-Corruption Layer | an interpreter at a meeting |
| Guardrails Not Gates | bowling bumpers vs a ticket barrier |

`meta.vol` for these: e.g. `"ARCHITECT · VOL. 2 · DECISIONS"`; end card stays "Jef's Notes".

### Steps

1. Theme the kit (above); rebuild `strangler-fig` to check the Vol. 1 skin is unchanged.
2. Make a small test short in the architect skin; storyboard → stop for review.
3. Then one short at a time, same phases as before; add rows to `docs/PLAN-shorts.md` §9 and to the
   artifact page.
