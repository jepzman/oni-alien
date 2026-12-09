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

The four made so far all use the same six beats, about 130 words of voice-over. Treat this as **one** of
several shapes, not the rule: a channel where every video has the same structure is what YouTube's
repetitive-content rule is aimed at (see §7).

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
| `adr` | Architect Vol. 2 · 01 Architecture Decision Records | 58.4 s | a court judgement (story shape, month eight on a project) |
| `doors` | Architect Vol. 2 · 07 One-way vs Two-way Doors | 58.3 s | airport shop door vs passport exit (quiz shape) |
| `c4` | Architect Vol. 3 · 01 C4 Model | 57.7 s | zoom levels in a map app (before / after shape) |
| `guardrails` | Architect Vol. 6 · 05 Guardrails Not Gates | 54.8 s | guardrails on a mountain road (myth vs fact shape) |
| `acl` | Architect Vol. 4 · 05 Anti-Corruption Layer | 56.7 s | an interpreter at a summit (mistake shape) |
| `envelope` | Architect Vol. 5 · 01 Back-of-the-Envelope Estimation | 56.5 s | a road trip on a napkin (explainer shape) |
| `doors` | quick quiz (one test: “how hard is it to undo?”, 3 questions, 3-2-1 countdown, every answer says why) | TTS 1.08 | doors + countdown ring | none: the cost sits in Q2's answer | Larder's score + rule (crossed-out meeting invite) | G Em7 Cmaj9 D6, 92 bpm, marimba | draft, owner to confirm: “if you can undo it before lunch, don't book a meeting” |
| `c4` | before / after (messy wiki → four levels) | TTS 1.02 | wiki thumbnails, map-app zoom, nested level bands | one line: “boring, that's the point” on a labelled box | callback count (11 → 4) + question to the viewer | Am7 Fmaj7 Cmaj7 G6, 74 bpm, bell | draft, owner to confirm: “Boring. That's the point.” |
| `guardrails` | myth vs fact | TTS 0.98 | gate + queue, mountain road from above, pipeline checklist | two columns (gain / pay side by side) | the fact as a joke + on-screen rule | Ebmaj7 Cm7 Abmaj7 Bb6, 86 bpm, pluck | draft, owner to confirm: “people sneak around a gate. Nobody sneaks around a guardrail.” |
| `acl` | the mistake (vendor words leak in) | TTS 1.04 | leaking words, a summit interpreter, a three-column translation layer | a price tag + bars (1 adapter vs half your system) | a joke close: plugged in, not moving in | Dm7 G7 Cmaj7 Am7, 96 bpm, bell | draft, owner to confirm: “plug the vendor in. Just don't let it move in.” |
| `envelope` | explainer, as handwriting (napkin, then envelope) | TTS 1.06 | live handwritten sums, a load gauge | gainPay (first use in the architect set) | callback answer: Kafka holds, watch the database | Fmaj7 Dm7 Bbmaj7 C6, 70 bpm, marimba | draft, owner to confirm: “twenty minutes of maths beat an hour of opinions” (on screen) |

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
- **The last beat's `p` stops at its last word**: the tail is a held frame, not more progress. Anything that
  should appear after the final word (the "Jef's Notes" stamp) must finish by p = 1, e.g.
  `seg(p, lerp(c.last, 1, 0.6), 1)`. Check the final frame of every render.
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

Caption highlight should switch to the orange accent too. Keep the music engine but give every short its
own chords, tempo and lead sound (§7). Before the architect set, decide the voice question in §7.

### Content

- Notes: `content/architect-1/` … `content/architect-6/` (Python content files, 15 notes per volume);
  volumes and ★ notes are listed in `docs/HANDOFF-solution-architect.md` §2.
- Case study: **Larder** (`docs/larder-casebook.md`), an Amsterdam grocery dark-store startup. **Not named in the
  videos** (owner, 2026-12-09): borrow its scenes and numbers, keep them generic. Ana is the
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

`meta.vol` for these: e.g. `"ARCHITECT · VOL. 2 · DECISIONS"`. The "Jef's Notes" stamp stays as the
brand mark, but the close beat around it should change from short to short (§7).

### Steps

1. [x] Theme the kit: `meta.theme = "architect"` → `applyTheme()` in `kit.js` (colours, Architects Daughter,
   blueprint grid + double frame, title block in place of the beat chip, orange caption highlight, tape colours
   in `T.tapes`). Strangler Fig storyboard stills are byte-identical before and after.
2. [x] First architect short: `shorts/adr/` (Architecture Decision Records), 58.1 s, −14.1 LUFS. `audio.py` now takes
   flats and m9 / maj9 / m / add9 chords.
   Kit additions for `doors`: `||` in a beat's text = a held pause of `hold` s (quiz countdowns); per-beat
   `speed` and `after` (gap after the beat); `music.lead` = pluck (default) | bell | marimba; `music.pattern` = arpeggio order.
   The architect header's volume tape now widens to fit long volume names (`c4`).
3. Then one short at a time, same phases as before; fill in the §7 variation table for each one before
   the storyboard; add rows to `docs/PLAN-shorts.md` §9 and to the artifact page.

## 7. YouTube: avoiding spam flags, staying monetizable

Checked 2026-12-09 from search results only: YouTube's own help pages were blocked from this
environment, so **re-read these three pages before the first upload**: Channel monetization policies
(support.google.com/youtube/answer/1311392), Shorts monetization policies (answer/12504220), and
Disclosing altered or synthetic content (answer/14328491).

### What the rules are (as reported)

- **Generic or repetitive content** (called "repetitious" until July 2025, then "inauthentic", clarified
  again July 2026): no ads for a channel whose videos are so similar that viewers can't tell them apart,
  or that look mass-produced from a template. It's judged **across the channel**, and the penalty is
  usually the whole channel losing monetization, not one video.
- **AI tools are allowed.** A synthetic voice reading an original script is not a violation in itself;
  sameness and lack of a human contribution are what get flagged.
- **AI personas** posing as human experts on sensitive topics (health, finance, legal, political) are
  out. Architecture isn't on that list, but the narrator should never claim to be a person.
- **Reused content**: content that isn't yours, with little added. Not a risk here: notes, drawings,
  scripts and music are all made in this repo, so there are no Content ID claims either.
- **Disclosure**: needed for *realistic* altered or synthetic content that viewers could mistake for real.
  A drawn explainer isn't realistic, but the Kokoro voice sounds like a real person. Ticking "altered or
  synthetic content" when uploading reportedly doesn't reduce reach or monetization, so tick it: it costs
  nothing and settles the question.
- **Shorts monetization**: the channel must be in the YouTube Partner Program and meet its thresholds
  (subscribers plus Shorts views in 90 days, or long-form watch hours). The numbers have changed more than
  once; check them on the page above, not here.

### Where this pipeline is exposed

The kit is built to make many videos fast, which is exactly what the rule looks for. With four shorts
done, these are the same in all four: the voice (`am_michael`, speed 1.05), the six-beat order, the
hook → problem → analogy → how → trade-off → close script, the music sound (same instruments, similar
tempo), the whoosh on every scene change, the `gainPay` trade-off layout, and the `closeTitle` end card.
Each video is good; together, they look like one template.

### Rules for every new short

1. **Human authorship you can see.** The script comes from the owner's own note and the owner approves it
   (the phase stops already do this). Put at least one thing in each short that only this author would
   say: an opinion, a mistake they've seen, a "what I'd actually do".
2. **The voice: best is the owner's own.** Recording the voice-over (a phone in a quiet room is fine;
   `voice.py` needs a small change to take one recorded WAV per beat instead of calling Kokoro; the rest
   of the pipeline works unchanged) is the strongest single
   signal that a person made the channel. If TTS stays: keep one narrator as the brand voice, but vary the
   delivery (speed 0.95–1.1, sentence length, pauses), and never script it as "I'm an architect who…".
3. **Vary the shape.** Rotate between structures, and don't use the same one twice in a row:
   - Explainer (the six beats used so far)
   - Story: a Larder moment told in order (King's Day outage → what Ana decided → outcome)
   - Myth vs fact: "You need microservices to scale. No."
   - Before / after: the same diagram, wrong then right
   - Quick quiz: a question, a pause, then the answer
   - Mistake: "The ADR mistake I see most"
4. **Vary the look and sound inside the theme**: the main drawing device (diagram, map, timeline, comic
   panels, whiteboard), the colour used for highlights, the trade-off layout (not `gainPay` every time:
   scales, a two-column list, a single "the cost is…" line), the close (question to the viewer, a
   callback to the hook, a one-line rule), and per short its own chords, tempo and lead instrument.
   Use sound effects where something happens, not on a timer.
5. **One concrete thing per short**: a number or a real scene. Concrete detail is what separates a note from
   generic AI content. **Owner's decision (2026-12-09): no Larder in the videos**, for simplicity: no company
   name, no cast names (Ana, Ben…). Use the casebook's numbers and scenes as generic ones ("month eight on the
   project", "thirty-one decisions sat in one meeting").
6. **Unique metadata.** Write each title, description and hashtag set by hand. No keyword stuffing, no
   titles that promise more than the video shows, no "like and subscribe" bait. The description can link
   to the full note on the site. Upload the `.srt` as captions.
7. **Pace uploads.** A few a week, not a batch of 20 in a day. Watch retention per short and change the
   format when one stops working, rather than producing more of the same.
8. **Not only Shorts.** A channel that is only templated Shorts looks the most automated. A longer video now
   and then (e.g. a 6–8 min walk through one architect volume, in the owner's voice) helps, and makes the
   watch-hours route to the Partner Program possible.

### Variation table (fill in per short before the storyboard)

| Short | Shape | Voice | Main device | Trade-off layout | Close | Music (key, bpm, lead) | Author's own line |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `strangler-fig` | explainer | TTS 1.05 | tree analogy | gainPay | closeTitle | as built | — |
| `retry-backoff` | explainer | TTS 1.05 | pizza-place calls | gainPay | closeTitle | as built | — |
| `transactional-outbox` | explainer | TTS 1.05 | out-tray + clerk | gainPay | closeTitle | as built | — |
| `bulkhead` | explainer | TTS 1.05 | ship compartments | gainPay | closeTitle | as built | — |
| `adr` | story (month eight on a project) | TTS 1.0 (owner: keep TTS for now) | comic panels + court judgement + the record | balance scales (1 hour vs 2 weeks) | callback to the hook + a joke rule | Dm9 Bbmaj7 Fmaj7 C6, 80 bpm, level 0.7 (lead not yet configurable) | owner's: newcomers know why it's built like a broken pile of junk. On purpose. |

The first four rows show the problem: the columns are all the same. Before uploading these four, consider
giving two of them a different close or trade-off layout, and re-voicing with the owner's voice if
they're up for it. New rows should differ from the row above them in at least three columns.
