// Retry with Backoff short: six scenes. Each draw(g, p, c) paints its scene at local progress p (0..1)
// of its beat; c holds the cue points (same 0..1 scale) where the phrases in `cues` are spoken.
import { C, F, el, group, text, box, arrow, highlight, stamp, gainPay, closeTitle, seg, ease, easeOut, back, lerp, clamp } from "../_kit/kit.js";

export const meta = { vol: "VOL. 1 · DISTRIBUTED", title: "Retry with Backoff" };

// ---------------------------------------------------------------- 1 · hook
function hook(g, p, c) {
  const x0 = 90, x1 = 990, y = 600, h = 100;
  text(g, x0, y - 30, "orders service · uptime", { size: 46, font: F.head, color: C.soft, weight: 700, anchor: "start" });
  // the strip fills in from the left as time passes
  const run = easeOut(seg(p, 0, c.down));
  el("rect", { x: x0, y, width: (x1 - x0) * run, height: h, rx: 14, fill: C.fill.green }, g);
  box(g, x0, y, x1 - x0, h, null, { fill: "none" });
  // the half-second blip
  const bx = x0 + (x1 - x0) * 0.25, b = seg(p, c.blink, c.blink + 0.05);
  if (b > 0) {
    el("rect", { x: bx, y, width: 14, height: h, fill: C.red, opacity: b }, g);
    text(g, bx + 7, y + h + 56, "0.5 s blip", { size: 44, font: F.head, color: C.red, weight: 700, o: b });
  }
  // …then a long outage
  const d = easeOut(seg(p, c.down, c.down + 0.25));
  if (d > 0) {
    const dx = bx + 40, dw = (x1 - dx) * d;
    el("rect", { x: dx, y, width: dw, height: h, rx: 10, fill: C.fill.pink, stroke: C.red, "stroke-width": 4, filter: "url(#wobble)" }, g);
    if (d > 0.5) text(g, dx + dw / 2, y + 66, "down · 10 min", { size: 50, font: F.body, weight: 700, color: C.red, o: seg(d, 0.5, 1) });
    ["503", "503", "503", "503"].forEach((s, i) => {
      const o = seg(p, c.down + 0.05 + i * 0.04, c.down + 0.1 + i * 0.04);
      text(g, 420 + i * 150, 840 + (i % 2) * 50, s, { size: 64, font: F.letter, weight: 700, color: C.red, o });
    });
  }
  // why?
  const q = seg(p, c.why - 0.02, c.why + 0.08);
  highlight(g, 330, 1000, 420, 130, { draw: easeOut(q) });
  text(g, 540, 1105, "Why?", { size: 150, font: F.letter, weight: 700, o: q });
}

// ---------------------------------------------------------------- 2 · problem
function problem(g, p, c) {
  const ys = [480, 620, 760, 900];
  ys.forEach((y, i) => box(g, 70, y, 230, 96, `client ${i + 1}`, { fill: "paper", size: 42 }));
  const shake = seg(p, c.weak - 0.05, 1) * Math.sin(p * 220) * 6;
  box(g, 650 + shake, 600, 330, 250, "orders", { fill: "pink", stroke: C.red, size: 60, sub: "503 · 503 · 503", subsize: 40 });
  // synchronised waves of retries: all four arrows fire at the same moment
  const start = c.instant - 0.02;
  if (p > start) {
    const wave = ((p - start) / 0.1) % 1;
    ys.forEach((y, i) => arrow(g, 306, y + 48, 640, 725 + (i - 1.5) * 30, { color: C.red, draw: easeOut(clamp(wave * 1.4)), sw: 5, o: 1 - seg(wave, 0.8, 1) }));
    text(g, 470, 470, "retry NOW!", { size: 50, font: F.head, weight: 700, color: C.red, o: seg(p, start, start + 0.05) });
  }
  const st = seg(p, c.storm, c.storm + 0.04);
  if (st > 0) stamp(g, 540, 1130, "retry storm", { color: C.red, size: 84, r: -6, s: lerp(1.6, 1, back(st)), o: st });
  text(g, 815, 920, "4× the traffic,\nright when it's weakest", { size: 42, font: F.head, color: C.red, weight: 700, o: seg(p, c.weak, c.weak + 0.06) });
}

// ---------------------------------------------------------------- 3 · analogy
function phone(g, x, y, s = 1) {
  const pg = group(g, { x, y, s, r: -20 });
  el("path", { d: "M-46 -18 C -46 -48 46 -48 46 -18 L 30 -6 L 18 -22 C 8 -26 -8 -26 -18 -22 L -30 -6 Z", fill: C.fill.y, stroke: C.ink, "stroke-width": 4, "stroke-linejoin": "round", filter: "url(#wobble)" }, pg);
  return pg;
}
function analogy(g, p, c) {
  const ty = 880, xs = [160, 290, 510, 900], waits = ["~1 min", "~2 min", "~4 min"];
  box(g, 600, 470, 390, 130, "pizza place", { fill: "y", size: 52, sub: "Friday · 7 pm", subsize: 36, o: seg(p, c.pizza - 0.03, c.pizza + 0.04) });
  phone(g, 200, 540, 2);
  text(g, 200, 640, "you, hungry", { size: 40, font: F.head, weight: 700, color: C.soft });
  // redialling every second: crossed out
  const r = seg(p, c.redial, c.redial + 0.05);
  if (r > 0) {
    const rg = el("g", { opacity: r * (1 - seg(p, c.m1 - 0.04, c.m1)) }, g);
    for (let i = 0; i < 10; i++) el("circle", { cx: 120 + i * 40, cy: 680, r: 12, fill: C.fill.pink, stroke: C.red, "stroke-width": 3 }, rg);
    text(rg, 330, 740, "redial every second", { size: 40, font: F.head, color: C.red, weight: 700 });
    el("path", { d: "M100 668 L 520 692", stroke: C.red, "stroke-width": 6, "stroke-linecap": "round" }, rg);
  }
  el("path", { d: `M90 ${ty} H 990`, stroke: C.soft, "stroke-width": 4, "stroke-linecap": "round" }, g);
  const appear = [c.pizza, c.m1, c.m2, c.m4 + 0.04];
  xs.forEach((x, i) => {
    const o = back(seg(p, appear[i], appear[i] + 0.05));
    if (o <= 0) return;
    const ok = i === 3, cg = group(g, { x, y: ty, s: o });
    el("circle", { r: 42, fill: ok ? C.fill.green : C.fill.pink, stroke: ok ? C.green : C.red, "stroke-width": 4, filter: "url(#wobble)" }, cg);
    text(cg, 0, 12, ok ? "✓" : "busy", { size: ok ? 50 : 30, font: F.body, weight: 700, color: ok ? C.green : C.red });
    text(cg, 0, 92, `call ${i + 1}`, { size: 36, font: F.head, weight: 700, color: C.soft });
  });
  [c.m1, c.m2, c.m4].forEach((at, i) => {
    const d = seg(p, at - 0.03, at + 0.04);
    if (d > 0) arrow(g, xs[i] + 30, ty - 50, xs[i + 1] - 30, ty - 50, { draw: easeOut(d), bend: -40 - i * 25, sw: 4, label: `wait ${waits[i]}`, lsize: 34, ly: ty - 104 - i * 22 });
  });
  // the neighbours call back at scattered times (jitter)
  const n = seg(p, c.nb, c.nb + 0.08);
  if (n > 0) {
    [[1060, [190, 330, 520, 790]], [1170, [120, 290, 610, 900]]].forEach(([y, xx], row) => {
      text(g, 90, y - 46, `neighbour ${row + 1}`, { size: 36, font: F.head, color: C.pen, weight: 700, anchor: "start", o: n });
      el("path", { d: `M90 ${y} H 990`, stroke: C.dot, "stroke-width": 3 }, g);
      xx.forEach((x, k) => { const s = back(seg(n, k * 0.15, k * 0.15 + 0.4)); if (s > 0) el("circle", { cx: x, cy: y, r: 22 * s, fill: C.fill.blue, stroke: C.pen, "stroke-width": 3 }, g); });
    });
    text(g, 540, 1265, "not all at the same second", { size: 46, font: F.head, color: C.pen, weight: 700, o: seg(p, c.nb + 0.05, c.nb + 0.12) });
  }
}

// ---------------------------------------------------------------- 4 · how it works
function how(g, p, c) {
  // which errors to retry
  const ch = seg(p, c.only, c.only + 0.05);
  box(g, 70, 470, 940, 76, "retry ✓  timeouts · 429 · 503 busy", { fill: "green", stroke: C.green, size: 40, o: ch });
  box(g, 70, 562, 940, 76, "never ✗  400 · 401 · 404 (they'll fail again)", { fill: "pink", stroke: C.red, size: 40, o: seg(p, c.only + 0.04, c.only + 0.09) });

  // attempts, each with its own timeout; waits whose window doubles, with a random pick inside
  const tys = [690, 840, 990, 1140], windows = [130, 260, 520], labels = ["0–200 ms", "0–400 ms", "0–800 ms"], picks = [0.62, 0.3, 0.77];
  const tAppear = [c.timeout, c.longer + 0.02, c.longer + 0.08, c.longer + 0.14];
  tys.forEach((y, i) => {
    const o = seg(p, tAppear[i] - 0.02, tAppear[i] + 0.03);
    if (o <= 0) return;
    box(g, 70, y, 280, 96, `try ${i + 1}`, { fill: "blue", size: 44, sub: "timeout 2 s", subsize: 32, o });
    const fail = seg(p, tAppear[i] + 0.03, tAppear[i] + 0.05);
    if (i < 3 || p > c.giveup - 0.02) text(g, 375, y + 64, "✗", { size: 56, font: F.body, weight: 700, color: C.red, o: fail });
    if (i < 3) arrow(g, 210, y + 104, 210, tys[i + 1] - 8, { draw: seg(p, tAppear[i + 1] - 0.04, tAppear[i + 1]), sw: 4, dash: true });
  });
  windows.forEach((w, i) => {
    const o = seg(p, tAppear[i + 1] - 0.03, tAppear[i + 1]);
    if (o <= 0) return;
    const wy = tys[i] + 112, wx = 430;
    const ww = w * easeOut(o);
    el("rect", { x: wx, y: wy, width: ww, height: 34, rx: 8, fill: C.fill.y, stroke: C.mustard, "stroke-width": 3, "stroke-dasharray": "10 6" }, g);
    text(g, wx, wy - 10, `wait ${labels[i]}`, { size: 34, font: F.head, weight: 700, anchor: "start", o });
    // jitter: a random moment inside the window
    const j = back(seg(p, c.random + i * 0.02, c.random + i * 0.02 + 0.04));
    if (j > 0) el("circle", { cx: wx + w * picks[i], cy: wy + 17, r: 13 * j, fill: C.red }, g);
  });
  const jl = seg(p, c.jitter, c.jitter + 0.05);
  if (jl > 0) {
    text(g, 990, 760, "● = jitter", { size: 46, font: F.head, weight: 700, color: C.red, anchor: "end", o: jl });
    text(g, 990, 806, "a random wait", { size: 36, font: F.head, color: C.soft, anchor: "end", o: jl });
  }
  const gu = seg(p, c.giveup, c.giveup + 0.04);
  if (gu > 0) box(g, 440, 1162, 560, 90, "give up → error + alert", { fill: "pink", stroke: C.red, size: 42, o: gu });
}

// ---------------------------------------------------------------- 5 · trade-off
function tradeoff(g, p, c) {
  gainPay(g, p, {
    gain: [["short blips just disappear", c.blips], ["the service gets room to recover", c.room]],
    pay: [["failures take longer to show", c.slow], ["writes need an idempotency key", c.key]],
  });
}

// ---------------------------------------------------------------- 6 · close
function close(g, p, c) {
  const xs = [190, 290, 490, 890], y = 700;
  el("path", { d: `M120 ${y} H 960`, stroke: C.soft, "stroke-width": 4 }, g);
  xs.forEach((x, i) => {
    const s = back(seg(p, i * 0.06, i * 0.06 + 0.12)), ok = i === 3;
    if (s <= 0) return;
    const cg = group(g, { x, y, s });
    el("circle", { r: 40, fill: ok ? C.fill.green : C.fill.pink, stroke: ok ? C.green : C.red, "stroke-width": 4, filter: "url(#wobble)" }, cg);
    text(cg, 0, 16, ok ? "✓" : "✗", { size: 48, font: F.body, weight: 700, color: ok ? C.green : C.red });
    if (i < 3) arrow(g, x + 30, y - 46, xs[i + 1] - 30, y - 46, { draw: easeOut(seg(p, i * 0.06 + 0.05, i * 0.06 + 0.15)), bend: -30 - i * 18, sw: 4 });
  });
  text(g, 540, 830, "wait longer · add jitter · know when to stop", { size: 42, font: F.head, weight: 700, color: C.soft, o: seg(p, 0.2, 0.35) });
  closeTitle(g, p, { title: "Retry with Backoff", tagline: "try again, but politely", titleAt: c.title, taglineAt: c.tag, size: 132 });
}

export const scenes = [
  { id: "hook", beat: "the hook", draw: hook, cues: { blink: "blinks", down: "stays down", why: "Why" } },
  { id: "problem", beat: "the problem", draw: problem, cues: { instant: "retried instantly", storm: "retry storm", weak: "weakest" } },
  { id: "analogy", beat: "the analogy", draw: analogy, cues: { pizza: "busy pizza place", redial: "redial", m1: "a minute", m2: "then two", m4: "then four", nb: "neighbours" } },
  { id: "how", beat: "how it works", draw: how, cues: { timeout: "Give every attempt", only: "Only retry", longer: "Wait longer", random: "pick a random", jitter: "That's jitter", giveup: "give up" } },
  { id: "tradeoff", beat: "the trade-off", draw: tradeoff, cues: { blips: "Short blips", room: "the service gets", slow: "Failures take", key: "writes need" } },
  { id: "close", beat: "remember it", draw: close, cues: { title: "Retry", tag: "Try again" } },
];

// storyboard: which moment of each scene to show, and a sample caption with one word highlighted
export const storyboard = [
  { p: 1, cap: ["Why?"], hi: 0 },
  { p: 0.97, cap: ["when", "it", "was", "weakest."], hi: 3 },
  { p: 0.98, cap: ["at", "the", "same", "second."], hi: 3 },
  { p: 0.97, cap: ["report", "the", "error."], hi: 2 },
  { p: 1, cap: ["charges", "twice."], hi: 0 },
  { p: 1, cap: ["but", "politely."], hi: 1 },
];
