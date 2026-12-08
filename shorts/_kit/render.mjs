// Render a short to MP4: node shorts/_kit/render.mjs <slug> [--from s] [--to s]
// Needs out/timeline.json and out/voice.wav from voice.py. Frames are piped straight into ffmpeg.
import { createRequire } from "node:module"; import path from "node:path"; import fs from "node:fs"; import { spawn } from "node:child_process";
import { serve } from "./serve.mjs";
const { chromium } = createRequire(import.meta.url)("playwright");

const args = process.argv.slice(2), slug = args[0];
const opt = (k, d) => { const i = args.indexOf(k); return i > 0 ? Number(args[i + 1]) : d; };
const FPS = 30, FADE_IN = 0.3, FADE_OUT = 0.2;
const root = path.resolve(path.dirname(new URL(import.meta.url).pathname), "..");
const out = path.join(root, slug, "out");
const tl = JSON.parse(fs.readFileSync(path.join(out, "timeline.json")));
const t0 = opt("--from", 0), t1 = opt("--to", tl.duration);

// each scene owns the time from the end of the previous beat to the start of the next one;
// its animation (p = 0..1) runs while its beat is spoken
const windows = tl.beats.map((b, i) => ({
  from: i ? tl.beats[i - 1].end : 0,
  to: i < tl.beats.length - 1 ? tl.beats[i + 1].start : tl.duration,
  pStart: b.start, pEnd: Math.max(b.start + 0.5, b.end - 0.25),
}));
export function frameAt(t) {
  const i = Math.max(0, windows.findIndex((w) => t < w.to)), w = windows[i === -1 ? windows.length - 1 : i];
  const p = Math.min(1, Math.max(0, (t - w.pStart) / (w.pEnd - w.pStart)));
  const a = Math.min(1, (t - w.from) / FADE_IN, i < windows.length - 1 ? (w.to - t) / FADE_OUT : 1);
  return { i, p, alpha: Math.max(0, a) };
}

const srv = await serve(root); const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1080, height: 1920 } });
page.on("pageerror", (e) => console.error("page error:", e.message));
await page.goto(`${srv.url}/_kit/stage.html?short=${slug}`); await page.waitForFunction(() => window.ready);

const file = path.join(out, args.includes("--from") || args.includes("--to") ? "preview.mp4" : `${slug}-animatic.mp4`);
const ff = spawn("ffmpeg", ["-loglevel", "error", "-y", "-f", "image2pipe", "-framerate", String(FPS), "-i", "-",
  "-ss", String(t0), "-t", String(t1 - t0), "-i", path.join(out, "voice.wav"),
  "-c:v", "libx264", "-preset", "medium", "-crf", "18", "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "192k", "-shortest", "-movflags", "+faststart", file], { stdio: ["pipe", "inherit", "inherit"] });

const n = Math.round((t1 - t0) * FPS), started = Date.now();
for (let f = 0; f < n; f++) {
  const { i, p, alpha } = frameAt(t0 + f / FPS);
  await page.evaluate(([i, p, a]) => window.paint(i, p, null, -1, a), [i, p, alpha]);
  const buf = await page.screenshot({ type: "png" });
  if (!ff.stdin.write(buf)) await new Promise((r) => ff.stdin.once("drain", r));
  if (f % 150 === 0) process.stdout.write(`frame ${f}/${n}  ${((Date.now() - started) / 1000).toFixed(0)}s\n`);
}
ff.stdin.end(); await new Promise((r) => ff.on("close", r));
await browser.close(); srv.close();
console.log("wrote", file);
