// Render a short to MP4: node shorts/_kit/render.mjs <slug> [--from s] [--to s]
// Needs out/timeline.json and out/voice.wav from voice.py. Frames are piped straight into ffmpeg.
import { createRequire } from "node:module"; import path from "node:path"; import fs from "node:fs"; import { spawn } from "node:child_process";
import { serve } from "./serve.mjs";
const { chromium } = createRequire(import.meta.url)("playwright");

const args = process.argv.slice(2), slug = args[0];
const opt = (k, d) => { const i = args.indexOf(k); return i > 0 ? Number(args[i + 1]) : d; };
const FPS = 30, FADE_IN = 0.35, FADE_OUT = 0.22, SLIDE_IN = 90, SLIDE_OUT = -60;
const root = path.resolve(path.dirname(new URL(import.meta.url).pathname), "..");
const out = path.join(root, slug, "out");
const tl = JSON.parse(fs.readFileSync(path.join(out, "timeline.json")));
const wordsFile = path.join(out, "words.json");
const words = fs.existsSync(wordsFile) ? JSON.parse(fs.readFileSync(wordsFile)) : null; // from align.py
const noCaps = args.includes("--no-captions");
const mix = path.join(out, "mix.wav"), audio = fs.existsSync(mix) ? mix : path.join(out, "voice.wav"); // audio.py output if present
const t0 = opt("--from", 0), t1 = opt("--to", tl.duration);

// each scene owns the time from the end of the previous beat to the start of the next one;
// its animation (p = 0..1) runs while its beat is spoken
const windows = tl.beats.map((b, i) => ({
  from: i ? tl.beats[i - 1].end : 0,
  to: i < tl.beats.length - 1 ? tl.beats[i + 1].start : tl.duration,
  pStart: b.start, pEnd: Math.max(b.start + 0.5, b.end - 0.25),
}));
export function frameAt(t) {
  const found = windows.findIndex((w) => t < w.to), i = found === -1 ? windows.length - 1 : found, w = windows[i];
  const p = Math.min(1, Math.max(0, (t - w.pStart) / (w.pEnd - w.pStart)));
  const ain = Math.min(1, Math.max(0, (t - w.from) / FADE_IN)), aout = i < windows.length - 1 ? Math.min(1, Math.max(0, (w.to - t) / FADE_OUT)) : 1;
  const eo = (x) => 1 - Math.pow(1 - x, 3);
  // a page-like move: the new scene slides in from the right, the old one drifts left as it fades
  const dx = (i ? (1 - eo(ain)) * SLIDE_IN : 0) + (1 - aout) * SLIDE_OUT;
  return { i, p, alpha: Math.min(i === 0 ? 1 : ain, aout), dx };
}
// caption chunk on screen at time t, and the word being spoken
function captionAt(t) {
  if (!words || noCaps) return { cap: null, hi: -1 };
  for (const b of words) for (const c of b.chunks) if (t >= c.start && t < c.end) {
    let hi = 0; c.words.forEach((w, k) => { if (t >= w.start - 0.03) hi = k; });
    return { cap: c.words.map((w) => w.w), hi, pop: Math.min(1, (t - c.start) / 0.16) };
  }
  return { cap: null, hi: -1, pop: 1 };
}
// cue points from real word times: where each cue phrase starts, on the scene's 0..1 scale
const norm = (s) => s.toLowerCase().replace(/[^a-z0-9']/g, "");
async function setCues() {
  if (!words) return;
  const defs = await page.evaluate(() => window.short.scenes.map((s) => ({ id: s.id, cues: s.cues || {} })));
  const cues = {};
  defs.forEach((d, i) => {
    const ws = words[i].words.map((w) => norm(w.w)), w = windows[i]; cues[d.id] = {};
    for (const [k, phrase] of Object.entries(d.cues)) {
      const ph = phrase.split(/\s+/).map(norm);
      const at = ws.findIndex((_, j) => ph.every((x, m) => ws[j + m] === x));
      if (at < 0) throw new Error(`cue "${phrase}" not found in ${d.id}`);
      cues[d.id][k] = (words[i].words[at].start - w.pStart) / (w.pEnd - w.pStart);
    }
  });
  await page.evaluate((c) => { window.cueTimes = c; }, cues);
}

const srv = await serve(root); const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1080, height: 1920 } });
page.on("pageerror", (e) => console.error("page error:", e.message));
await page.goto(`${srv.url}/_kit/stage.html?short=${slug}`); await page.waitForFunction(() => window.ready);
await setCues();

const file = path.join(out, args.includes("--from") || args.includes("--to") ? "preview.mp4" : (audio === mix && words && !noCaps ? `${slug}.mp4` : `${slug}-${words && !noCaps ? "captioned" : "animatic"}.mp4`));
const ff = spawn("ffmpeg", ["-loglevel", "error", "-y", "-f", "image2pipe", "-framerate", String(FPS), "-i", "-",
  "-ss", String(t0), "-t", String(t1 - t0), "-i", audio,
  "-c:v", "libx264", "-preset", "medium", "-crf", "18", "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "192k", "-shortest", "-movflags", "+faststart", file], { stdio: ["pipe", "inherit", "inherit"] });

const n = Math.round((t1 - t0) * FPS), started = Date.now();
for (let f = 0; f < n; f++) {
  const t = t0 + f / FPS, { i, p, alpha, dx } = frameAt(t), { cap, hi, pop } = captionAt(t);
  await page.evaluate((a) => window.paint(...a), [i, p, cap, hi, alpha, dx, pop]);
  const buf = await page.screenshot({ type: "png" });
  if (!ff.stdin.write(buf)) await new Promise((r) => ff.stdin.once("drain", r));
  if (f % 150 === 0) process.stdout.write(`frame ${f}/${n}  ${((Date.now() - started) / 1000).toFixed(0)}s\n`);
}
ff.stdin.end(); await new Promise((r) => ff.on("close", r));
await browser.close(); srv.close();
console.log("wrote", file);
