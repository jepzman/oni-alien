// Anti-Corruption Layer: the fifth Solution Architect short (architect theme).
// Shape: "the mistake". A vendor's words leak into your system, the interpreter at a summit, the translation
// layer at the border (with a build check), the price as a price tag, and a joke close: plug it in, don't let it move in.
import { C, F, T, el, group, text, box, arrow, highlight, washi, stamp, seg, ease, easeOut, back, lerp, clamp } from "../_kit/kit.js";

export const meta = {
  theme: "architect", vol: "ARCHITECT · VOL. 4 · INTEGRATION", title: "Anti-Corruption Layer",
  block: { vol: "VOL. 4", no: "05" },
};
const VEND = "#EE6A2F", VEND_FILL = "rgba(238,106,47,.20)", OURS = "#0E9A8A", OURS_FILL = "rgba(14,154,138,.18)";

// ---------- local helpers ----------
function person(g, x, y, { s = 1, o = 1, color = C.ink, headset = false } = {}) {
  const pg = group(g, { x, y, s, o });
  el("circle", { cx: 0, cy: 0, r: 26, fill: C.paper, stroke: color, "stroke-width": 4 }, pg);
  el("path", { d: "M0 26 V 100 M0 100 L -26 150 M0 100 L 26 150 M-38 52 L 0 44 L 38 52", fill: "none", stroke: color, "stroke-width": 4, "stroke-linecap": "round" }, pg);
  if (headset) {
    el("path", { d: "M-28 -4 A 28 28 0 0 1 28 -4", fill: "none", stroke: C.ink, "stroke-width": 5 }, pg);
    el("rect", { x: -34, y: -8, width: 10, height: 18, rx: 3, fill: C.ink }, pg); el("rect", { x: 24, y: -8, width: 10, height: 18, rx: 3, fill: C.ink }, pg);
  }
  return pg;
}
function bubble(g, x, y, w, h, label, { color = C.ink, fill = C.paper, o = 1, size = 40, tail = "left" } = {}) {
  const bg = el("g", { opacity: o }, g);
  el("rect", { x, y, width: w, height: h, rx: 22, fill, stroke: color, "stroke-width": 4, filter: "url(#wobble)" }, bg);
  const tx = tail === "left" ? x + 40 : x + w - 40;
  el("path", { d: `M${tx - 14} ${y + h - 2} L ${tx + (tail === "left" ? -20 : 20)} ${y + h + 34} L ${tx + 16} ${y + h - 2}`, fill, stroke: color, "stroke-width": 4, "stroke-linejoin": "round" }, bg);
  el("rect", { x: tx - 12, y: y + h - 8, width: 26, height: 10, fill }, bg);
  text(bg, x + w / 2, y + h / 2 + size * 0.34, label, { size, font: F.body, weight: 700, color });
  return bg;
}
function plug(g, x, y, { o = 1, r = 0 } = {}) {
  const pg = group(g, { x, y, o, r });
  el("rect", { x: -26, y: -22, width: 52, height: 44, rx: 8, fill: C.fill.y, stroke: C.ink, "stroke-width": 4 }, pg);
  el("path", { d: "M26 -10 H 46 M26 10 H 46", stroke: C.ink, "stroke-width": 6, "stroke-linecap": "round" }, pg);
  return pg;
}

// ---------------------------------------------------------------- 1 · the mistake
function mistake(g, p, c) {
  const m = seg(p, c.mistake - 0.05, c.mistake + 0.05);
  stamp(g, 300, 520, "THE MISTAKE", { color: C.red, size: 62, r: -6, s: lerp(1.6, 1, back(m)), o: m });
  box(g, 70, 640, 400, 240, "your system", { fill: OURS_FILL, stroke: OURS, size: 52 });
  box(g, 640, 640, 370, 240, "vendor's system", { fill: VEND_FILL, stroke: VEND, size: 46, sub: "a warehouse app", subsize: 34 });
  const pl = seg(p, c.plug - 0.03, c.plug + 0.08);
  if (pl > 0) {
    el("path", { d: `M470 760 C 520 760, 520 ${lerp(860, 760, pl)}, ${lerp(520, 560, pl)} 760`, fill: "none", stroke: C.ink, "stroke-width": 6 }, g);
    plug(g, lerp(520, 584, easeOut(pl)), 760, { o: pl });
  }
  const wk = seg(p, c.weeks - 0.02, c.weeks + 0.05);
  if (wk > 0) washi(g, 640, 930, 340, "2 WEEKS LATER", { size: 34, r: 2, color: T.tapes[2] });
  const lg = seg(p, c.lang - 0.02, c.lang + 0.06);
  if (lg > 0) {
    bubble(g, 90, 1040, 620, 120, "“article? wave? bin?”", { color: VEND, fill: VEND_FILL, o: lg, size: 50 });
    text(g, 400, 1240, "…you speak the vendor's language", { size: 40, font: F.head, weight: 700, color: C.soft, o: lg });
  }
}

// ---------------------------------------------------------------- 2 · the leak
function leak(g, p, c) {
  box(g, 600, 460, 410, 120, null, { fill: VEND_FILL, stroke: VEND });
  text(g, 805, 512, "vendor says:", { size: 34, font: F.head, weight: 700, color: C.soft });
  text(g, 805, 560, "article · wave · bin", { size: 44, font: F.body, weight: 700, color: VEND });
  const rp = seg(p, c.replace - 0.02, c.replace + 0.1);
  box(g, 70, 640, 940, 570, null, { fill: OURS_FILL, stroke: OURS });
  if (rp > 0) el("rect", { x: 74, y: 644, width: 932, height: 562 * easeOut(rp), rx: 14, fill: VEND_FILL }, g);
  text(g, 100, 690, "your system", { size: 40, font: F.letter, color: OURS, anchor: "start" });
  const rows = [
    ["orders table", "article_id", c.ids, "a column"],
    ["your team", "“the wave is late”", c.waves, "the words"],
    ["picker screen", "BIN B-07-3", c.bins, "the screens"],
  ];
  rows.forEach(([where, word, at, what], i) => {
    const o = seg(p, at - 0.03, at + 0.04), y = 730 + i * 160;
    box(g, 110, y, 860, 130, null, { fill: "paper" });
    text(g, 140, y + 50, where, { size: 34, font: F.letter, color: C.soft, anchor: "start" });
    text(g, 140, y + 100, o > 0 ? word : "…", { size: 46, font: F.body, weight: 700, color: o > 0 ? VEND : C.soft, anchor: "start", o: Math.max(0.4, o) });
    if (o > 0) {
      arrow(g, 990, 586, 990, y + 62, { color: VEND, dash: true, draw: easeOut(o), sw: 4 });
      text(g, 950, y + 100, "leaked", { size: 34, font: F.head, weight: 700, color: VEND, anchor: "end", o });
    }
  });
  if (rp > 0.5) stamp(g, 540, 1280, "their model, not yours", { color: C.red, size: 50, r: -4, s: lerp(1.5, 1, back(seg(rp, 0.5, 1))), o: seg(rp, 0.5, 1) });
}

// ---------------------------------------------------------------- 3 · the interpreter
function interpreter(g, p, c) {
  washi(g, 70, 452, 260, "A SUMMIT", { size: 34, r: -2, color: T.tapes[1] });
  // the table
  el("path", { d: "M80 1060 H 1000", stroke: C.ink, "stroke-width": 10, "stroke-linecap": "round", filter: "url(#wobble)" }, g);
  el("path", { d: "M140 1060 V 1180 M940 1060 V 1180", stroke: C.ink, "stroke-width": 8 }, g);
  const a = seg(p, 0, 0.08);
  [130, 250].forEach((x) => person(g, x, 860, { color: OURS, o: a }));
  [830, 950].forEach((x) => person(g, x, 860, { color: VEND, o: a }));
  bubble(g, 70, 620, 330, 110, "“product”", { color: OURS, fill: OURS_FILL, o: a, size: 46 });
  bubble(g, 680, 620, 330, 110, "“article”", { color: VEND, fill: VEND_FILL, o: a, size: 46, tail: "right" });
  const nb = seg(p, c.nobody - 0.02, c.nobody + 0.08);
  if (nb > 0) text(g, 540, 1260, "nobody learns the other language", { size: 46, font: F.head, weight: 700, color: C.soft, o: nb });
  const it = seg(p, c.interp - 0.02, c.interp + 0.06);
  if (it > 0) {
    person(g, 540, 860, { headset: true, o: it });
    text(g, 540, 1120, "interpreter", { size: 44, font: F.letter, color: C.ink, o: it });
  }
  const bw = seg(p, c.both - 0.03, c.both + 0.08);
  if (bw > 0) {
    arrow(g, 410, 800, 490, 800, { color: OURS, draw: easeOut(bw), sw: 6 });
    arrow(g, 670, 830, 590, 830, { color: VEND, draw: easeOut(bw), sw: 6 });
    arrow(g, 590, 770, 670, 770, { color: OURS, draw: easeOut(bw), sw: 6 });
    arrow(g, 490, 860, 410, 860, { color: VEND, draw: easeOut(bw), sw: 6 });
  }
}

// ---------------------------------------------------------------- 4 · the layer
function how(g, p, c) {
  const o0 = seg(p, 0, 0.06), lay = seg(p, c.layer - 0.03, c.adapter + 0.05);
  const hg = group(g, { o: o0 });
  box(hg, 60, 470, 300, 680, null, { fill: OURS_FILL, stroke: OURS });
  text(hg, 210, 530, "your system", { size: 42, font: F.letter, color: OURS });
  box(hg, 720, 470, 300, 680, null, { fill: VEND_FILL, stroke: VEND });
  text(hg, 870, 530, "vendor", { size: 42, font: F.letter, color: VEND });
  if (lay > 0) {
    el("rect", { x: 380, y: 470, width: 320, height: 680 * easeOut(lay), rx: 14, fill: C.fill.y, stroke: C.ink, "stroke-width": 4, "stroke-dasharray": "14 10" }, g);
    text(g, 540, 520, "anti-corruption", { size: 36, font: F.letter, o: lay });
    text(g, 540, 560, "layer", { size: 36, font: F.letter, o: lay });
  }
  [["product", "article", c.article], ["location", "bin", c.bin], ["pick batch", "wave", c.wave]].forEach(([ours, theirs, at], i) => {
    const o = seg(p, at - 0.02, at + 0.05), y = 680 + i * 140;
    if (o <= 0) return;
    text(g, 870, y, theirs, { size: 48, font: F.body, weight: 700, color: VEND, o });
    arrow(g, 790 - 0 * o, y - 14, 620, y - 14, { color: C.ink, draw: easeOut(seg(o, 0.2, 1)), sw: 5 });
    arrow(g, 460, y - 14, 330, y - 14, { color: C.ink, draw: easeOut(seg(o, 0.5, 1)), sw: 5 });
    text(g, 210, y, ours, { size: 46, font: F.body, weight: 700, color: OURS, o: seg(o, 0.6, 1) });
    text(g, 540, y, "translate", { size: 30, font: F.head, weight: 700, color: C.soft, o });
  });
  // the bypass: a module calls the vendor directly, and the build fails
  const by = seg(p, c.nothing - 0.02, c.fails + 0.02), fl = seg(p, c.fails - 0.01, c.fails + 0.05);
  if (by > 0) {
    arrow(g, 210, 1090, 870, 1090, { color: C.red, dash: true, draw: easeOut(by), sw: 5, bend: -40 });
    text(g, 210, 1070, "a shortcut?", { size: 36, font: F.head, weight: 700, color: C.red, o: by });
  }
  if (fl > 0) stamp(g, 540, 1250, "BUILD FAILS ✗", { color: C.red, size: 56, r: -5, s: lerp(1.6, 1, back(fl)), o: fl });
}

// ---------------------------------------------------------------- 5 · the price tag
function price(g, p, c) {
  const pr = seg(p, 0, 0.08);
  // a hanging price tag
  const tg = group(g, { x: 300, y: 500, r: lerp(-8, -3, easeOut(pr)), o: pr });
  el("path", { d: "M0 0 L 380 0 L 440 80 L 380 160 L 0 160 Z", fill: C.fill.y, stroke: C.ink, "stroke-width": 5, "stroke-linejoin": "round", filter: "url(#wobble)" }, tg);
  el("circle", { cx: 390, cy: 80, r: 12, fill: C.paper, stroke: C.ink, "stroke-width": 4 }, tg);
  el("path", { d: "M402 80 C 460 40, 480 -30, 540 -60", fill: "none", stroke: C.soft, "stroke-width": 3 }, tg);
  text(tg, 24, 56, "THE PRICE", { size: 40, font: F.letter, anchor: "start", color: C.red });
  text(tg, 24, 102, "one more layer", { size: 40, font: F.body, weight: 700, anchor: "start" });
  text(tg, 24, 142, "+ keep it in sync", { size: 34, font: F.head, weight: 700, anchor: "start", color: C.soft, o: seg(p, c.sync - 0.02, c.sync + 0.05) });
  const po = seg(p, c.payoff - 0.02, c.payoff + 0.06);
  if (po > 0) {
    const pg = group(g, { o: po, y: lerp(30, 0, easeOut(po)) });
    text(pg, 70, 790, "THE PAYOFF: change vendors, and you rewrite…", { size: 40, font: F.letter, anchor: "start", color: OURS });
    // two bars: one adapter vs half your system
    const a1 = seg(p, c.one - 0.02, c.one + 0.06), a2 = seg(p, c.half - 0.02, c.half + 0.08);
    el("rect", { x: 70, y: 840, width: 160 * easeOut(a1), height: 90, rx: 10, fill: C.fill.green, stroke: OURS, "stroke-width": 4 }, pg);
    if (a1 > 0.5) text(pg, 250, 900, "1 adapter ✓", { size: 46, font: F.body, weight: 700, color: OURS, anchor: "start" });
    el("rect", { x: 70, y: 980, width: 900 * easeOut(a2), height: 90, rx: 10, fill: C.fill.pink, stroke: C.red, "stroke-width": 4, opacity: a2 > 0 ? 1 : 0 }, pg);
    if (a2 > 0.5) {
      text(pg, 520, 1040, "half your system", { size: 46, font: F.body, weight: 700, color: C.red });
      el("path", { d: `M60 1025 L ${lerp(60, 990, seg(a2, 0.6, 1))} 1025`, stroke: C.red, "stroke-width": 8, "stroke-linecap": "round" }, pg);
      text(pg, 980, 1130, "not this", { size: 40, font: F.head, weight: 700, color: C.red, anchor: "end", o: seg(a2, 0.6, 1) });
    }
  }
}

// ---------------------------------------------------------------- 6 · close: plug it in, don't let it move in
function close(g, p, c) {
  // your house
  el("path", { d: "M80 1120 V 760 L 320 560 L 560 760 V 1120 Z", fill: OURS_FILL, stroke: OURS, "stroke-width": 6, "stroke-linejoin": "round", filter: "url(#wobble)" }, g);
  el("rect", { x: 270, y: 950, width: 100, height: 170, fill: C.paper, stroke: OURS, "stroke-width": 5 }, g);
  text(g, 320, 860, "your system", { size: 44, font: F.letter, color: OURS });
  // the socket on the wall and the vendor plugged in
  const pl = seg(p, c.plug - 0.04, c.plug + 0.06);
  el("rect", { x: 560, y: 880, width: 30, height: 60, rx: 6, fill: C.paper, stroke: C.ink, "stroke-width": 4 }, g);
  el("path", { d: `M${lerp(760, 640, easeOut(pl))} 910 C 720 910, 760 980, 820 980`, fill: "none", stroke: C.ink, "stroke-width": 6, opacity: Math.max(0.2, pl) }, g);
  plug(g, lerp(820, 640, easeOut(pl)), 910, { r: 180, o: Math.max(0.2, pl) });
  box(g, 800, 920, 210, 150, "vendor", { fill: VEND_FILL, stroke: VEND, size: 44, o: Math.max(0.3, pl) });
  if (pl > 0.8) text(g, 905, 1120, "plugged in ✓", { size: 40, font: F.head, weight: 700, color: OURS, o: seg(pl, 0.8, 1) });
  // …but trying to move in with a suitcase
  const mv = seg(p, c.just - 0.02, c.just + 0.1), no = seg(p, c.move - 0.02, c.move + 0.05);
  if (mv > 0) {
    const sg = group(g, { x: lerp(905, 820, easeOut(mv)) - 30 * easeOut(no), y: 700, o: mv });
    el("rect", { x: -70, y: -50, width: 140, height: 100, rx: 14, fill: VEND_FILL, stroke: VEND, "stroke-width": 5 }, sg);
    el("path", { d: "M-26 -50 V -74 H 26 V -50", fill: "none", stroke: VEND, "stroke-width": 5 }, sg);
    text(sg, 0, 16, "moving in", { size: 30, font: F.head, weight: 700, color: VEND });
  }
  if (no > 0) stamp(g, 880, 545, "NOPE", { color: C.red, size: 66, r: 10, s: lerp(1.7, 1, back(no)), o: no });
  const ln = seg(p, c.move, lerp(c.move, 1, 0.6)); // the beat ends on "in": finish both by p = 1
  if (ln > 0) {
    highlight(g, 90, 1170, 900 * easeOut(ln) + 1, 90, { color: C.fill.y });
    text(g, 540, 1236, "plug it in. don't let it move in.", { size: 56, font: F.letter, o: ln });
  }
  const s = seg(p, lerp(c.move, 1, 0.55), 1);
  if (s > 0) stamp(g, 870, 1330, "Jef's Notes", { color: C.mustard, size: 42, r: 8, s: lerp(1.6, 1, back(s)), o: s });
}

export const scenes = [
  { id: "mistake", beat: "the mistake", draw: mistake, cues: { mistake: "mistake", plug: "you plug in", weeks: "two weeks later", lang: "speaking its language" } },
  { id: "leak", beat: "the leak", draw: leak, cues: { ids: "store article", waves: "talks about waves", bins: "bin codes", replace: "Their model" } },
  { id: "interpreter", beat: "the summit", draw: interpreter, cues: { nobody: "nobody learns", interp: "An interpreter", both: "both ways" } },
  { id: "how", beat: "the layer", draw: how, cues: { layer: "anti-corruption layer", adapter: "One adapter", article: "Article becomes", bin: "Bin becomes", wave: "Wave becomes", nothing: "Nothing else", fails: "the build fails" } },
  { id: "price", beat: "the price", draw: price, cues: { sync: "keep in sync", payoff: "The payoff", one: "one adapter", half: "not half" } },
  { id: "close", beat: "the rule", draw: close, cues: { plug: "plug the vendor", just: "Just don't", move: "move in" } },
];

export const storyboard = [
  { p: 1, cap: ["speaking", "its", "language."], hi: 0 },
  { p: 1, cap: ["is", "replacing", "yours."], hi: 1 },
  { p: 1, cap: ["translates", "both", "ways."], hi: 2 },
  { p: 1, cap: ["fails", "if", "it", "tries."], hi: 0 },
  { p: 1, cap: ["half", "your", "system."], hi: 2 },
  { p: 1, cap: ["let", "it", "move", "in."], hi: 2 },
];
