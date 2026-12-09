// Architecture Decision Records: the first Solution Architect short (architect theme).
// Shape: a story (month eight on a project, "why not just Kafka?"), told in order, with a
// court-judgement picture in the middle, a balance-scale trade-off and a callback close with a one-line rule.
// Each draw(g, p, c) paints its scene at local progress p (0..1) of its beat; c holds the cue points.
import { C, F, T, el, group, text, box, arrow, highlight, washi, stamp, db, seg, ease, easeOut, back, lerp, clamp } from "../_kit/kit.js";

export const meta = {
  theme: "architect", vol: "ARCHITECT · VOL. 2 · DECISIONS", title: "Decision Records",
  block: { vol: "VOL. 2", no: "01" },
};

// ---------- local drawing helpers ----------
// speech bubble with a tail pointing at (tx, ty)
function bubble(g, x, y, w, h, tx, ty, label, { size = 54, fill = C.paper, stroke = C.ink, o = 1, font = F.body, color = C.ink } = {}) {
  const bg = el("g", { opacity: o }, g);
  const bx = clamp(tx, x + 60, x + w - 120);
  el("path", {
    d: `M${x + 24} ${y} H ${x + w - 24} Q ${x + w} ${y} ${x + w} ${y + 24} V ${y + h - 24} Q ${x + w} ${y + h} ${x + w - 24} ${y + h}
        H ${bx + 70} L ${tx} ${ty} L ${bx + 20} ${y + h} H ${x + 24} Q ${x} ${y + h} ${x} ${y + h - 24} V ${y + 24} Q ${x} ${y} ${x + 24} ${y} Z`,
    fill, stroke, "stroke-width": 4, "stroke-linejoin": "round", filter: "url(#wobble)",
  }, bg);
  if (label) text(bg, x + w / 2, y + h / 2 + size * 0.34, label, { size, font, weight: 700, color });
  return bg;
}
// stick person: head at (x, y)
function person(g, x, y, { color = C.ink, s = 1, o = 1, label } = {}) {
  const pg = group(g, { x, y, s, o });
  el("circle", { cx: 0, cy: 0, r: 34, fill: C.paper, stroke: color, "stroke-width": 5, filter: "url(#wobble)" }, pg);
  el("path", { d: "M0 34 V 130 M0 130 L -36 200 M0 130 L 36 200 M-50 70 L 0 60 L 50 70", fill: "none", stroke: color, "stroke-width": 5, "stroke-linecap": "round", "stroke-linejoin": "round", filter: "url(#wobble)" }, pg);
  el("circle", { cx: -11, cy: -4, r: 3.5, fill: color }, pg); el("circle", { cx: 11, cy: -4, r: 3.5, fill: color }, pg);
  if (label) text(pg, 0, 250, label, { size: 32, font: F.head, weight: 700, color: C.soft });
  return pg;
}
// a red cross drawn on
function cross(g, x, y, r, draw = 1) {
  if (draw <= 0) return;
  const a = clamp(draw * 2), b = clamp(draw * 2 - 1);
  el("path", { d: `M${x - r} ${y - r} L ${x - r + 2 * r * a} ${y - r + 2 * r * a}`, stroke: C.red, "stroke-width": 9, "stroke-linecap": "round" }, g);
  if (b > 0) el("path", { d: `M${x + r} ${y - r} L ${x + r - 2 * r * b} ${y - r + 2 * r * b}`, stroke: C.red, "stroke-width": 9, "stroke-linecap": "round" }, g);
}
// paper sheet with a folded corner
function sheet(g, x, y, w, h, { o = 1, fill = C.paper } = {}) {
  const sg = el("g", { opacity: o }, g);
  el("rect", { x: x + 10, y: y + 12, width: w, height: h, rx: 6, fill: "rgba(60,50,30,.12)" }, sg);
  el("path", { d: `M${x} ${y} H ${x + w - 50} L ${x + w} ${y + 50} V ${y + h} H ${x} Z`, fill, stroke: C.ink, "stroke-width": 4, "stroke-linejoin": "round", filter: "url(#wobble)" }, sg);
  el("path", { d: `M${x + w - 50} ${y} V ${y + 50} H ${x + w}`, fill: "none", stroke: C.ink, "stroke-width": 3 }, sg);
  return sg;
}
// small clock face, hand turning with t
function clock(g, x, y, r, t = 0, color = C.ink) {
  el("circle", { cx: x, cy: y, r, fill: C.paper, stroke: color, "stroke-width": 4 }, g);
  const a = t * Math.PI * 2 - Math.PI / 2;
  el("path", { d: `M${x} ${y} L ${x + r * 0.75 * Math.cos(a)} ${y + r * 0.75 * Math.sin(a)} M${x} ${y} L ${x} ${y - r * 0.5}`, stroke: color, "stroke-width": 4, "stroke-linecap": "round" }, g);
}

// ---------------------------------------------------------------- 1 · hook: month eight
function architecture(g, { o = 1, kafka = 0, y = 610 } = {}) {
  const ag = el("g", { opacity: o }, g);
  box(ag, 70, y, 230, 110, "orders", { fill: "blue", size: 46 });
  db(ag, 420, y - 20, 200, 150, null, { fill: "paper", rows: [["outbox", "orange"]] });
  text(ag, 520, y - 40, "Postgres", { size: 36, font: F.head, weight: 700, color: C.soft });
  box(ag, 750, y, 260, 110, "delivery", { fill: "green", size: 46 });
  arrow(ag, 306, y + 55, 412, y + 55);
  arrow(ag, 628, y + 55, 744, y + 55);
  if (kafka > 0) arrow(ag, 185, y + 116, 880, y + 116, { color: C.red, dash: true, bend: 120, draw: easeOut(kafka), label: "straight to Kafka?", lx: 532, ly: y + 230, lsize: 42 });
  return ag;
}
function hook(g, p, c) {
  washi(g, 70, 452, 220, "MONTH 8", { size: 34, r: -2 });
  architecture(g, { o: 1, kafka: seg(p, c.kafka - 0.04, c.kafka + 0.12) });
  const ask = seg(p, c.asks - 0.03, c.asks + 0.05);
  person(g, 170, 1000, { o: ask, label: "new engineer" });
  bubble(g, 300, 900, 700, 140, 214, 990, "“why not just Kafka?”", { size: 54, fill: C.fill.y, o: ask });
  const si = seg(p, c.silence - 0.02, c.silence + 0.06);
  if (si > 0) {
    bubble(g, 560, 1120, 300, 110, 700, 1290, "…", { size: 90, o: si });
    text(g, 530, 1190, "the team:", { size: 38, font: F.head, weight: 700, color: C.soft, anchor: "end", o: si });
    clock(g, 950, 1180, 44, p * 3, C.soft);
  }
}

// ---------------------------------------------------------------- 2 · problem: nobody knows
function problem(g, p, c) {
  const cards = [
    ["decided by", "left the company", c.left],
    ["chat thread", "expired", c.chat],
    ["wiki page", "“we use the outbox.”", c.wiki],
  ];
  cards.forEach(([what, why, at], i) => {
    const o = seg(p, at - 0.04, at + 0.02);
    if (o <= 0) return;
    const y = 470 + i * 160, cg = group(g, { x: lerp(-60, 0, easeOut(o)), o });
    box(cg, 70, y, 830, 130, null, { fill: "paper" });
    text(cg, 110, y + 58, what, { size: 34, font: F.letter, color: C.soft, anchor: "start" });
    text(cg, 110, y + 106, why, { size: 48, font: F.body, weight: 700, anchor: "start" });
    cross(cg, 960, y + 65, 34, seg(p, at + 0.02, at + 0.08));
  });
  // two weeks of re-arguing: ten working days, each scribbled red in turn
  const a = seg(p, c.argues - 0.02, c.nearly);
  if (a > 0) {
    const ag = el("g", { opacity: clamp(a * 5) }, g);
    text(ag, 70, 990, "two weeks of re-arguing", { size: 46, font: F.letter, anchor: "start", color: C.red });
    const days = ["M", "T", "W", "T", "F", "M", "T", "W", "T", "F"];
    days.forEach((d, i) => {
      const x = 70 + i * 92 + (i > 4 ? 22 : 0), y = 1020;
      box(ag, x, y, 78, 96, null, { fill: "paper", sw: 3, r: 8 });
      text(ag, x + 39, y + 34, d, { size: 28, font: F.head, weight: 700, color: C.soft });
      const di = clamp(a * 10 - i);
      if (di > 0) el("path", { d: `M${x + 14} ${y + 70} q 12 -22 24 0 t 24 0`, fill: "none", stroke: C.red, "stroke-width": 5, "stroke-linecap": "round", opacity: di }, ag);
    });
  }
  const n = seg(p, c.nearly, c.nearly + 0.08);
  if (n > 0) stamp(g, 640, 1225, "nearly undone", { color: C.red, size: 64, r: -6, s: lerp(1.6, 1, back(n)), o: n });
}

// ---------------------------------------------------------------- 3 · analogy: the court judgement
function analogy(g, p, c) {
  const pg = seg(p, c.writes - 0.05, c.writes + 0.03);
  // the bare verdict first, then the page grows around it
  const vy = lerp(760, 1050, ease(pg));
  sheet(g, 190, 460, 700, 760, { o: pg });
  if (pg > 0) {
    const hg = el("g", { opacity: pg }, g);
    text(hg, 250, 560, "JUDGEMENT", { size: 64, font: F.letter, color: C.ink, anchor: "start" });
    el("path", { d: "M260 590 H 820", stroke: C.ink, "stroke-width": 3 }, hg);
  }
  [["the facts", c.facts], ["the arguments", c.args], ["the reasoning", c.reason]].forEach(([t, at], i) => {
    const o = seg(p, at - 0.02, at + 0.05), y = 650 + i * 110;
    if (o <= 0) return;
    highlight(g, 250, y, 420 * easeOut(o) + 1, 70, { color: C.fill.y });
    text(g, 270, y + 50, t, { size: 52, font: F.body, weight: 700, anchor: "start", o });
    for (let k = 0; k < 2; k++) el("path", { d: `M${700 - k * 10} ${y + 22 + k * 26} H 830`, stroke: C.soft, "stroke-width": 3, opacity: o * 0.6 }, g);
  });
  box(g, 330, vy, 420, 110, "verdict", { fill: "green", stroke: C.green, size: 54 });
  if (pg <= 0) text(g, 540, vy - 40, "just this?", { size: 44, font: F.head, weight: 700, color: C.soft, o: seg(p, 0.05, 0.15) });
  const no = seg(p, c.numbered - 0.01, c.numbered + 0.05);
  if (no > 0) stamp(g, 730, 548, "No. 7", { color: C.mustard, size: 52, r: 8, s: lerp(1.6, 1, back(no)), o: no });
  const nr = seg(p, c.never - 0.01, c.never + 0.06);
  if (nr > 0) {
    // padlock + label
    const lg = group(g, { x: 540, y: 1270, o: nr });
    el("path", { d: "M-22 -20 V -40 A 22 22 0 0 1 22 -40 V -20", fill: "none", stroke: C.pen, "stroke-width": 7 }, lg);
    el("rect", { x: -34, y: -22, width: 68, height: 54, rx: 8, fill: C.fill.blue, stroke: C.pen, "stroke-width": 5 }, lg);
    text(lg, 60, 22, "never rewritten", { size: 50, font: F.head, weight: 700, color: C.pen, anchor: "start" });
  }
}

// ---------------------------------------------------------------- 4 · how: the record
function how(g, p, c) {
  const o0 = seg(p, 0, 0.06), card = group(g, { o: o0 });
  sheet(card, 70, 470, 940, 580);
  washi(card, 110, 418, 560, "docs/adr/0007-orders-via-outbox.md", { size: 30, r: -1, color: T.tapes[2] });
  text(card, 110, 560, "7 · Send orders via an outbox", { size: 50, font: F.letter, anchor: "start" });
  text(card, 110, 604, "status: accepted · 14 Mar 2026", { size: 32, font: F.head, weight: 700, color: C.soft, anchor: "start" });
  const rows = [
    ["CONTEXT", [["no order lost · launch in 6 weeks", C.ink]], c.context, 670],
    ["OPTIONS", [["✗ straight to Kafka", C.red], ["✗ change data capture", C.red]], c.options, 750],
    ["DECISION", [["✓ outbox in Postgres + relay", C.green]], c.decision, 880],
    ["COST", [["~2 s later · we run the relay", C.ink]], c.cost, 960],
  ];
  rows.forEach(([label, lines, at, y]) => {
    const o = seg(p, at - 0.02, at + 0.04);
    if (o <= 0) return;
    const rg = el("g", { opacity: o }, card);
    el("rect", { x: 104, y: y - 34, width: 196, height: 46, rx: 6, fill: C.fill.orange }, rg);
    text(rg, 116, y, label, { size: 30, font: F.letter, anchor: "start", color: C.ink });
    lines.forEach(([t, col], i) => text(rg, 320, y + i * 52, t, { size: 40, font: F.body, weight: 700, anchor: "start", color: col }));
  });
  const pr = seg(p, c.pr - 0.02, c.pr + 0.05);
  if (pr > 0) {
    const pg = group(g, { o: pr, y: lerp(30, 0, easeOut(pr)) });
    box(pg, 70, 1090, 470, 96, null, { fill: "green", stroke: C.green, r: 48 });
    text(pg, 305, 1152, "pull request · ✓ 2 reviews", { size: 38, font: F.body, weight: 700, color: C.ink });
  }
  const nx = seg(p, c.next - 0.02, c.next + 0.05);
  if (nx > 0) {
    const ng = group(g, { o: nx });
    text(ng, 600, 1112, "repo/", { size: 36, font: F.head, weight: 700, anchor: "start", color: C.soft });
    text(ng, 630, 1154, "src/orders/", { size: 34, font: F.head, weight: 700, anchor: "start", color: C.soft });
    text(ng, 630, 1194, "docs/adr/0007 ←", { size: 34, font: F.head, weight: 700, anchor: "start", color: C.pen });
  }
  const nw = seg(p, c.newone - 0.02, c.newone + 0.05);
  if (nw > 0) {
    const wg = group(g, { o: nw, x: lerp(80, 0, easeOut(nw)) });
    box(wg, 380, 1220, 520, 80, "0031 supersedes 0007", { fill: "orange", stroke: C.mustard, size: 38 });
    text(wg, 180, 1272, "later:", { size: 36, font: F.head, weight: 700, color: C.soft });
  }
}

// ---------------------------------------------------------------- 5 · trade-off: the scales
function tradeoff(g, p, c) {
  const hour = seg(p, c.hour - 0.02, c.hour + 0.08), weeks = seg(p, c.weeks - 0.02, c.weeks + 0.1);
  const tilt = lerp(lerp(0, -4, easeOut(hour)), 14, back(weeks)); // right side goes down
  const px = 540, py = 620, half = 360;
  // stand
  el("path", { d: `M${px} ${py} V 1180 M${px - 160} 1190 H ${px + 160}`, stroke: C.ink, "stroke-width": 9, "stroke-linecap": "round", filter: "url(#wobble)" }, g);
  el("path", { d: `M${px - 40} ${py - 10} L ${px} ${py - 60} L ${px + 40} ${py - 10} Z`, fill: C.fill.orange, stroke: C.ink, "stroke-width": 4 }, g);
  const a = (tilt * Math.PI) / 180;
  const L = [px - half * Math.cos(a), py - half * Math.sin(a)], R = [px + half * Math.cos(a), py + half * Math.sin(a)];
  el("path", { d: `M${L[0]} ${L[1]} L ${R[0]} ${R[1]}`, stroke: C.ink, "stroke-width": 10, "stroke-linecap": "round", filter: "url(#wobble)" }, g);
  el("circle", { cx: px, cy: py, r: 12, fill: C.ink }, g);
  const pan = ([x, y], fill, label, sub, o, drawIt) => {
    const top = y + 200;
    el("path", { d: `M${x} ${y} L ${x - 140} ${top} M${x} ${y} L ${x + 140} ${top}`, stroke: C.soft, "stroke-width": 3 }, g);
    el("path", { d: `M${x - 160} ${top} Q ${x} ${top + 90} ${x + 160} ${top} Z`, fill: C.paper, stroke: C.ink, "stroke-width": 5, filter: "url(#wobble)" }, g);
    if (o > 0) {
      const wg = group(g, { o, y: lerp(-80, 0, easeOut(o)) });
      drawIt(wg, x, top);
      text(wg, x, top + 120, label, { size: 50, font: F.letter, color: C.ink });
      text(wg, x, top + 168, sub, { size: 36, font: F.head, weight: 700, color: C.soft });
    }
  };
  pan(L, "green", "1 hour", "to write it", hour, (wg, x, top) => clock(wg, x, top - 50, 46, p, C.green));
  pan(R, "pink", "2 weeks", "to re-argue it", weeks, (wg, x, top) => {
    for (let k = 0; k < 2; k++) {
      const bx = x - 110 + k * 116;
      box(wg, bx, top - 110, 104, 100, null, { fill: "pink", stroke: C.red, sw: 4, r: 8 });
      el("rect", { x: bx + 2, y: top - 108, width: 100, height: 24, fill: C.red, opacity: 0.8 }, wg);
      text(wg, bx + 52, top - 26, k ? "wk 2" : "wk 1", { size: 34, font: F.head, weight: 700, color: C.red });
    }
  });
}

// ---------------------------------------------------------------- 6 · close: month eight, again
function close(g, p, c) {
  washi(g, 70, 452, 420, "MONTH 8 · AGAIN", { size: 34, r: -2, color: T.tapes[1] });
  person(g, 160, 600, { s: 0.75, label: null });
  bubble(g, 270, 540, 560, 110, 196, 590, "“why not just Kafka?”", { size: 44, fill: C.fill.y });
  const op = seg(p, c.opens - 0.03, c.opens + 0.06);
  if (op > 0) {
    const dg = group(g, { o: op, y: lerp(40, 0, easeOut(op)) });
    sheet(dg, 270, 690, 480, 220);
    text(dg, 300, 760, "ADR 0007", { size: 50, font: F.letter, anchor: "start" });
    text(dg, 300, 820, "· context  · options", { size: 34, font: F.head, weight: 700, anchor: "start", color: C.soft });
    text(dg, 300, 866, "· decision  · cost", { size: 34, font: F.head, weight: 700, anchor: "start", color: C.soft });
  }
  const fm = seg(p, c.five - 0.02, c.five + 0.06);
  if (fm > 0) {
    const fg = group(g, { o: fm, s: lerp(1.3, 1, back(fm)), ox: 890, oy: 790 });
    clock(fg, 890, 770, 60, 5 / 60, C.green);
    text(fg, 890, 880, "5 min ✓", { size: 50, font: F.body, weight: 700, color: C.green });
  }
  const w = seg(p, c.write - 0.02, c.write + 0.05), j = seg(p, c.junk - 0.02, c.junk + 0.05), pu = seg(p, c.purpose - 0.01, c.purpose + 0.05);
  if (w > 0) {
    highlight(g, 250, 955, 580 * easeOut(w) + 1, 90, { color: C.fill.y });
    text(g, 540, 1025, "write it down.", { size: 80, font: F.letter, o: w });
  }
  const nk = seg(p, c.newcomers - 0.02, c.newcomers + 0.05);
  if (nk > 0) text(g, 540, 1105, "so newcomers know why it's built like a", { size: 42, font: F.head, weight: 700, color: C.soft, o: nk });
  if (j > 0) {
    // a wobbly little pile of junk: tilted boxes, a loose cable
    const jg = group(g, { x: 260, y: 1200, o: j, r: Math.sin(p * 40) * 1.5 * (1 - pu) });
    box(jg, -150, -20, 90, 60, null, { fill: "pink", stroke: C.red, sw: 3, r: 4 });
    el("rect", { x: -120, y: -66, width: 70, height: 46, rx: 4, fill: C.fill.blue, stroke: C.pen, "stroke-width": 3, transform: "rotate(-14 -85 -43)" }, jg);
    el("rect", { x: -70, y: -4, width: 54, height: 44, rx: 4, fill: C.fill.y, stroke: C.ink, "stroke-width": 3, transform: "rotate(10 -43 18)" }, jg);
    el("path", { d: "M-160 40 q 30 -30 60 0 t 60 -10 t 40 6", fill: "none", stroke: C.ink, "stroke-width": 3 }, jg);
    text(g, 640, 1200, "broken pile of junk", { size: 58, font: F.letter, color: C.red, o: j });
  }
  if (pu > 0) stamp(g, 560, 1295, "on purpose ✓", { color: C.green, size: 52, r: -6, s: lerp(1.7, 1, back(pu)), o: pu });
  const s = seg(p, lerp(c.purpose, 1, 0.5), 1); // p stops at the last word: land by p = 1
  if (s > 0) stamp(g, 885, 1300, "Jef's Notes", { color: C.mustard, size: 42, r: 8, s: lerp(1.6, 1, back(s)), o: s });
}

export const scenes = [
  { id: "hook", beat: "month eight", draw: hook, cues: { asks: "A new engineer", kafka: "straight to Kafka", silence: "Silence" } },
  { id: "problem", beat: "nobody knows", draw: problem, cues: { left: "The people", chat: "The chat", wiki: "The wiki", argues: "argues", nearly: "nearly undoes" } },
  { id: "analogy", beat: "the court", draw: analogy, cues: { writes: "writes down", facts: "the facts", args: "the arguments", reason: "the reasoning", numbered: "numbered", never: "never rewritten" } },
  { id: "how", beat: "the record", draw: how, cues: { context: "the context", options: "the options", decision: "the decision", cost: "its cost", pr: "pull request", next: "next to the code", newone: "Write a new" } },
  { id: "tradeoff", beat: "the cost", draw: tradeoff, cues: { hour: "An hour", weeks: "Two weeks" } },
  { id: "close", beat: "the rule", draw: close, cues: { opens: "opens record", five: "five minutes", write: "Write it down", newcomers: "newcomers know", junk: "pile of junk", purpose: "On purpose" } },
];

export const storyboard = [
  { p: 1, cap: ["Silence."], hi: 0 },
  { p: 1, cap: ["nearly", "undoes", "it."], hi: 1 },
  { p: 1, cap: ["never", "rewritten."], hi: 1 },
  { p: 1, cap: ["Write", "a", "new", "one."], hi: 2 },
  { p: 1, cap: ["if", "you", "don't."], hi: 2 },
  { p: 1, cap: ["On", "purpose."], hi: 1 },
];
