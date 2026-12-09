// Bulkhead short: six scenes. Each draw(g, p, c) paints its scene at local progress p (0..1)
// of its beat; c holds the cue points (same 0..1 scale) where the phrases in `cues` are spoken.
import { C, F, el, group, text, box, arrow, highlight, stamp, gainPay, closeTitle, seg, ease, easeOut, back, lerp, clamp } from "../_kit/kit.js";

export const meta = { vol: "VOL. 1 · DISTRIBUTED", title: "Bulkhead" };
const WATER = "rgba(35,57,91,.32)", WATER_LINE = "#23395B";

// a grid of thread cells; state(k) -> "free" | "busy" | "stuck"
function cells(g, x, y, cols, rows, state, { w = 56, h = 64, gap = 14 } = {}) {
  for (let k = 0; k < cols * rows; k++) {
    const s = state(k);
    if (s === null) continue;
    const cx = x + (k % cols) * (w + gap), cy = y + Math.floor(k / cols) * (h + gap);
    el("rect", { x: cx, y: cy, width: w, height: h, rx: 8,
      fill: s === "stuck" ? C.fill.pink : s === "busy" ? C.fill.blue : C.paper,
      stroke: s === "stuck" ? C.red : s === "busy" ? C.pen : C.soft, "stroke-width": 3 }, g);
  }
}
// spinner: a ring with a gap that turns with p
function spinner(g, x, y, r, p, color = C.soft) {
  const a = p * 40;
  el("circle", { cx: x, cy: y, r, fill: "none", stroke: C.dot, "stroke-width": 7 }, g);
  el("path", { d: `M${x + r * Math.cos(a)} ${y + r * Math.sin(a)} A ${r} ${r} 0 0 1 ${x + r * Math.cos(a + 1.6)} ${y + r * Math.sin(a + 1.6)}`, fill: "none", stroke: color, "stroke-width": 7, "stroke-linecap": "round" }, g);
}

// ---------------------------------------------------------------- 1 · hook
function hook(g, p, c) {
  box(g, 110, 470, 860, 640, null, { fill: "paper" });
  el("rect", { x: 110, y: 470, width: 860, height: 80, rx: 16, fill: C.fill.y }, g);
  text(g, 150, 525, "my-shop.example", { size: 40, font: F.head, weight: 700, anchor: "start", color: C.soft });
  // reviews: fine, then spinning forever
  const slow = p > c.slow;
  box(g, 160, 590, 760, 150, null, { fill: slow ? "pink" : "paper", stroke: slow ? C.red : C.ink });
  text(g, 200, 680, "★★★★☆ reviews", { size: 50, font: F.body, weight: 700, anchor: "start" });
  if (slow) { spinner(g, 820, 665, 32, p, C.red); text(g, 700, 726, "still loading…", { size: 34, font: F.head, color: C.red, weight: 700, o: seg(p, c.slow, c.slow + 0.06) }); }
  else text(g, 880, 680, "✓", { size: 56, font: F.body, weight: 700, color: C.green, anchor: "end" });
  // cart: fine, then broken too
  const down = p > c.nobody;
  box(g, 160, 770, 760, 120, "🛒  cart · 3 items", { fill: down ? "pink" : "green", stroke: down ? C.red : C.green, size: 48 });
  // checkout button
  const cb = group(g, { x: 540, y: 990, s: down ? lerp(1.15, 1, seg(p, c.nobody, c.nobody + 0.05)) : 1 });
  el("rect", { x: -260, y: -60, width: 520, height: 120, rx: 60, fill: down ? C.fill.pink : C.fill.green, stroke: down ? C.red : C.green, "stroke-width": 5, filter: "url(#wobble)" }, cb);
  text(cb, 0, 18, down ? "✗ checkout failed" : "checkout →", { size: 54, font: F.body, weight: 700, color: down ? C.red : C.ink });
  const q = seg(p, c.how, c.how + 0.1);
  if (q > 0) {
    highlight(g, 160, 1180, 760, 100, { draw: easeOut(q) });
    text(g, 540, 1256, "one small feature?", { size: 84, font: F.letter, weight: 700, o: q });
  }
}

// ---------------------------------------------------------------- 2 · problem
function problem(g, p, c) {
  box(g, 60, 480, 560, 580, null, { fill: "paper" });
  text(g, 340, 540, "shop service", { size: 50, font: F.body, weight: 700 });
  text(g, 340, 586, "1 shared pool · 50 threads", { size: 38, font: F.head, weight: 700, color: C.soft });
  // the 50 cells fill up with calls stuck on Reviews
  const fill = seg(p, c.grabbed - 0.04, c.waited + 0.04);
  cells(g, 96, 620, 10, 5, (k) => (k < Math.round(fill * 50) ? "stuck" : "free"), { w: 38, h: 58, gap: 14 });
  if (fill >= 1) text(g, 340, 1030, "all 50 waiting on reviews", { size: 38, font: F.head, weight: 700, color: C.red });

  box(g, 700, 500, 300, 130, "reviews", { fill: "pink", stroke: C.red, size: 48, sub: "slow: 20 s", subsize: 34 });
  box(g, 700, 700, 300, 120, "cart", { fill: "green", stroke: C.green, size: 48, sub: "healthy", subsize: 32, o: seg(p, c.fine - 0.04, c.fine) });
  box(g, 700, 880, 300, 120, "checkout", { fill: "green", stroke: C.green, size: 48, sub: "healthy", subsize: 32, o: seg(p, c.fine - 0.04, c.fine) });
  arrow(g, 626, 600, 694, 570, { color: C.red, draw: easeOut(seg(p, c.grabbed - 0.04, c.grabbed + 0.02)), sw: 5 });
  const nt = seg(p, c.nothread, c.nothread + 0.05);
  if (nt > 0) {
    arrow(g, 626, 760, 694, 760, { color: C.red, dash: true, draw: easeOut(nt) });
    arrow(g, 626, 940, 694, 940, { color: C.red, dash: true, draw: easeOut(nt) });
    stamp(g, 540, 1180, "no thread left", { color: C.red, size: 76, r: -5, s: lerp(1.6, 1, back(nt)), o: nt });
  }
}

// ---------------------------------------------------------------- 3 · analogy
// side view of a hull with 5 compartments; `walls` 0..1 draws the bulkheads in, `flood` 0..1 fills compartment 2
function hull(g, { x = 90, y = 700, w = 900, h = 300, walls = 1, flood = 0, bob = 0, hole = 0, labels = true } = {}) {
  const hg = group(g, { x: 0, y: bob });
  const n = 5, top = y, bot = y + h, inset = 70;
  const d = `M${x} ${top} H ${x + w} L ${x + w - inset} ${bot} H ${x + inset} Z`;
  el("path", { d, fill: C.paper, stroke: C.ink, "stroke-width": 6, "stroke-linejoin": "round", filter: "url(#wobble)" }, hg);
  // water inside compartment 2 (index 1)
  const cw = w / n, fx = x + cw, fy = bot - (h - 20) * flood;
  if (flood > 0) el("path", { d: `M${fx + 6} ${fy} q 30 -12 60 0 t 60 0 t 54 0 L ${fx + cw - 6} ${bot - 4} L ${fx + 6} ${bot - 4} Z`, fill: WATER, stroke: WATER_LINE, "stroke-width": 3 }, hg);
  // bulkheads
  for (let i = 1; i < n; i++) {
    const wx = x + cw * i, t = clamp(walls * (n - 1) - (i - 1));
    if (t > 0) el("path", { d: `M${wx} ${top} V ${lerp(top, bot, t)}`, stroke: C.pen, "stroke-width": 9, "stroke-linecap": "round", filter: "url(#wobble)" }, hg);
  }
  // deckhouse + funnel
  el("path", { d: `M${x + 380} ${top} V ${top - 90} H ${x + 560} V ${top}`, fill: C.fill.y, stroke: C.ink, "stroke-width": 5, filter: "url(#wobble)" }, hg);
  el("path", { d: `M${x + 500} ${top - 90} V ${top - 160} H ${x + 540} V ${top - 90}`, fill: C.fill.pink, stroke: C.ink, "stroke-width": 5 }, hg);
  if (hole > 0) {
    el("circle", { cx: fx + cw / 2, cy: bot - 30, r: 16 * hole, fill: C.ink }, hg);
    text(hg, fx + cw / 2, bot + 70, "hole!", { size: 46, font: F.head, weight: 700, color: C.red, o: hole });
  }
  if (labels && walls >= 1 && flood > 0.6)
    for (let i = 0; i < n; i++) if (i !== 1) text(hg, x + cw * i + cw / 2, top + h / 2 + 14, "dry", { size: 40, font: F.head, weight: 700, color: C.green });
  return hg;
}
function sea(g, y, p) {
  const ph = (p * 6) % 1 * 120;
  let d = `M${-ph} ${y}`;
  for (let x = -ph; x < 1140; x += 120) d += ` q 30 -16 60 0 t 60 0`;
  el("path", { d, fill: "none", stroke: C.pen, "stroke-width": 4, "stroke-linecap": "round", opacity: 0.7 }, g);
  el("path", { d: `M40 ${y + 40} q 30 -12 60 0 t 60 0 t 60 0 t 60 0 t 60 0 t 60 0 t 60 0 t 60 0 t 60 0 t 60 0 t 60 0 t 60 0 t 60 0 t 60 0 t 60 0 t 60 0`, fill: "none", stroke: C.pen, "stroke-width": 3, opacity: 0.35 }, g);
}
function analogy(g, p, c) {
  const walls = easeOut(seg(p, c.walls - 0.03, c.walls + 0.12));
  const hole = back(seg(p, c.hole - 0.02, c.hole + 0.03)), flood = easeOut(seg(p, c.hole, c.stop + 0.06));
  const afloat = seg(p, c.afloat - 0.02, c.afloat + 0.06);
  el("rect", { x: 0, y: 940, width: 1080, height: 170, fill: "rgba(35,57,91,.10)" }, g);
  sea(g, 940, p);
  hull(g, { walls, flood, hole, bob: Math.sin(p * 14) * 6 * (0.4 + afloat) });
  el("rect", { x: 0, y: 944, width: 1080, height: 80, fill: "rgba(35,57,91,.10)" }, g);
  const wl = seg(p, c.walls + 0.05, c.walls + 0.12);
  if (wl > 0) {
    text(g, 540, 520, "watertight walls = bulkheads", { size: 50, font: F.head, weight: 700, color: C.pen, o: wl });
    arrow(g, 700, 545, 806, 730, { color: C.pen, sw: 4, draw: wl, bend: -20 });
  }
  if (afloat > 0) stamp(g, 540, 1180, "still afloat", { color: C.green, size: 72, r: -5, s: lerp(1.6, 1, back(afloat)), o: afloat });
}

// ---------------------------------------------------------------- 4 · how it works
function how(g, p, c) {
  const pools = [
    { name: "reviews pool · 20", at: c.twenty, svc: "reviews", n: 20, cols: 10 },
    { name: "cart pool · 15", at: c.cart, svc: "cart", n: 15, cols: 8 },
    { name: "checkout pool · 15", at: c.checkout, svc: "checkout", n: 15, cols: 8 },
  ];
  const full = seg(p, c.fills - 0.04, c.fills + 0.06), working = p > c.keep;
  pools.forEach((pl, i) => {
    const y = 480 + i * 270, o = seg(p, pl.at - 0.03, pl.at + 0.03);
    if (o <= 0) return;
    const og = el("g", { opacity: o }, g);
    const bad = i === 0;
    box(og, 60, y, 560, 220, null, { fill: "paper", stroke: bad && full > 0.5 ? C.red : C.ink });
    text(og, 90, y + 50, pl.name, { size: 42, font: F.head, weight: 700, anchor: "start" });
    cells(og, 90, y + 74, pl.cols, Math.ceil(pl.n / pl.cols), (k) => {
      if (k >= pl.n) return null;
      if (bad) return k < Math.round(full * pl.n) ? "stuck" : "free";
      return k < 3 + Math.round(Math.sin(p * 30 + i) + 1) ? "busy" : "free";
    }, { w: 40, h: 52, gap: 12 });
    box(og, 760, y + 50, 260, 120, pl.svc, { fill: bad ? "pink" : "green", stroke: bad ? C.red : C.green, size: 44, sub: bad ? "slow" : "healthy", subsize: 32 });
    if (bad) {
      const ff = seg(p, c.fast - 0.02, c.fast + 0.05);
      arrow(og, 626, y + 110, 752, y + 110, { color: C.red, draw: Math.max(0.0001, easeOut(o)) });
      if (ff > 0) text(og, 890, y + 214, "full → fail fast", { size: 40, font: F.head, weight: 700, color: C.red, o: ff });
    } else {
      arrow(og, 626, y + 110, 752, y + 110, { color: C.green, draw: easeOut(o) });
      if (working) text(og, 890, y + 214, "✓ still works", { size: 40, font: F.head, weight: 700, color: C.green, o: seg(p, c.keep, c.keep + 0.05) });
    }
  });
}

// ---------------------------------------------------------------- 5 · trade-off
function tradeoff(g, p, c) {
  gainPay(g, p, {
    gain: [["one slow neighbour can't sink all", c.neighbour], ["the damage stays small", c.damage]],
    pay: [["pools to size and watch", c.size], ["some capacity sits idle", c.idle]],
  });
}

// ---------------------------------------------------------------- 6 · close
function close(g, p, c) {
  const sg = group(g, { x: 108, y: 0, s: 0.8, ox: 540, oy: 700 });
  hull(sg, { y: 640, h: 240, walls: 1, flood: easeOut(seg(p, 0.05, 0.3)), labels: false, bob: Math.sin(p * 10) * 4 });
  closeTitle(g, p, { title: "Bulkhead", tagline: "don't share one bucket of threads", titleAt: c.title, taglineAt: c.tag });
}

export const scenes = [
  { id: "hook", beat: "the hook", draw: hook, cues: { slow: "got slow", nobody: "nobody can", how: "How does" } },
  { id: "problem", beat: "the problem", draw: problem, cues: { grabbed: "grabbed them all", waited: "and waited", fine: "Cart and checkout", nothread: "no thread" } },
  { id: "analogy", beat: "the analogy", draw: analogy, cues: { walls: "watertight walls", hole: "A hole", stop: "stop the water", afloat: "stays afloat" } },
  { id: "how", beat: "how it works", draw: how, cues: { twenty: "twenty threads", cart: "fifteen for cart", checkout: "fifteen for checkout", fills: "fills its pool", fast: "fail fast", keep: "keep working" } },
  { id: "tradeoff", beat: "the trade-off", draw: tradeoff, cues: { neighbour: "One slow", damage: "the damage", size: "Pools to size", idle: "some spare" } },
  { id: "close", beat: "remember it", draw: close, cues: { title: "Bulkhead", tag: "Don't share" } },
];

// storyboard: which moment of each scene to show, and a sample caption with one word highlighted
export const storyboard = [
  { p: 1, cap: ["the", "whole", "shop?"], hi: 2 },
  { p: 1, cap: ["no", "thread", "was", "left."], hi: 1 },
  { p: 1, cap: ["stays", "afloat."], hi: 1 },
  { p: 1, cap: ["and", "keep", "working."], hi: 2 },
  { p: 1, cap: ["sits", "idle."], hi: 1 },
  { p: 1, cap: ["bucket", "of", "threads."], hi: 0 },
];
