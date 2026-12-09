// Back-of-the-Envelope Estimation: the sixth Solution Architect short (architect theme).
// Shape: explainer, told as handwriting. A meeting with no numbers, the road trip on a napkin, the same sums on
// the back of an envelope (the database is the risk, Kafka isn't), gain/pay cards, and a callback answer.
import { C, F, T, el, group, text, box, arrow, highlight, washi, stamp, db, gainPay, seg, ease, easeOut, back, lerp, clamp } from "../_kit/kit.js";

export const meta = {
  theme: "architect", vol: "ARCHITECT · VOL. 5 · QUALITIES", title: "Back of the Envelope",
  block: { vol: "VOL. 5", no: "01" },
};

// ---------- local helpers ----------
function head(g, x, y, { o = 1, color = C.ink, mood = 0 } = {}) {
  const hg = group(g, { x, y, o });
  el("circle", { cx: 0, cy: 0, r: 46, fill: C.paper, stroke: color, "stroke-width": 5, filter: "url(#wobble)" }, hg);
  el("circle", { cx: -15, cy: -8, r: 4.5, fill: color }, hg); el("circle", { cx: 15, cy: -8, r: 4.5, fill: color }, hg);
  el("path", { d: mood > 0 ? "M-16 16 Q 0 28 16 16" : mood < 0 ? "M-16 22 Q 0 10 16 22" : "M-14 18 H 14", fill: "none", stroke: color, "stroke-width": 4, "stroke-linecap": "round" }, hg);
  el("path", { d: "M-40 46 Q 0 90 40 46", fill: "none", stroke: color, "stroke-width": 5 }, hg);
  return hg;
}
function bubble(g, x, y, w, h, label, { o = 1, fill = C.paper, color = C.ink, size = 38, tx } = {}) {
  const bg = el("g", { opacity: o }, g);
  const t = tx ?? x + 50;
  el("rect", { x, y, width: w, height: h, rx: 20, fill, stroke: color, "stroke-width": 4, filter: "url(#wobble)" }, bg);
  el("path", { d: `M${t - 12} ${y + h - 2} L ${t - 4} ${y + h + 30} L ${t + 18} ${y + h - 2}`, fill, stroke: color, "stroke-width": 4, "stroke-linejoin": "round" }, bg);
  el("rect", { x: t - 10, y: y + h - 8, width: 26, height: 10, fill }, bg);
  text(bg, x + w / 2, y + h / 2 + size * 0.34, label, { size, font: F.body, weight: 700, color });
  return bg;
}
// handwritten line that "writes on" left to right with w 0..1 (a paper-coloured cover slides off it)
function written(g, x, y, str, w, { size = 46, color = C.ink, font = F.hand, anchor = "start", bg = C.paper, weight = 400 } = {}) {
  if (w <= 0) return;
  const t = text(g, x, y, str, { size, font, color, anchor, weight });
  const len = t.getComputedTextLength(), x0 = anchor === "middle" ? x - len / 2 : x;
  if (w < 1) el("rect", { x: x0 + len * w, y: y - size, width: len * (1 - w) + 6, height: size * 1.3, fill: bg }, g);
  return len;
}
// a gauge bar: value / max
function gauge(g, x, y, w, frac, { o = 1, color = C.mustard, label } = {}) {
  const gg = el("g", { opacity: o }, g);
  el("rect", { x, y, width: w, height: 44, rx: 22, fill: C.paper, stroke: C.ink, "stroke-width": 4 }, gg);
  el("rect", { x: x + 4, y: y + 4, width: Math.max(0, (w - 8) * frac), height: 36, rx: 18, fill: color }, gg);
  if (label) text(gg, x + w / 2, y + 100, label, { size: 38, font: F.head, weight: 700, color: C.soft });
}

// ---------------------------------------------------------------- 1 · hook: no numbers
function hook(g, p, c) {
  box(g, 70, 470, 940, 130, "“will it survive the holiday peak?”", { fill: "y", size: 48 });
  // a traffic line climbing to a spike
  const l = seg(p, 0.05, c.four);
  const pts = [[100, 880], [250, 860], [400, 870], [550, 830], [700, 800], [820, 700], [900, 640], [960, 880]];
  const n = Math.max(2, Math.ceil(pts.length * l));
  el("path", { d: "M" + pts.slice(0, n).map((q) => q.join(" ")).join(" L "), fill: "none", stroke: C.red, "stroke-width": 6, "stroke-linejoin": "round", filter: "url(#wobble)" }, g);
  el("path", { d: "M90 900 H 990", stroke: C.soft, "stroke-width": 3 }, g);
  if (l > 0.8) text(g, 900, 620, "peak", { size: 40, font: F.head, weight: 700, color: C.red });
  // four heads around a table, each with an empty "?" bubble
  const hd = seg(p, c.four - 0.02, c.four + 0.06), op = seg(p, c.opinions - 0.02, c.opinions + 0.06);
  [160, 400, 640, 880].forEach((x, i) => {
    head(g, x, 1030, { o: hd });
    if (op > 0) bubble(g, x - 70, 930 - 0 * i, 140, 0, "", { o: 0 });
    if (op > 0) text(g, x, 960, ["👍", "😬", "🔥", "🤷"][i], { size: 50, o: op });
  });
  const z = seg(p, c.zero - 0.02, c.zero + 0.06);
  if (z > 0) stamp(g, 540, 1220, "ZERO NUMBERS", { color: C.red, size: 62, r: -5, s: lerp(1.6, 1, back(z)), o: z });
}

// ---------------------------------------------------------------- 2 · the meeting
function problem(g, p, c) {
  const rows = [
    ["“it's fine.”", c.fine, 1, 160],
    ["“Kafka worries me.”", c.kafka, -1, 160],
    ["“remember last year's outage?”", c.outage, -1, 160],
  ];
  rows.forEach(([t, at, mood], i) => {
    const o = seg(p, at - 0.03, at + 0.05), y = 560 + i * 190;
    head(g, 140, y + 40, { o, mood });
    bubble(g, 230, y - 40, 740, 110, t, { o, size: 46, tx: 250, fill: i === 0 ? C.fill.green : C.fill.pink });
  });
  const k = seg(p, c.keep - 0.03, c.keep + 0.06);
  if (k > 0) {
    const mg = group(g, { o: k, y: lerp(30, 0, easeOut(k)), r: -1.5 });
    box(mg, 140, 1110, 800, 150, null, { fill: "paper" });
    text(mg, 180, 1162, "MINUTES · action:", { size: 34, font: F.letter, anchor: "start", color: C.soft });
    text(mg, 180, 1226, "“let's keep an eye on it” 👀", { size: 48, font: F.body, weight: 700, anchor: "start" });
  }
}

// ---------------------------------------------------------------- 3 · the napkin
function napkin(g, x, y, w, h, r = -2) {
  const ng = group(g, { x: 0, y: 0, r, ox: x + w / 2, oy: y + h / 2 });
  let d = `M${x} ${y}`;
  for (let k = 0; k <= w; k += 30) d += ` L ${x + k} ${y + (k / 30 % 2 ? 6 : 0)}`;
  d += ` L ${x + w} ${y + h}`;
  for (let k = w; k >= 0; k -= 30) d += ` L ${x + k} ${y + h - (k / 30 % 2 ? 6 : 0)}`;
  el("rect", { x: x + 12, y: y + 14, width: w, height: h, fill: "rgba(60,50,30,.12)" }, ng);
  el("path", { d: d + " Z", fill: "#FFFFFF", stroke: C.soft, "stroke-width": 3 }, ng);
  for (let k = 1; k < 4; k++) el("path", { d: `M${x + 20} ${y + k * h / 4} H ${x + w - 20}`, stroke: "rgba(39,83,201,.08)", "stroke-width": 2 }, ng);
  return ng;
}
function analogy(g, p, c) {
  const ng = napkin(g, 90, 470, 900, 640, -1.5);
  text(ng, 130, 540, "road trip", { size: 46, font: F.letter, anchor: "start", color: C.pen });
  // a little car
  const cg = group(ng, { x: 860, y: 520 });
  el("rect", { x: -50, y: -18, width: 100, height: 34, rx: 10, fill: C.fill.blue, stroke: C.pen, "stroke-width": 3 }, cg);
  el("circle", { cx: -28, cy: 18, r: 10, fill: C.ink }, cg); el("circle", { cx: 28, cy: 18, r: 10, fill: C.ink }, cg);
  const l1 = seg(p, c.km - 0.02, c.hours + 0.02), l2 = seg(p, c.tank - 0.02, c.stop + 0.03);
  written(ng, 140, 640, "900 km ÷ 100 km/h", l1, { size: 52, bg: "#FFFFFF" });
  written(ng, 140, 720, "= 9 h driving", seg(p, c.hours - 0.02, c.hours + 0.05), { size: 56, color: C.ink, bg: "#FFFFFF" });
  written(ng, 140, 830, "600 km a tank", l2, { size: 52, bg: "#FFFFFF" });
  written(ng, 140, 910, "= 1 fuel stop", seg(p, c.stop - 0.02, c.stop + 0.05), { size: 56, bg: "#FFFFFF" });
  const fu = seg(p, c.fuel - 0.02, c.fuel + 0.05), dr = seg(p, c.drive - 0.02, c.drive + 0.06);
  if (fu > 0) text(ng, 620, 910, "fine ✓", { size: 52, font: F.hand, color: C.green, anchor: "start", o: fu });
  if (dr > 0) {
    el("ellipse", { cx: 260, cy: 702, rx: 150 * easeOut(dr) + 1, ry: 50, fill: "none", stroke: C.red, "stroke-width": 5, transform: "rotate(-3 260 702)" }, ng);
    text(ng, 450, 716, "← the real problem", { size: 48, font: F.hand, color: C.red, anchor: "start", o: dr });
  }
  text(g, 540, 1220, "rough · quick · enough to see what matters", { size: 42, font: F.head, weight: 700, color: C.soft, o: seg(p, c.fuel, c.fuel + 0.1) });
}

// ---------------------------------------------------------------- 4 · the envelope
function how(g, p, c) {
  // back of an envelope
  const eg = group(g, { r: 1, ox: 540, oy: 800 });
  el("rect", { x: 80, y: 470, width: 920, height: 660, rx: 8, fill: "#FFF7E6", stroke: C.ink, "stroke-width": 4, filter: "url(#wobble)" }, eg);
  el("path", { d: "M80 470 L 540 760 L 1000 470 M80 1130 L 420 860 M1000 1130 L 660 860", fill: "none", stroke: "rgba(36,33,30,.18)", "stroke-width": 3 }, eg);
  const bg = "#FFF7E6", L = [
    ["27,000 orders / day", c.orders, C.ink],
    ["peak ≈ 12 / s", c.peak, C.ink],
    ["× 5 design → 60 / s", c.five, C.ink],
    ["× 30 db writes → 1,800 / s", c.writes, C.ink],
    ["db max ≈ 2,400 / s", c.max, C.red],
    ["Kafka: 600 msg/s · easy ✓", c.kafka, C.green],
  ];
  L.forEach(([t, at, col], i) => {
    const w = seg(p, at - 0.02, at + 0.05);
    // a soft backing so the envelope's fold lines don't cross the writing
    if (w > 0) el("rect", { x: 120, y: 500 + i * 98, width: 840, height: 76, rx: 8, fill: bg }, eg);
    written(eg, 140, 560 + i * 98, t, w, { size: 52, color: col, bg });
  });
  const mx = seg(p, c.max + 0.02, c.max + 0.08);
  if (mx > 0) {
    el("ellipse", { cx: 370, cy: 934, rx: 270 * easeOut(mx) + 1, ry: 50, fill: "none", stroke: C.red, "stroke-width": 5 }, eg);
  }
  const gg = seg(p, c.max - 0.02, c.max + 0.06);
  if (gg > 0) gauge(g, 160, 1180, 760, 0.75 * easeOut(gg), { o: gg, color: C.mustard, label: "database: 75 % of its limit at peak" });
}

// ---------------------------------------------------------------- 5 · trade-off
function tradeoff(g, p, c) {
  gainPay(g, p, {
    gain: [["the real risk", c.risk], ["in twenty minutes", c.mins]],
    pay: [["round numbers", c.round], ["→ write assumptions down", c.write]],
  });
}

// ---------------------------------------------------------------- 6 · close: the answer
function close(g, p, c) {
  box(g, 70, 470, 940, 130, "“so, will it hold?”", { fill: "y", size: 52 });
  const k = seg(p, c.kafka - 0.02, c.kafka + 0.06), d = seg(p, c.watch - 0.02, c.watch + 0.06);
  if (k > 0) {
    const kg = group(g, { o: k, y: lerp(30, 0, easeOut(k)) });
    box(kg, 70, 660, 440, 300, null, { fill: "green", stroke: C.green });
    text(kg, 290, 760, "Kafka", { size: 60, font: F.letter });
    text(kg, 290, 860, "✓ holds", { size: 56, font: F.body, weight: 700, color: C.green });
    text(kg, 290, 920, "600 of 50,000+", { size: 34, font: F.head, weight: 700, color: C.soft });
  }
  if (d > 0) {
    const dg = group(g, { o: d, y: lerp(30, 0, easeOut(d)) });
    box(dg, 570, 660, 440, 300, null, { fill: "orange", stroke: C.mustard });
    db(dg, 640, 690, 90, 120, null, { fill: "paper" });
    text(dg, 860, 760, "database", { size: 52, font: F.letter });
    text(dg, 790, 880, "👀 watch it", { size: 52, font: F.body, weight: 700, color: C.mustard });
    text(dg, 790, 932, "1,800 of 2,400", { size: 34, font: F.head, weight: 700, color: C.soft });
  }
  const ln = seg(p, c.watch, lerp(c.watch, 1, 0.5)); // the beat ends on "database": land by p = 1
  if (ln > 0) {
    highlight(g, 80, 1040, 920 * easeOut(ln) + 1, 150, { color: C.fill.y });
    text(g, 540, 1100, "twenty minutes of maths\nbeat an hour of opinions", { size: 50, lh: 1.1, font: F.letter, o: ln });
  }
  const s = seg(p, lerp(c.watch, 1, 0.55), 1);
  if (s > 0) stamp(g, 860, 1270, "Jef's Notes", { color: C.mustard, size: 42, r: 8, s: lerp(1.6, 1, back(s)), o: s });
}

export const scenes = [
  { id: "hook", beat: "the question", draw: hook, cues: { four: "Four people", opinions: "Four opinions", zero: "Zero numbers" } },
  { id: "problem", beat: "the meeting", draw: problem, cues: { fine: "it's fine", kafka: "worries about", outage: "last year's", keep: "keep an eye" } },
  { id: "analogy", beat: "the napkin", draw: analogy, cues: { km: "Nine hundred", hours: "nine hours", tank: "Six hundred", stop: "one fuel stop", fuel: "Fuel isn't", drive: "The driving" } },
  { id: "how", beat: "the envelope", draw: how, cues: { orders: "Twenty-seven", peak: "Peak", five: "five times", writes: "Thirty database", max: "tops out", kafka: "Kafka?" } },
  { id: "tradeoff", beat: "gain · pay", draw: tradeoff, cues: { risk: "the real risk", mins: "twenty minutes", round: "round numbers", write: "write your" } },
  { id: "close", beat: "the answer", draw: close, cues: { kafka: "Kafka will", watch: "Watch the database" } },
];

export const storyboard = [
  { p: 1, cap: ["Zero", "numbers."], hi: 0 },
  { p: 1, cap: ["keep", "an", "eye", "on", "it."], hi: 2 },
  { p: 1, cap: ["The", "driving", "is."], hi: 1 },
  { p: 1, cap: ["Six", "hundred", "messages."], hi: 2 },
  { p: 1, cap: ["assumptions", "down."], hi: 0 },
  { p: 1, cap: ["Watch", "the", "database."], hi: 2 },
];
