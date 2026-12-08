#!/usr/bin/env bash
# Build a pattern short end to end: bash shorts/_kit/build.sh <slug>   (or: npm run short -- <slug>)
set -euo pipefail
slug="${1:?usage: build.sh <slug>}"; kit="$(cd "$(dirname "$0")" && pwd)"
python3 "$kit/voice.py" "$slug"        # voice-over per beat -> out/voice.wav, timeline.json
python3 "$kit/align.py" "$slug"        # word times -> out/words.json, <slug>.srt
python3 "$kit/audio.py" "$slug"        # music + sfx + mix -> out/mix.wav
node "$kit/storyboard.mjs" "$slug"     # stills -> out/storyboard/
node "$kit/render.mjs" "$slug"         # video -> out/<slug>.mp4
