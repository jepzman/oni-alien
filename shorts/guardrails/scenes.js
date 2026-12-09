// Guardrails Not Gates: the fourth Solution Architect short (architect theme).
// Shape: myth vs fact. The myth (every change through the board = safe), the reality (a queue, waved through,
// skipped), a mountain road seen from above, the pipeline checks plus people for one-way doors, a two-column
// trade-off, and the fact as a one-line joke.
import { C, F, T, el, group, text, box, arrow, highlight, washi, stamp, db, seg, ease, easeOut, back, lerp, clamp } from "../_kit/kit.js";

export const meta = {
  theme: "architect", vol: "ARCHITECT · VOL. 6 · GOVERNANCE", title: "Guardrails, Not Gates",
  block: { vol: "VOL. 6", no: "05" },
};

// ---------- local helpers ----------
// a barrier gate: booth + arm; arm 0 = closed (horizontal), 1 = open (raised)
function gate(g, x, y, { arm = 0, o = 1, label, L = 300 } = {}) {
  const gg = el("g", { opacity: o }, g);
  box(gg, x, y - 150, 120, 150, null, { fill: "y", r: 8 });
  el("rect", { x: x + 20, y: y - 120, width: 80, height: 50, rx: 6, fill: C.fill.blue, stroke: C.ink, "stroke-width": 3 }, gg);
  const a = -lerp(0, 70, ease(arm)) * Math.PI / 180, px = x, py = y - 40;
  const ex = px - L * Math.cos(a), ey = py + L * Math.sin(a);
  el("path", { d: `M${px} ${py} L ${ex} ${ey}`, stroke: C.red, "stroke-width": 16, "stroke-linecap": "round" }, gg);
  for (let i = 1; i < 6; i += 2) {
    const t0 = i / 6, t1 = (i + 1) / 6;
    el("path", { d: `M${lerp(px, ex, t0)} ${lerp(py, ey, t0)} L ${lerp(px, ex, t1)} ${lerp(py, ey, t1)}`, stroke: "#fff", "stroke-width": 12 }, gg);
  }
  if (label) text(gg, x + 60, y + 50, label, { size: 34, font: F.head, weight: 700, color: C.soft });
  return gg;
}
// a change, as a small card
function card(g, x, y, { o = 1, fill = C.paper, stroke = C.ink, mark, markColor = C.green, w = 70, h = 54 } = {}) {
  const cg = el("g", { opacity: o }, g);
  el("rect", { x, y, width: w, height: h, rx: 6, fill, stroke, "stroke-width": 3, filter: "url(#wobble)" }, cg);
  el("path", { d: `M${x + 12} ${y + 20} H ${x + w - 14} M${x + 12} ${y + 34} H ${x + w - 26}`, stroke: C.soft, "stroke-width": 3 }, cg);
  if (mark) text(cg, x + w - 6, y - 6, mark, { size: 34, font: F.body, weight: 700, color: markColor, anchor: "end" });
  return cg;
}
function person(g, x, y, { s = 1, o = 1, color = C.ink } = {}) {
  const pg = group(g, { x, y, s, o });
  el("circle", { cx: 0, cy: 0, r: 22, fill: C.paper, stroke: color, "stroke-width": 4 }, pg);
  el("path", { d: "M0 22 V 90 M0 90 L -24 140 M0 90 L 24 140 M-34 46 L 0 40 L 34 46", fill: "none", stroke: color, "stroke-width": 4, "stroke-linecap": "round" }, pg);
  return pg;
}

// ---------------------------------------------------------------- 1 · myth
function myth(g, p, c) {
  const m = seg(p, 0, 0.08);
  stamp(g, 240, 520, "MYTH", { color: C.red, size: 74, r: -8, s: lerp(1.6, 1, back(m)), o: m });
  const gt = seg(p, c.change - 0.04, c.change + 0.06);
  gate(g, 700, 900, { o: gt, label: "architecture board" });
  for (let i = 0; i < 4; i++) card(g, 50 + i * 84, 820, { o: seg(gt, i * 0.15, i * 0.15 + 0.3) });
  arrow(g, 80, 790, 360, 790, { draw: Math.max(0.001, gt), color: C.soft, sw: 4, label: "every change", lx: 220, ly: 770, lsize: 36 });
  const sf = seg(p, c.safe - 0.03, c.safe + 0.05);
  if (sf > 0) {
    highlight(g, 140, 1080, 800 * easeOut(sf) + 1, 96, { color: C.fill.y });
    text(g, 540, 1150, "board for everything = safe", { size: 62, font: F.letter, o: sf });
    text(g, 540, 1250, "…right?", { size: 50, font: F.head, weight: 700, color: C.soft, o: seg(p, 0.92, 1) });
  }
}

// ---------------------------------------------------------------- 2 · reality
function reality(g, p, c) {
  const r = seg(p, 0, 0.07);
  stamp(g, 270, 520, "REALITY", { color: C.pen, size: 66, r: -6, s: lerp(1.6, 1, back(r)), o: r });
  gate(g, 640, 920, { arm: 0 });
  // the queue grows
  const q = seg(p, c.queue - 0.03, c.long + 0.05);
  const n = Math.round(10 * q);
  for (let i = 0; i < n; i++) card(g, 40 + (i % 4) * 74, 760 + Math.floor(i / 4) * 70, {});
  if (q > 0.5) text(g, 190, 1010, "the queue", { size: 38, font: F.head, weight: 700, color: C.soft, o: seg(q, 0.5, 0.8) });
  if (q > 0) {
    // two-week calendar
    const cg = group(g, { o: q });
    box(cg, 760, 470, 250, 170, null, { fill: "paper", r: 8 });
    el("rect", { x: 760, y: 470, width: 250, height: 44, rx: 8, fill: C.red, opacity: 0.85 }, cg);
    text(cg, 885, 504, "WAIT", { size: 32, font: F.letter, color: "#fff" });
    text(cg, 885, 600, "2 weeks", { size: 54, font: F.letter, color: C.red });
  }
  // waved through: cards that went past the gate, each with a lazy tick
  const w = seg(p, c.waved - 0.02, c.waved + 0.08);
  for (let i = 0; i < 4; i++) card(g, 800 + (i % 2) * 110, 700 + Math.floor(i / 2) * 76, { o: seg(w, i * 0.2, i * 0.2 + 0.3), mark: "✓" });
  if (w > 0) text(g, 890, 880, "waved through", { size: 38, font: F.head, weight: 700, color: C.green, o: w });
  // quietly skipped: one card sneaks round under the gate
  const s = seg(p, c.skip - 0.02, c.skip + 0.1);
  if (s > 0) {
    arrow(g, 340, 1090, 900, 1090, { color: C.mustard, dash: true, bend: -90, draw: easeOut(s), sw: 5 });
    const t = easeOut(s), x = lerp(340, 880, t), y = 1090 + Math.sin(t * Math.PI) * 45 - 27;
    card(g, x - 35, y, { fill: C.fill.orange, stroke: C.mustard });
    text(g, 620, 1240, "quietly skipped", { size: 46, font: F.letter, color: C.mustard, o: seg(s, 0.3, 0.7) });
  }
}

// ---------------------------------------------------------------- 3 · the mountain road, from above
function road(g, p, c) {
  const A = [80, 1060], B = [1000, 560];
  const dx = B[0] - A[0], dy = B[1] - A[1], len = Math.hypot(dx, dy), u = [dx / len, dy / len], n = [-u[1], u[0]]; // n points down-right
  const at = (t, off = 0) => [A[0] + dx * t + n[0] * off, A[1] + dy * t + n[1] * off];
  const poly = (pts) => pts.map((q) => q.join(",")).join(" ");
  // the drop (cliff) beyond the rail, hatched
  el("polygon", { points: poly([at(0, 72), at(1, 72), at(1, 230), at(0, 230)]), fill: "rgba(36,33,30,.10)" }, g);
  for (let k = 0; k < 18; k++) {
    const s0 = at(k / 18, 80), s1 = at(k / 18 + 0.04, 220);
    el("path", { d: `M${s0[0]} ${s0[1]} L ${s1[0]} ${s1[1]}`, stroke: C.soft, "stroke-width": 3, opacity: 0.5 }, g);
  }
  const cl = at(0.25, 170);
  text(g, cl[0], cl[1] + 12, "the cliff", { size: 40, font: F.head, weight: 700, color: C.red, o: 0.9 });
  // the road
  el("polygon", { points: poly([at(0, -60), at(1, -60), at(1, 60), at(0, 60)]), fill: "rgba(107,100,90,.25)", stroke: C.ink, "stroke-width": 4, filter: "url(#wobble)" }, g);
  const c0 = at(0), c1 = at(1);
  el("path", { d: `M${c0[0]} ${c0[1]} L ${c1[0]} ${c1[1]}`, stroke: "#fff", "stroke-width": 5, "stroke-dasharray": "26 20" }, g);
  // checkpoints every kilometre: shown, then crossed out
  const ck = seg(p, c.check - 0.03, c.check + 0.05), ckx = seg(p, c.they - 0.03, c.they + 0.04);
  [0.2, 0.5, 0.8].forEach((t) => {
    if (ck <= 0) return;
    const q = at(t, -110);
    const bg = group(g, { x: q[0], y: q[1], o: ck * (1 - 0.6 * ckx) });
    el("rect", { x: -34, y: -50, width: 68, height: 56, rx: 6, fill: C.fill.y, stroke: C.ink, "stroke-width": 3 }, bg);
    text(bg, 0, -12, "STOP", { size: 22, font: F.letter, color: C.red });
    if (ckx > 0) el("path", { d: `M-44 -60 L ${lerp(-44, 44, ckx)} ${lerp(-60, 16, ckx)}`, stroke: C.red, "stroke-width": 7, "stroke-linecap": "round" }, bg);
  });
  if (ck > 0 && ckx <= 0) text(g, 330, 560, "a checkpoint every km?", { size: 44, font: F.head, weight: 700, color: C.red, o: ck });
  // the guardrail, drawn along the edge
  const gr = seg(p, c.rail - 0.02, c.rail + 0.12);
  if (gr > 0) {
    const r0 = at(0, 70), r1 = at(gr, 70);
    el("path", { d: `M${r0[0]} ${r0[1]} L ${r1[0]} ${r1[1]}`, stroke: C.mustard, "stroke-width": 12, "stroke-linecap": "round" }, g);
    for (let k = 0; k <= 20 * gr; k++) { const q = at(k / 20, 70); el("circle", { cx: q[0], cy: q[1], r: 8, fill: C.ink }, g); }
    const lb = at(0.62, 120);
    text(g, lb[0] + 40, lb[1] + 30, "guardrail", { size: 46, font: F.letter, color: C.mustard, o: seg(gr, 0.6, 1) });
  }
  // the car: drives along at its own speed, drifts to the edge, the rail pushes it back
  const dr = seg(p, c.drive - 0.05, 1);
  const t = lerp(0.04, 0.85, dr);
  const bump = seg(p, c.catch - 0.05, c.catch + 0.02), back2 = seg(p, c.catch + 0.02, c.catch + 0.1);
  const lat = lerp(-20, 40, ease(bump)) - 50 * easeOut(back2) * 0.8;
  const q = at(t, lat), ang = Math.atan2(dy, dx) * 180 / Math.PI + (bump > 0 && back2 < 1 ? 8 * (1 - back2) : 0);
  const car = group(g, { x: q[0], y: q[1], r: ang });
  el("rect", { x: -44, y: -24, width: 88, height: 48, rx: 12, fill: C.fill.blue, stroke: C.pen, "stroke-width": 4 }, car);
  el("rect", { x: 4, y: -18, width: 26, height: 36, rx: 5, fill: "rgba(255,255,255,.8)", stroke: C.pen, "stroke-width": 2 }, car);
  if (dr > 0.1) text(g, 220, 1240, "your own speed", { size: 44, font: F.head, weight: 700, color: C.pen, o: seg(dr, 0.1, 0.25) });
  const bk = seg(p, c.catch - 0.01, c.catch + 0.05);
  if (bk > 0) stamp(g, 760, 1200, "caught ✓", { color: C.green, size: 56, r: -6, s: lerp(1.6, 1, back(bk)), o: bk });
}

// ---------------------------------------------------------------- 4 · how: checks on every change, people for one-way doors
function how(g, p, c) {
  const o0 = seg(p, 0, 0.05);
  const cg = group(g, { o: o0 });
  card(cg, 80, 590, { w: 170, h: 120 });
  text(cg, 165, 750, "every change", { size: 34, font: F.head, weight: 700, color: C.soft });
  arrow(cg, 262, 650, 320, 650);
  box(cg, 330, 470, 680, 360, null, { fill: "paper" });
  el("rect", { x: 330, y: 470, width: 680, height: 70, rx: 16, fill: C.fill.blue }, cg);
  text(cg, 360, 518, "pipeline checks", { size: 44, font: F.letter, anchor: "start" });
  [["data stays in Europe", c.data], ["encryption on", c.enc], ["costs tagged", c.cost]].forEach(([t, at], i) => {
    const o = seg(p, at - 0.02, at + 0.04), y = 610 + i * 72;
    text(g, 370, y, t + "?", { size: 42, font: F.body, weight: 700, anchor: "start", o: Math.max(0.2, o) * o0 });
    if (o > 0) text(g, 970, y, "✓", { size: 52, font: F.body, weight: 700, color: C.green, anchor: "end", o });
  });
  const sec = seg(p, c.secs - 0.02, c.secs + 0.05);
  if (sec > 0) text(g, 970, 808, "⏱ in seconds", { size: 40, font: F.head, weight: 700, color: C.green, anchor: "end", o: sec });
  // people, only for the one-way doors
  const pe = seg(p, c.people - 0.02, c.people + 0.05);
  if (pe > 0) {
    text(g, 540, 920, "people: only for one-way doors", { size: 46, font: F.letter, color: C.red, o: pe });
    person(g, 120, 990, { s: 0.85, o: pe });
  }
  [["new database", c.db], ["new vendor", c.vendor], ["public contract", c.contract]].forEach(([t, at], i) => {
    const o = seg(p, at - 0.02, at + 0.04);
    if (o <= 0) return;
    const x = 210 + i * 270, dg = group(g, { o, y: lerp(30, 0, easeOut(o)) });
    box(dg, x, 980, 250, 130, null, { fill: "pink", stroke: C.red });
    el("rect", { x: x + 18, y: 1000, width: 46, height: 90, fill: C.paper, stroke: C.red, "stroke-width": 3 }, dg);
    el("circle", { cx: x + 54, cy: 1048, r: 4, fill: C.red }, dg);
    text(dg, x + 160, 1056, t.replace(" ", "\n"), { size: 36, font: F.body, weight: 700, lh: 1.05 });
  });
}

// ---------------------------------------------------------------- 5 · trade-off: two columns
function tradeoff(g, p, c) {
  const col = (x, title, color, fill, items, at0) => {
    const o = seg(p, at0 - 0.04, at0 + 0.04);
    if (o <= 0) return;
    const cg = group(g, { o, y: lerp(30, 0, easeOut(o)) });
    el("rect", { x, y: 480, width: 440, height: 90, rx: 14, fill, filter: "url(#wobble)" }, cg);
    text(cg, x + 220, 543, title, { size: 56, font: F.letter, color });
    items.forEach(([t, at], i) => {
      const io = seg(p, at - 0.02, at + 0.05);
      if (io <= 0) return;
      const ig = group(g, { o: io });
      box(ig, x, 610 + i * 230, 440, 200, null, { fill: "paper", stroke: color });
      text(ig, x + 220, 690 + i * 230, t[0], { size: 42, font: F.body, weight: 700, color: C.ink });
      text(ig, x + 220, 750 + i * 230, t[1], { size: 34, font: F.head, weight: 700, color: C.soft });
    });
  };
  col(70, "you gain", C.green, C.fill.green, [[["no queue", "ship when ready"], c.queue], [["every change checked", "not just the reviewed"], c.checked]], c.gain);
  col(570, "you pay", C.red, C.fill.pink, [[["writing the checks", "someone owns them"], c.writes], [["keeping them working", "or they get ignored"], c.keeps]], c.pay);
  const d = seg(p, c.gain, c.pay);
  if (d > 0) el("path", { d: `M540 480 V ${lerp(480, 1060, d)}`, stroke: C.soft, "stroke-width": 3, "stroke-dasharray": "10 10" }, g);
}

// ---------------------------------------------------------------- 6 · fact
function close(g, p, c) {
  const f = seg(p, 0, 0.08);
  stamp(g, 220, 520, "FACT", { color: C.green, size: 74, r: -8, s: lerp(1.6, 1, back(f)), o: f });
  // left: a gate, and someone sneaking round it
  const gs = seg(p, c.gate - 0.04, c.gate + 0.04), sn = seg(p, c.gate, c.nobody);
  gate(g, 300, 900, { o: gs, L: 220 });
  if (gs > 0) {
    arrow(g, 60, 960, 460, 960, { color: C.mustard, dash: true, bend: -70, draw: easeOut(sn), sw: 4 });
    const t = easeOut(sn), x = lerp(60, 460, t), y = 960 + Math.sin(t * Math.PI) * 35 - 120;
    person(g, x, y, { s: 0.55, color: C.mustard });
    text(g, 200, 1110, "sneaks round", { size: 40, font: F.head, weight: 700, color: C.mustard, o: seg(sn, 0.3, 0.6) });
  }
  // right: a guardrail along a cliff edge; nobody goes round that
  const gr = seg(p, c.nobody - 0.03, c.nobody + 0.05);
  if (gr > 0) {
    const rg = group(g, { o: gr });
    el("path", { d: "M580 900 H 1010", stroke: C.mustard, "stroke-width": 14, "stroke-linecap": "round" }, rg);
    for (let k = 0; k < 7; k++) el("path", { d: `M${600 + k * 66} 900 V 960`, stroke: C.ink, "stroke-width": 7 }, rg);
    el("rect", { x: 560, y: 970, width: 470, height: 90, fill: "rgba(36,33,30,.10)" }, rg);
    for (let k = 0; k < 10; k++) el("path", { d: `M${570 + k * 46} 976 L ${600 + k * 46} 1054`, stroke: C.soft, "stroke-width": 3, opacity: 0.6 }, rg);
    person(g, 790, 700, { s: 0.8, o: gr });
    text(g, 795, 1110, "…no way round", { size: 40, font: F.head, weight: 700, color: C.green, o: gr });
  }
  const s = seg(p, lerp(c.nobody, 1, 0.35), lerp(c.nobody, 1, 0.7)); // p stops at the last word
  if (s > 0) {
    highlight(g, 120, 1170, 840, 90, { color: C.fill.y });
    text(g, 540, 1235, "build the rail, not the gate.", { size: 58, font: F.letter, o: s });
  }
  const st = seg(p, lerp(c.nobody, 1, 0.72), 1);
  if (st > 0) stamp(g, 860, 1330, "Jef's Notes", { color: C.mustard, size: 42, r: 8, s: lerp(1.6, 1, back(st)), o: st });
}

export const scenes = [
  { id: "myth", beat: "the myth", draw: myth, cues: { change: "every change", safe: "stays safe" } },
  { id: "reality", beat: "reality", draw: reality, cues: { queue: "the queue", long: "two weeks", waved: "waved through", skip: "quietly skip" } },
  { id: "road", beat: "the road", draw: road, cues: { check: "a checkpoint", they: "They put", rail: "a guardrail", drive: "You drive", catch: "catches you" } },
  { id: "how", beat: "the checks", draw: how, cues: { data: "Data stays", enc: "Encryption on", cost: "Costs tagged", secs: "in seconds", people: "Keep people", db: "a new database", vendor: "a new vendor", contract: "a public contract" } },
  { id: "tradeoff", beat: "gain · pay", draw: tradeoff, cues: { gain: "You gain", queue: "no queue", checked: "every change checked", pay: "You pay", writes: "someone writes", keeps: "keeps them" } },
  { id: "close", beat: "the fact", draw: close, cues: { gate: "around a gate", nobody: "Nobody sneaks" } },
];

export const storyboard = [
  { p: 1, cap: ["stays", "safe."], hi: 1 },
  { p: 1, cap: ["quietly", "skip", "it."], hi: 1 },
  { p: 1, cap: ["before", "the", "cliff."], hi: 2 },
  { p: 1, cap: ["a", "public", "contract."], hi: 2 },
  { p: 1, cap: ["keeps", "them", "working."], hi: 2 },
  { p: 1, cap: ["a", "guardrail."], hi: 1 },
];
