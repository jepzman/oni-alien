# Handoff: Series 6 · AWS Cert Prep (2026-12-04)

Four AWS exam field manuals, brought in from the Claude artifacts of the same names and put inside one shared shell.
Live at `/aws/` (hub) and `/aws/<saa|dva|scs|dop>/`; a sixth tile, **AWS Cert Prep**, on the landing bookcase (`#aws`).

| Key | Exam | Topic cards | Questions | Accent |
|---|---|---|---|---|
| `saa` | SAA-C03 Solutions Architect (Associate) | 62 | 320 | emerald |
| `dva` | DVA-C03 Developer (Associate) | 54 | 198 | green + yellow |
| `scs` | SCS-C03 Security (Specialty) | 75 | 318 | cobalt |
| `dop` | DOP-C02 DevOps Engineer (Professional) | 69 | 277 | sky blue |

## How it is built

- `content/aws/<key>/` holds the study content **verbatim from the artifacts**, split by `scripts/import_aws.py`
  (run once; the artifacts are no longer needed): `meta.json`, `content.css` (the manual's own stylesheet),
  `hero.html`, `sections.html` (every phase section with its topic cards, SVG figures, quizzes and drills),
  `practice.html`, `study.js` (topic checkboxes, topic quizzes, drills, search), `practice.js` (quick quiz and mock exam
  engine), `pool.js` (the question bank).
- `scripts/build_aws.py` assembles the pages (called from `build_notes.py`, or run alone): app bar, contents sidebar,
  hero, progress dashboard, sections, practice panel, full-screen runner, mobile dock; plus the hub page.
- `public/assets/aws.css` (shell and design layer, loaded after `content.css`) and `aws.js` (UI layer). `aws.js` only
  reads what the manual's own scripts leave behind (checkbox state, `.done` classes, the bank in `localStorage`), so
  the study logic is untouched and each manual keeps its own storage keys (`saa-fm-v1`, `dva03:`, `scs-fm-v1`,
  `dop-fm-v1`, and `<key>-fm-bank-v1` for the bank).
- Landing tile: `render_landing(..., aws=...)` in `build_notes.py`; covers `.book--aws-<key>` in `bujo.css`.

## What changed in the UI (versus the artifacts)

Contents sidebar with per-phase progress and scroll-spy (a slide-in drawer on phones, plus a bottom dock);
collapsible topic cards (all closed at first; anchors, search hits and "Continue" open them; printing opens all);
progress dashboard (topics studied ring, practice accuracy, bank seen, latest mock, accuracy by exam domain,
"Continue: last topic" and "Next unstudied" buttons); search with `/` to focus; light / dark / auto theme switch
(`aws-theme`); reading bar; softer cards, rounded controls, bigger tap targets; runner with a progress bar;
a hub page with the four manuals, domain weights, exam facts and your progress.
The dropped "What's next" section of each artifact said "phases still being built", which is no longer true.

## Updating a manual

Edit the content files in `content/aws/<key>/` (long HTML; `sections.html` is the main one) and run
`python3 scripts/build_aws.py`. `pool.js` is the question bank: append `POOL.push({id:..., d:<domain>, c:<card id>, v:[...], o:[...]})`
entries (see the head of the file for the format). Question counts on the hub and tile are counted from `{id:"` in `pool.js`.

## Remember it blocks (added 2026-12-04; all four manuals)

`content/aws/<key>/extras.py` holds `EXTRAS = {card id: dict(rule, picture, nums, scen)}`. `add_recall()` in `build_aws.py`
inserts a **Remember it** block before each card's "Check yourself": a one-line rule, a plain-words picture, numbers to know
(defaults and limits the exam asks about) and a worked scenario with why the other options fail. Styles: `.recall` in `aws.css`.
Done: all four manuals (SAA 43, DVA 43, DOP 49, SCS 54 topic cards). The numbers are quotas and defaults from memory of the AWS docs, so
re-check them against the current docs before an exam.

## Not done / open

- No PDFs (the artifacts printed from the browser; the print CSS still opens every card). Add to `journals.json` if wanted.
- Exam facts, fees and the "checked Nov 20, 2026" note come from the artifacts and were not re-verified.
- Tested here with Playwright in Chromium: all four manuals load without script errors; open a card, mark studied, answer a
  topic quiz, search, anchor jump, quick quiz, mock exam start and resume, theme switch, reload persistence; screenshots at
  1280 px and 390 px, light and dark. Not tested: real devices, Safari/Firefox, the sequence/matching drills on a phone.
