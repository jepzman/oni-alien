// C4 Model: the third Solution Architect short (architect theme).
// Shape: before / after. The messy diagram wiki (before), what's wrong with it, the map-zoom picture, the same
// system as four C4 levels (after), the cost as one line ("boring, that's the point"), and a question to the viewer.
import { C, F, T, el, group, text, box, arrow, highlight, washi, stamp, db, seg, ease, easeOut, back, lerp, clamp } from "../_kit/kit.js";

export const meta = {
  theme: "architect", vol: "ARCHITECT · VOL. 3 · COMMUNICATING", title: "The C4 Model",
  block: { vol: "VOL. 3", no: "01" },
};

// ---------- local helpers ----------
function cloud(g, x, y, s, { fill = C.fill.blue, stroke = C.ink, o = 1 } = {}) {
  const cg = group(g, { x, y, s, o });
  el("path", { d: "M-50 20 a 26 26 0 0 1 8 -48 a 34 34 0 0 1 62 -8 a 26 26 0 0 1 30 30 a 22 22 0 0 1 -6 26 Z", fill, stroke, "stroke-width": 4 / s, filter: "url(#wobble)" }, cg);
  return cg;
}
function hexagon(g, x, y, r, { fill = C.fill.y, o = 1 } = {}) {
  const pts = [...Array(6)].map((_, i) => `${x + r * Math.cos(i * Math.PI / 3)},${y + r * Math.sin(i * Math.PI / 3)}`).join(" ");
  el("polygon", { points: pts, fill, stroke: C.ink, "stroke-width": 4, opacity: o, filter: "url(#wobble)" }, g);
}
// one messy diagram thumbnail, style k
function messy(g, x, y, w, h, k, o = 1) {
  const mg = el("g", { opacity: o }, g);
  el("rect", { x, y, width: w, height: h, rx: 6, fill: C.paper, stroke: C.soft, "stroke-width": 3 }, mg);
  const cx = x + w / 2, cy = y + h / 2;
  if (k % 4 === 0) { cloud(mg, cx - 20, cy + 6, 0.5); el("rect", { x: cx + 10, y: cy - 14, width: 36, height: 26, fill: C.fill.pink, stroke: C.ink, "stroke-width": 2 }, mg); }
  if (k % 4 === 1) { db(mg, cx - 40, cy - 26, 34, 50, null); el("circle", { cx: cx + 24, cy, r: 16, fill: C.fill.green, stroke: C.ink, "stroke-width": 2 }, mg); el("path", { d: `M${cx - 4} ${cy} L ${cx + 8} ${cy}`, stroke: C.ink, "stroke-width": 2 }, mg); }
  if (k % 4 === 2) { hexagon(mg, cx - 22, cy, 18); hexagon(mg, cx + 24, cy - 6, 14, { fill: C.fill.blue }); el("path", { d: `M${cx - 4} ${cy} q 10 -20 16 -6`, fill: "none", stroke: C.red, "stroke-width": 2, "stroke-dasharray": "4 4" }, mg); }
  if (k % 4 === 3) { for (let i = 0; i < 4; i++) el("rect", { x: x + 12 + i * (w - 24) / 4, y: cy - 10 + (i % 2) * 12, width: (w - 40) / 4, height: 18, fill: [C.fill.y, C.fill.green, C.fill.pink, C.fill.blue][i], stroke: C.ink, "stroke-width": 2 }, mg); }
}

// ---------------------------------------------------------------- 1 · before: the wiki
function before(g, p, c) {
  washi(g, 70, 452, 230, "BEFORE", { size: 34, r: -2, color: "rgba(214,69,69,.32)" });
  // a wiki page in a browser card
  box(g, 70, 520, 940, 560, null, { fill: "paper" });
  el("rect", { x: 70, y: 520, width: 940, height: 66, rx: 16, fill: C.fill.blue }, g);
  text(g, 110, 564, "wiki › Architecture", { size: 36, font: F.head, weight: 700, anchor: "start", color: C.soft });
  const n = Math.round(11 * seg(p, 0.02, c.clouds + 0.04));
  for (let i = 0; i < n; i++) {
    const col = i % 4, row = Math.floor(i / 4);
    messy(g, 100 + col * 226, 610 + row * 150, 206, 130, i + (i > 3 ? 1 : 0));
  }
  if (n >= 11) text(g, 980, 564, "11 diagrams", { size: 38, font: F.head, weight: 700, color: C.red, anchor: "end" });
  const ar = seg(p, c.arrows - 0.02, c.somehow + 0.04);
  if (ar > 0) {
    arrow(g, 200, 680, 760, 840, { color: C.red, dash: true, bend: 80, draw: easeOut(ar) });
    const lo = seg(p, c.somehow - 0.02, c.somehow + 0.04);
    if (lo > 0) { box(g, 778, 910, 206, 130, null, { fill: "paper", stroke: C.red, sw: 3, o: lo }); text(g, 881, 962, "“talks to,\nsomehow”", { size: 38, font: F.head, weight: 700, color: C.red, o: lo }); }
  }
  const q = seg(p, c.asks - 0.02, c.asks + 0.06);
  if (q > 0) {
    const qg = group(g, { o: q, y: lerp(30, 0, easeOut(q)) });
    box(qg, 240, 1120, 600, 110, "“which one is true?”", { fill: "y", size: 54 });
    text(qg, 540, 1280, "the new hire", { size: 36, font: F.head, weight: 700, color: C.soft });
  }
}

// ---------------------------------------------------------------- 2 · what's wrong with it
function problem(g, p, c) {
  const a = seg(p, c.shapes - 0.03, c.shapes + 0.05), b = seg(p, c.partner - 0.03, c.partner + 0.05), d = seg(p, c.year - 0.03, c.year + 0.05);
  // 1. everyone's own shapes
  const ag = group(g, { o: a });
  cloud(ag, 180, 560, 1); el("rect", { x: 290, y: 510, width: 120, height: 80, rx: 2, fill: C.fill.pink, stroke: C.ink, "stroke-width": 4, filter: "url(#wobble)" }, ag);
  hexagon(ag, 500, 550, 46); db(ag, 580, 500, 90, 110, null); el("circle", { cx: 760, cy: 552, r: 46, fill: C.fill.green, stroke: C.ink, "stroke-width": 4 }, ag);
  text(ag, 880, 566, "= ?", { size: 64, font: F.letter, color: C.red });
  text(ag, 540, 680, "five authors, five notations", { size: 42, font: F.body, weight: 700, color: C.red });
  // 2. mixed zoom levels: a whole company next to one database
  const bg = group(g, { o: b });
  box(bg, 80, 740, 560, 220, "PARTNER CO.", { fill: "orange", size: 56, sub: "a whole company", subsize: 34 });
  db(bg, 700, 860, 60, 80, null);
  text(bg, 730, 990, "one db", { size: 32, font: F.head, weight: 700, color: C.soft });
  el("path", { d: "M644 850 H 694", stroke: C.ink, "stroke-width": 4 }, bg);
  text(bg, 820, 820, "same size?", { size: 40, font: F.head, weight: 700, color: C.red, anchor: "start", o: b });
  // 3. out of date
  if (d > 0) {
    const dg = group(g, { o: d });
    box(dg, 80, 1060, 560, 160, null, { fill: "paper", stroke: C.soft, dash: true });
    text(dg, 360, 1130, "delivery inside the main app", { size: 38, font: F.body, weight: 700 });
    text(dg, 360, 1180, "(moved out last year)", { size: 34, font: F.head, weight: 700, color: C.soft });
    stamp(g, 830, 1140, "OUT OF DATE", { color: C.red, size: 54, r: -8, s: lerp(1.6, 1, back(d)), o: d });
  }
}

// ---------------------------------------------------------------- 3 · the map app
function analogy(g, p, c) {
  const lv = [c.country, c.city, c.street, c.house];
  const cur = lv.reduce((k, at, i) => (p >= at - 0.02 ? i : k), -1);
  const panels = [["country", 0], ["city", 1], ["street", 2], ["house", 3]];
  // phone frame
  box(g, 300, 470, 480, 640, null, { fill: "paper", r: 40, sw: 5 });
  el("rect", { x: 330, y: 510, width: 420, height: 540, rx: 10, fill: "rgba(14,154,138,.08)", stroke: C.soft, "stroke-width": 2 }, g);
  const z = cur < 0 ? 0 : clamp((p - (lv[cur] - 0.02)) / 0.06);
  const vg = group(g, { x: 540, y: 780, s: lerp(0.6, 1, easeOut(z)), o: cur < 0 ? 0.3 : 1 });
  const lvl = Math.max(0, cur);
  if (lvl === 0) { // a country outline with a city dot
    el("path", { d: "M-150 -170 q 80 -40 150 -10 q 90 -30 140 30 q 30 90 -20 170 q -40 90 -140 110 q -110 10 -150 -80 q -40 -120 20 -220 Z", fill: C.fill.green, stroke: C.ink, "stroke-width": 4, filter: "url(#wobble)" }, vg);
    el("circle", { cx: 20, cy: 10, r: 14, fill: C.mustard }, vg);
  } else if (lvl === 1) { // city grid
    for (let i = -3; i <= 3; i++) {
      el("path", { d: `M${i * 55} -220 V 220`, stroke: C.soft, "stroke-width": i === 0 ? 10 : 4 }, vg);
      el("path", { d: `M-190 ${i * 62} H 190`, stroke: C.soft, "stroke-width": i === 1 ? 10 : 4 }, vg);
    }
    el("circle", { cx: 0, cy: 62, r: 14, fill: C.mustard }, vg);
  } else if (lvl === 2) { // a street of houses
    el("rect", { x: -200, y: 40, width: 400, height: 60, fill: "rgba(36,33,30,.15)" }, vg);
    for (let i = 0; i < 4; i++) {
      const hx = -180 + i * 95;
      el("path", { d: `M${hx} 30 V -50 L ${hx + 40} -90 L ${hx + 80} -50 V 30 Z`, fill: i === 2 ? C.fill.y : C.paper, stroke: C.ink, "stroke-width": 4, filter: "url(#wobble)" }, vg);
    }
  } else { // one house with its door
    el("path", { d: "M-140 160 V -20 L 0 -150 L 140 -20 V 160 Z", fill: C.fill.y, stroke: C.ink, "stroke-width": 6, filter: "url(#wobble)" }, vg);
    el("rect", { x: -36, y: 40, width: 72, height: 120, fill: C.fill.orange, stroke: C.ink, "stroke-width": 5 }, vg);
  }
  // level ladder on the right
  panels.forEach(([name], i) => {
    const on = i <= cur, y = 560 + i * 120;
    text(g, 880, y, name, { size: 46, font: F.letter, color: i === cur ? C.mustard : on ? C.ink : C.soft, o: on ? 1 : 0.35 });
    if (i < 3) text(g, 880, y + 58, "↓", { size: 40, font: F.body, color: C.soft, o: on ? 0.8 : 0.3 });
  });
  const sym = seg(p, c.same - 0.02, c.same + 0.06), zm = seg(p, c.zoom - 0.02, c.zoom + 0.06);
  if (sym > 0) text(g, 540, 1180, "same symbols every time", { size: 46, font: F.body, weight: 700, color: C.pen, o: sym });
  if (zm > 0) text(g, 540, 1250, "zoom only as far as your question", { size: 46, font: F.body, weight: 700, color: C.green, o: zm });
}

// ---------------------------------------------------------------- 4 · after: the four levels
function after(g, p, c) {
  washi(g, 70, 452, 230, "AFTER", { size: 34, r: -2, color: T.tapes[1] });
  const L = [
    ["1 · CONTEXT", "your system, its users, its neighbours", "for everyone", c.l1, "paper"],
    ["2 · CONTAINERS", "apps · services · databases", "for engineers", c.l2, "blue"],
    ["3 · COMPONENTS", "inside one container", "for one team", c.l3, "y"],
    ["4 · CODE", "almost never drawn", "for nobody, mostly", c.l4, "green"],
  ];
  L.forEach(([lvl, what, who, at, fill], i) => {
    const o = seg(p, at - 0.02, at + 0.04);
    if (o <= 0) return;
    const inset = i * 36, y = 530 + i * 180;
    const lg = group(g, { o, x: lerp(-40, 0, easeOut(o)) });
    box(lg, 70 + inset, y, 940 - inset * 2, 160, null, { fill, stroke: i === 3 ? C.soft : C.ink, dash: i === 3 });
    text(lg, 100 + inset, y + 58, lvl, { size: 44, font: F.letter, anchor: "start" });
    text(lg, 100 + inset, y + 112, what, { size: 40, font: F.body, weight: 700, anchor: "start" });
    text(lg, 980 - inset, y + 58, who, { size: 34, font: F.head, weight: 700, color: C.pen, anchor: "end" });
  });
}

// ---------------------------------------------------------------- 5 · the cost: labels
function cost(g, p, c) {
  const n = seg(p, c.name - 0.02, c.name + 0.04), ty = seg(p, c.type - 0.02, c.type + 0.04), te = seg(p, c.tech - 0.02, c.tech + 0.04);
  box(g, 120, 540, 470, 250, null, { fill: "blue" });
  text(g, 355, 610, "Orders API", { size: 54, font: F.body, weight: 700, o: Math.max(0.15, n) });
  text(g, 355, 668, "[container]", { size: 38, font: F.head, weight: 700, color: C.soft, o: Math.max(0.15, ty) });
  text(g, 355, 722, "Java · Spring Boot", { size: 38, font: F.head, weight: 700, color: C.pen, o: Math.max(0.15, te) });
  // callout labels on the right
  [["name", n, 600], ["type", ty, 658], ["technology", te, 712]].forEach(([t, o, y]) => {
    if (o > 0) { el("path", { d: `M600 ${y - 12} H 680`, stroke: C.mustard, "stroke-width": 4, opacity: o }, g); text(g, 694, y, t, { size: 40, font: F.letter, anchor: "start", color: C.mustard, o }); }
  });
  const ar = seg(p, c.arrow - 0.02, c.carries + 0.04);
  db(g, 220, 940, 270, 170, "orders db", { fill: "paper", o: Math.max(0.15, ar) });
  if (ar > 0) arrow(g, 355, 796, 355, 930, { draw: easeOut(ar), label: "reads/writes · SQL", lx: 530, ly: 878, lsize: 38 });
  const bo = seg(p, c.boring - 0.01, c.boring + 0.05), pt = seg(p, c.point - 0.01, c.point + 0.05);
  if (bo > 0) stamp(g, 790, 960, "BORING.", { color: C.soft, size: 60, r: -8, s: lerp(1.6, 1, back(bo)), o: bo });
  if (pt > 0) text(g, 790, 1110, "that's the point ✓", { size: 50, font: F.letter, color: C.green, o: pt });
  if (pt > 0) text(g, 790, 1170, "anyone can read it", { size: 38, font: F.head, weight: 700, color: C.soft, o: pt });
}

// ---------------------------------------------------------------- 6 · close: 11 → 4, and a question
function close(g, p, c) {
  const a = seg(p, 0, 0.08), b = seg(p, c.four - 0.02, c.four + 0.08);
  // 11 messy thumbnails in a pile, crossed out
  for (let i = 0; i < 11; i++) messy(g, 90 + (i % 3) * 18 + (i % 2) * 10, 520 + i * 22, 260, 150, i, a);
  text(g, 230, 1000, "11", { size: 120, font: F.letter, color: C.red, o: a });
  if (b > 0) {
    el("path", { d: `M80 560 L ${lerp(80, 380, b)} ${lerp(560, 920, b)}`, stroke: C.red, "stroke-width": 9, "stroke-linecap": "round" }, g);
    arrow(g, 420, 760, 560, 760, { draw: easeOut(b), sw: 6 });
    for (let i = 0; i < 4; i++) {
      const o = seg(b, i * 0.2, i * 0.2 + 0.3);
      box(g, 620 + i * 18, 560 + i * 90, 330, 76, `level ${i + 1}`, { fill: ["paper", "blue", "y", "green"][i], size: 38, o });
    }
    text(g, 800, 1000, "4", { size: 120, font: F.letter, color: C.green, o: b });
  }
  const q = seg(p, c.how - 0.02, c.how + 0.06);
  if (q > 0) {
    highlight(g, 100, 1110, 880 * easeOut(q) + 1, 100, { color: C.fill.y });
    text(g, 540, 1185, "how many does your wiki have?", { size: 62, font: F.letter, o: q });
  }
  const s = seg(p, c.how + 0.2, c.how + 0.3);
  if (s > 0) stamp(g, 860, 1310, "Jef's Notes", { color: C.mustard, size: 42, r: 8, s: lerp(1.6, 1, back(s)), o: s });
}

export const scenes = [
  { id: "before", beat: "before", draw: before, cues: { clouds: "Clouds", arrows: "and arrows", somehow: "somehow", asks: "The new hire" } },
  { id: "problem", beat: "what's wrong", draw: problem, cues: { shapes: "Every author", partner: "One puts", year: "And one is" } },
  { id: "analogy", beat: "the map app", draw: analogy, cues: { country: "Country", city: "city", street: "street", house: "house", same: "Same symbols", zoom: "you only zoom" } },
  { id: "after", beat: "after", draw: after, cues: { l1: "Level one", l2: "Level two", l3: "Level three", l4: "Level four" } },
  { id: "cost", beat: "the catch", draw: cost, cues: { name: "a name", type: "a type", tech: "a technology", arrow: "Every arrow", carries: "what it carries", boring: "Boring", point: "That's the point" } },
  { id: "close", beat: "your turn", draw: close, cues: { four: "became four", how: "how many" } },
];

export const storyboard = [
  { p: 1, cap: ["which", "one", "is", "true?"], hi: 3 },
  { p: 1, cap: ["out", "of", "date."], hi: 2 },
  { p: 1, cap: ["as", "your", "question."], hi: 2 },
  { p: 1, cap: ["Almost", "never", "drawn."], hi: 2 },
  { p: 1, cap: ["That's", "the", "point."], hi: 2 },
  { p: 1, cap: ["your", "wiki", "have?"], hi: 1 },
];
