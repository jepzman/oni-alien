// Render one still per scene plus a contact sheet: node shorts/_kit/storyboard.mjs <slug>
import { createRequire } from "node:module"; import path from "node:path"; import fs from "node:fs"; import { execFileSync } from "node:child_process";
import { serve } from "./serve.mjs";
const { chromium } = createRequire(import.meta.url)("playwright");
const slug = process.argv[2]; const root = path.resolve(path.dirname(new URL(import.meta.url).pathname), "..");
const out = path.join(root, slug, "out", "storyboard"); fs.mkdirSync(out, { recursive: true });
const srv = await serve(root); const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1080, height: 1920 } });
page.on("pageerror", (e) => console.error("page error:", e.message));
await page.goto(`${srv.url}/_kit/stage.html?short=${slug}`); await page.waitForFunction(() => window.ready);
const sb = await page.evaluate(() => window.short.storyboard);
const files = [];
for (const [i, f] of sb.entries()) {
  await page.evaluate(([i, f]) => window.paint(i, f.p, f.cap, f.hi), [i, f]);
  const file = path.join(out, `${String(i + 1).padStart(2, "0")}.png`);
  await page.screenshot({ path: file }); files.push(file);
}
await browser.close(); srv.close();
// contact sheet: 3 x 2 at 1/3 scale
execFileSync("ffmpeg", ["-loglevel", "error", "-y", ...files.flatMap((f) => ["-i", f]), "-filter_complex",
  files.map((_, i) => `[${i}]scale=360:640,pad=380:660:10:10:#E6E3DC[s${i}]`).join(";") + ";" + files.map((_, i) => `[s${i}]`).join("") + `xstack=inputs=${files.length}:layout=0_0|w0_0|w0+w1_0|0_h0|w0_h0|w0+w1_h0`,
  path.join(out, "contact-sheet.png")]);
console.log("wrote", files.length, "frames and contact-sheet.png to", out);
