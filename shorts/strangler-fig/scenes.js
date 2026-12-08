// Strangler Fig short: six scenes. Each draw(g, p, c) paints its scene at local progress p (0..1)
// of its beat; c holds the cue points (same 0..1 scale) where the phrases in `cues` are spoken.
import { C, F, el, group, text, box, arrow, highlight, stamp, seg, ease, easeOut, back, lerp, clamp } from "../_kit/kit.js";

export const meta = { vol: "VOL. 1 · DISTRIBUTED", title: "Strangler Fig" };

// ---------------------------------------------------------------- 1 · hook
function hook(g, p, c) {
  // calendar counting months
  const count = easeOut(seg(p, c.months - 0.25, c.months + 0.08));
  const month = Math.max(1, Math.round(lerp(1, 14, count)));
  const cal = group(g, { x: 90, y: 500 });
  box(cal, 0, 0, 330, 360, null, { fill: "paper" });
  el("rect", { x: 0, y: 0, width: 330, height: 90, rx: 16, fill: C.red, filter: "url(#wobble)" }, cal);
  [70, 165, 260].forEach((x) => el("circle", { cx: x, cy: 0, r: 12, fill: C.paper, stroke: C.ink, "stroke-width": 4 }, cal));
  text(cal, 165, 66, "THE REWRITE", { size: 50, font: F.letter, weight: 700, color: C.paper });
  text(cal, 165, 160, "month", { size: 48, font: F.head, color: C.soft });
  text(cal, 165, 315, String(month), { size: 160, font: F.letter, weight: 700, color: month >= 14 ? C.red : C.ink });

  // progress bar stalling at 60%
  const bx = 480, by = 560, bw = 500, bh = 80;
  const fill = 0.6 * count;
  text(g, bx, by - 24, "rewrite progress", { size: 44, font: F.head, anchor: "start", color: C.soft, weight: 700 });
  el("rect", { x: bx, y: by, width: bw * fill, height: bh, rx: 14, fill: C.fill.pink }, g);
  box(g, bx, by, bw, bh, null, { fill: "none" });
  if (fill > 0.12) text(g, bx + bw * fill - 14, by + 56, `${Math.round(fill * 100)}%`, { size: 46, font: F.body, weight: 700, anchor: "end" });
  if (count >= 1) text(g, bx + bw * 0.6 + 20, by + 132, "…stuck", { size: 46, font: F.head, color: C.red, anchor: "start", weight: 700, o: seg(p, c.months + 0.08, c.months + 0.15) });

  // shipped to users: 0
  const o = seg(p, c.shipped - 0.05, c.shipped + 0.05);
  const sh = group(g, { x: 480, y: 760, o });
  text(sh, 0, 50, "shipped to users:", { size: 48, font: F.body, anchor: "start" });
  text(sh, 400, 56, "0", { size: 96, font: F.letter, weight: 700, color: C.red, anchor: "start" });
  el("ellipse", { cx: 422, cy: 24, rx: 56, ry: 64, fill: "none", stroke: C.red, "stroke-width": 5, filter: "url(#wobble)" }, sh);

  // the question
  const q = seg(p, c.q, c.q + 0.12);
  highlight(g, 120, 1010, 840, 110, { draw: easeOut(q) });
  text(g, 540, 1100, "Rewrite it from scratch?", { size: 110, font: F.letter, weight: 700, o: q });
  text(g, 540, 1200, "(the big-bang plan)", { size: 52, font: F.head, color: C.soft, o: seg(p, c.q + 0.12, c.q + 0.25) });
}

// ---------------------------------------------------------------- 2 · problem
function problem(g, p, c) {
  // monolith keeps gaining features
  const feats = ["+ gift cards", "+ new tax rule", "+ coupons v2", "+ dark mode"];
  const n = Math.floor(lerp(0, feats.length + 0.99, seg(p, c.changing - 0.05, c.chase)));
  box(g, 70, 480, 420, 520, null, { fill: "blue" });
  text(g, 280, 560, "old system", { size: 56, font: F.body, weight: 700 });
  text(g, 280, 612, "still changing", { size: 40, font: F.head, color: C.soft });
  feats.slice(0, n).forEach((f, i) => {
    const st = lerp(c.changing - 0.05, c.chase, i / feats.length), s = back(seg(p, st, st + 0.08));
    const sg = group(g, { x: 280, y: 700 + i * 72, s, r: i % 2 ? 2 : -2, ox: 0, oy: 0 });
    el("rect", { x: -150, y: -30, width: 300, height: 60, rx: 10, fill: C.fill.y }, sg);
    text(sg, 0, 14, f, { size: 40, font: F.head, weight: 700 });
  });

  // the rewrite chasing
  const chase = easeOut(seg(p, c.chase, c.chase + 0.25));
  box(g, lerp(620, 590, chase), 560, 400, 200, "the rewrite", { fill: "pink", stroke: C.red, size: 52, sub: "60% done", subsize: 40 });
  arrow(g, 590, 820, 500, 820, { color: C.red, dash: true, draw: chase, bend: -40 });
  text(g, 790, 890, "chasing a\nmoving target", { size: 50, font: F.head, color: C.red, weight: 700, o: seg(p, c.chase + 0.12, c.chase + 0.22) });

  // switch-over day
  const d = seg(p, c.day - 0.05, c.day + 0.1);
  const sd = group(g, { x: 540, y: 1150, s: lerp(0.6, 1, back(d)), o: d, ox: 0, oy: 0 });
  el("path", { d: "M-420 -80 L420 -80 L400 80 L-400 80 Z", fill: C.fill.pink, stroke: C.red, "stroke-width": 5, filter: "url(#wobble)" }, sd);
  text(sd, 0, -10, "⚡ switch-over day", { size: 64, font: F.body, weight: 700, color: C.red });
  text(sd, 0, 50, "everything at once", { size: 46, font: F.head, color: C.red, weight: 700 });
}

// ---------------------------------------------------------------- 3 · analogy
function analogy(g, p, c) {
  const grow = seg(p, c.roots, c.own);
  const year = Math.max(1, Math.round(lerp(1, 8, grow)));
  const tx = 400, tw = 280, top = 640, ground = 1210;
  const trunkO = lerp(1, 0.28, seg(p, c.own, 1));

  // canopy + old trunk
  const crown = el("g", { opacity: trunkO }, g);
  el("ellipse", { cx: 540, cy: 560, rx: 300, ry: 130, fill: "rgba(102,98,90,.12)", stroke: C.soft, "stroke-width": 4, filter: "url(#wobble)" }, crown);
  el("rect", { x: tx, y: top, width: tw, height: ground - top, rx: 20, fill: "rgba(102,98,90,.16)", stroke: C.soft, "stroke-width": 4, filter: "url(#wobble)" }, crown);
  [0.25, 0.55, 0.8].forEach((f, i) => el("path", { d: `M${tx + 40 + i * 80} ${top + 60 + i * 40} q 10 ${120 * f} -6 ${220 * f}`, stroke: C.soft, "stroke-width": 3, fill: "none" }, crown));

  // fig roots grow down and around
  const roots = 5;
  for (let i = 0; i < roots; i++) {
    const start = i / roots * 0.6, gr = clamp((grow - start) / 0.45);
    if (gr <= 0) continue;
    const x0 = tx + 20 + (i * tw) / (roots - 1) * 0.86;
    let d = `M${x0} ${top - 10}`;
    const steps = 24, amp = 50 + (i % 3) * 14, phase = i * 1.3;
    for (let s = 1; s <= steps; s++) {
      const y = top - 10 + (ground - top + 10) * s / steps;
      const x = clamp(x0 + amp * Math.sin(s / steps * Math.PI * 2.2 + phase), tx - 30, tx + tw + 30);
      d += ` L${x.toFixed(1)} ${y.toFixed(1)}`;
    }
    const path = el("path", { d, fill: "none", stroke: C.green, "stroke-width": 11 + (i % 2) * 5, "stroke-linecap": "round", "stroke-linejoin": "round", filter: "url(#wobble)" }, g);
    const L = path.getTotalLength();
    path.setAttribute("stroke-dasharray", `${L * gr} ${L}`);
  }
  // fig leaves on top once grown
  const lv = seg(p, c.year, c.own + 0.1);
  [[380, 520], [470, 470], [600, 480], [700, 530], [540, 540], [650, 610], [420, 600]].forEach(([x, y], i) => {
    const s = back(clamp(lv * 1.6 - i * 0.08));
    if (s > 0) el("ellipse", { cx: x, cy: y, rx: 44 * s, ry: 26 * s, fill: C.fill.green, stroke: C.green, "stroke-width": 3, transform: `rotate(${i * 37} ${x} ${y})` }, g);
  });

  // the seed drops onto the old tree and sprouts
  const fall = easeOut(seg(p, c.seed - 0.04, c.seed + 0.06)), sprout = back(seg(p, c.seed + 0.06, c.seed + 0.14));
  if (fall > 0 && grow < 0.3) {
    const sy = lerp(440, 610, fall), so = 1 - seg(grow, 0.1, 0.3);
    el("ellipse", { cx: 470, cy: sy, rx: 16, ry: 11, fill: C.green, opacity: so }, g);
    if (sprout > 0) el("path", { d: `M470 ${sy - 8} q -6 ${-40 * sprout} 26 ${-60 * sprout}`, stroke: C.green, "stroke-width": 6, fill: "none", "stroke-linecap": "round", opacity: so }, g);
    if (sprout > 0) text(g, 900, 455, "a seed lands", { size: 50, font: F.head, color: C.green, weight: 700, o: so * sprout });
  }

  el("path", { d: `M80 ${ground} C 300 ${ground - 8}, 760 ${ground + 8}, 1000 ${ground}`, stroke: C.ink, "stroke-width": 5, fill: "none", "stroke-linecap": "round" }, g);
  // seed + year counter
  text(g, 860, 760, `year ${year}`, { size: 80, font: F.letter, weight: 700, color: C.green });
  text(g, 200, 700, "old tree", { size: 46, font: F.head, color: C.soft, weight: 700, o: trunkO });
  text(g, 860, 1060, p > c.own ? "stands on\nits own" : "a root at\na time", { size: 50, font: F.head, color: C.green, weight: 700 });
}

// ---------------------------------------------------------------- 4 · how it works
function how(g, p, c) {
  // route state: 0 = monolith, 1 = new service; orders moves, is switched back, then moves again
  const search = ease(seg(p, c.search - 0.02, c.search + 0.06));
  const ordersOut = ease(seg(p, c.orders, c.orders + 0.06)), ordersBack = ease(seg(p, c.back - 0.03, c.back + 0.01)), ordersAgain = ease(seg(p, c.back + 0.04, c.back + 0.075));
  const orders = ordersOut - ordersBack + ordersAgain;

  const ci = seg(p, 0, 0.06), fi = seg(p, c.facade, c.facade + 0.08);
  box(g, 370, 470, 340, 110, "clients", { fill: "paper", o: ci, size: 50 });
  arrow(g, 540, 588, 540, 660, { draw: ci });
  box(g, 230, 670, 620, 150, "routing facade", { fill: "y", sub: "proxy or gateway", size: 56, subsize: 38, o: fi });

  const newO = seg(p, c.search - 0.1, c.search - 0.03);
  const mono = lerp(1, 0.72, Math.max(search * 0.5 + orders * 0.5, 0));
  box(g, 50, 1080, 300, 130, "new search", { fill: "green", stroke: C.green, size: 46, o: newO });
  box(g, 390, 1080, 300, 130, "new orders", { fill: "green", stroke: C.green, size: 46, o: newO });
  const mw = 300 * mono, mh = 190 * mono;
  box(g, 880 - mw / 2, 1145 - mh / 2, mw, mh, "old system", { fill: "blue", size: 46 * Math.max(mono, 0.8), sub: "shrinking", subsize: 34, o: fi });

  // routes from the facade
  const routes = [
    { name: "/search/*", from: 330, to: lerp(880, 200, search), on: search, lx: 250 },
    { name: "/orders/*", from: 540, to: lerp(880, 540, orders), on: orders, lx: 560 },
    { name: "everything else", from: 760, to: 880, on: 0, lx: 900 },
  ];
  const rd = seg(p, c.all - 0.02, c.all + 0.08);
  routes.forEach((r) => {
    const tY = r.to === 880 || r.on < 0.5 ? 1080 - (190 * mono - 130) / 2 - 10 : 1070;
    const col = r.on > 0.5 ? C.green : C.ink;
    arrow(g, r.from, 828, r.to, tY, { color: col, draw: rd, dash: r.on <= 0.5 && r.name === "everything else", bend: (r.to - r.from) * 0.08 });
    text(g, r.lx, 900, r.name, { size: 38, font: F.head, weight: 700, color: col, o: rd, anchor: r.lx > 800 ? "middle" : "middle" });
  });
  if (ordersBack > 0 && ordersAgain < 1) {
    const o = seg(p, c.back - 0.03, c.back) * (1 - seg(p, c.back + 0.05, c.back + 0.08));
    stamp(g, 540, 1300, "↺ switch it back", { color: C.red, size: 50, r: -4, o });
  }
}

// ---------------------------------------------------------------- 5 · trade-off
function tradeoff(g, p, c) {
  const card = (y, title, color, fill, items, t0, t1) => {
    const o = seg(p, t0 - 0.06, t0 + 0.02);
    const cg = group(g, { x: 0, y: lerp(40, 0, easeOut(o)), o });
    box(cg, 80, y, 920, 340, null, { fill: "paper" });
    el("rect", { x: 80, y, width: 920, height: 86, rx: 16, fill, filter: "url(#wobble)" }, cg);
    text(cg, 120, y + 64, title, { size: 64, font: F.letter, weight: 700, anchor: "start" });
    items.forEach(([mark, str], i) => {
      const io = seg(p, [t0, t1][i], [t0, t1][i] + 0.08);
      text(cg, 130, y + 170 + i * 90, mark, { size: 62, font: F.body, weight: 700, color, anchor: "start", o: io });
      text(cg, 200, y + 166 + i * 90, str, { size: 50, font: F.body, anchor: "start", o: io });
    });
  };
  card(480, "you gain", C.green, C.fill.green, [["✓", "ship value at every step"], ["✓", "small risk · easy rollback"]], 0.0);
  card(880, "you pay", C.red, C.fill.pink, [["✗", "run old + new side by side"], ["✗", "keep their data in sync"]], 0.45);
}

// ---------------------------------------------------------------- 6 · close
function close(g, p, c) {
  const o = seg(p, 0, 0.2);
  box(g, 290, 470, 500, 110, "routing facade", { fill: "y", size: 50, o });
  [[190, "search"], [540, "orders"], [890, "billing"]].forEach(([x, n], i) => {
    arrow(g, 400 + i * 140, 588, x, 690, { color: C.green, draw: easeOut(seg(p, 0.05 + i * 0.07, 0.2 + i * 0.07)), o });
    box(g, x - 140, 700, 280, 100, `new ${n}`, { fill: "green", stroke: C.green, size: 42, o });
  });
  const off = seg(p, 0.1, 0.3);
  box(g, 260, 835, 560, 90, off > 0.5 ? "old system · switched off" : "old system", { fill: "blue", dash: true, o: o * lerp(1, 0.45, off), size: 42 });

  const t = seg(p, c.title, c.title + 0.2);
  highlight(g, 170, 980, 740, 120, { draw: easeOut(t), color: C.fill.green });
  text(g, 540, 1080, "Strangler Fig", { size: 150, font: F.letter, weight: 700, o: t });
  text(g, 540, 1165, "replace it, one route at a time", { size: 58, font: F.head, weight: 700, color: C.pen, o: seg(p, c.route, c.route + 0.15) });
  const s = seg(p, c.route + 0.3, c.route + 0.5);
  if (s > 0) stamp(g, 820, 1268, "Jef's Notes", { color: C.mustard, size: 60, r: -8, s: lerp(1.6, 1, back(s)), o: s });
}

export const scenes = [
  { id: "hook", beat: "the hook", draw: hook, cues: { q: "Rewriting", months: "Fourteen", shipped: "shipped" } },
  { id: "problem", beat: "the problem", draw: problem, cues: { changing: "kept changing", chase: "chases", day: "one risky day" } },
  { id: "analogy", beat: "the analogy", draw: analogy, cues: { seed: "starts as a seed", roots: "Its roots", year: "each year", own: "stands on its own" } },
  { id: "how", beat: "how it works", draw: how, cues: { facade: "Put a routing", all: "every request", search: "like search", orders: "Then orders", back: "switch it back" } },
  { id: "tradeoff", beat: "the trade-off", draw: tradeoff, cues: { gain: "You ship", risk: "the risk", side: "Running", sync: "keeping" } },
  { id: "close", beat: "remember it", draw: close, cues: { title: "Strangler", route: "Replace" } },
];

// storyboard: which moment of each scene to show, and a sample caption with one word highlighted
export const storyboard = [
  { p: 0.95, cap: ["Rewriting", "your", "old", "system"], hi: 0 },
  { p: 0.9, cap: ["a", "moving", "target"], hi: 1 },
  { p: 0.82, cap: ["a", "little", "each", "year"], hi: 2 },
  { p: 0.82, cap: ["Then", "orders."], hi: 1 },
  { p: 0.95, cap: ["keeping", "their", "data", "in", "sync"], hi: 2 },
  { p: 1, cap: ["one", "route", "at", "a", "time"], hi: 1 },
];
