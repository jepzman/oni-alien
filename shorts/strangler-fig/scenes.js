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
const BARK = "#8A7158", BARK_FILL = "rgba(138,113,88,.30)", OLD_LEAF = "#B9B49F", FIG_DARK = "#3E5B46", FIG = "#6F9877", FIG_LEAF = "#9CBF9F";
const TOP = 660, GROUND = 1210, CX = 540;
// half-width of the old trunk at height y (flares at the base)
const trunkHW = (y) => 84 + (y - 780) * 0.012 + Math.pow(seg(y, 1120, GROUND), 2) * 70;
const OLD_CROWN = [[400, 545, 92], [505, 480, 104], [625, 492, 98], [712, 566, 82], [560, 588, 92], [438, 606, 76], [326, 606, 62], [780, 620, 56]];
const FIG_CROWN = [[380, 520, 100], [500, 440, 118], [640, 455, 110], [745, 545, 92], [575, 560, 104], [430, 600, 86], [300, 590, 70], [810, 610, 66], [545, 640, 70]];

// a cloud-like crown: stroked circles, then the same circles filled again to hide inner strokes
function crown(g, clumps, { fill, stroke, s = 1, o = 1, ox = CX, oy = 560 }) {
  const cg = el("g", { opacity: o, transform: `translate(${ox} ${oy}) scale(${s}) translate(${-ox} ${-oy})` }, g);
  clumps.forEach(([x, y, r]) => el("circle", { cx: x, cy: y, r, fill, stroke, "stroke-width": 5, filter: "url(#wobble)" }, cg));
  clumps.forEach(([x, y, r]) => el("circle", { cx: x, cy: y, r: r - 4, fill }, cg));
  return cg;
}

// points of one fig root: it spirals down around the trunk; z > 0 means in front of the trunk
function rootPoints(i, n, upto) {
  const pts = [], dir = i % 2 ? 1 : -1, turns = 0.9 + (i % 3) * 0.22, th0 = (i / n) * Math.PI * 2;
  const steps = 90;
  for (let k = 0; k <= steps; k++) {
    const f = k / steps; if (f > upto) break;
    const y = lerp(TOP, GROUND + 10, f);
    const r = trunkHW(Math.max(y, 780)) + 8, spread = seg(y, TOP, 790);
    const th = th0 + dir * turns * Math.PI * 2 * f;
    // near the ground the roots splay out into the soil
    const splay = seg(y, 1150, GROUND + 10) * (60 + (i % 3) * 25) * Math.sign(Math.sin(th) || 1);
    pts.push({ x: CX + Math.sin(th) * r * lerp(0.15, 1, spread) + splay, y, z: Math.cos(th) });
  }
  return pts;
}
// split a root into runs in front of / behind the trunk
function runs(pts, front) {
  const out = []; let cur = [];
  pts.forEach((p, k) => {
    const vis = front ? p.z >= -0.05 : p.z < 0.05;
    if (vis) cur.push(p); else if (cur.length) { out.push(cur); cur = []; }
  });
  if (cur.length) out.push(cur);
  return out.filter((r) => r.length > 1).map((r) => "M" + r.map((p) => `${p.x.toFixed(1)} ${p.y.toFixed(1)}`).join(" L"));
}

function analogy(g, p, c) {
  const grow = seg(p, c.roots, c.own);
  const year = Math.max(1, Math.round(lerp(1, 8, grow)));
  const hollow = seg(p, c.own - 0.02, c.own + 0.1);
  const N = 7;
  const reach = (i) => clamp((grow - (i / N) * 0.45) / 0.55);
  const L = g; // labels stay full size
  g = group(L, { s: 0.85, ox: CX, oy: GROUND }); // the tree, scaled to keep the crown below the title

  // ground with grass
  el("path", { d: `M70 ${GROUND} C 300 ${GROUND - 8}, 760 ${GROUND + 8}, 1010 ${GROUND}`, stroke: C.ink, "stroke-width": 5, fill: "none", "stroke-linecap": "round" }, g);
  [130, 175, 250, 820, 880, 950].forEach((x, i) => el("path", { d: `M${x} ${GROUND} l ${-8 + i % 2 * 4} -26 M${x + 10} ${GROUND} l 4 -34 M${x + 20} ${GROUND} l 10 -22`, stroke: C.green, "stroke-width": 4, fill: "none", "stroke-linecap": "round" }, g));

  // roots behind the trunk (lighter), drawn first
  for (let i = 0; i < N; i++) {
    if (reach(i) <= 0) continue;
    runs(rootPoints(i, N, reach(i)), false).forEach((d) =>
      el("path", { d, fill: "none", stroke: FIG, "stroke-width": 12, "stroke-linecap": "round", "stroke-linejoin": "round", opacity: lerp(0.35, 0.9, hollow) }, g));
  }

  // the old tree: trunk + two branches, bark lines; it turns into a hollow outline at the end
  const trunk = `M${CX - 150} ${GROUND} Q ${CX - 88} ${GROUND - 20} ${CX - 86} ${GROUND - 100} L ${CX - 84} 780
    C ${CX - 84} 720, ${CX - 115} 665, ${CX - 160} 590 L ${CX - 128} 576 C ${CX - 92} 640, ${CX - 45} 686, ${CX - 8} 694
    C ${CX + 30} 680, ${CX + 80} 625, ${CX + 118} 568 L ${CX + 150} 584 C ${CX + 112} 650, ${CX + 84} 720, ${CX + 84} 780
    L ${CX + 86} ${GROUND - 100} Q ${CX + 88} ${GROUND - 20} ${CX + 150} ${GROUND} Z`;
  el("path", { d: trunk, fill: BARK_FILL, stroke: BARK, "stroke-width": 5, "stroke-linejoin": "round", filter: "url(#wobble)", opacity: lerp(1, 0, hollow) }, g);
  el("path", { d: trunk, fill: "none", stroke: BARK, "stroke-width": 4, "stroke-dasharray": "14 12", opacity: hollow * 0.7 }, g);
  const bark = el("g", { opacity: lerp(1, 0, hollow), stroke: BARK, "stroke-width": 3, fill: "none", "stroke-linecap": "round" }, g);
  [[-50, 820, 120], [-10, 900, 160], [35, 800, 110], [55, 960, 140], [-40, 1040, 100], [10, 1110, 70]].forEach(([dx, y, h]) =>
    el("path", { d: `M${CX + dx} ${y} q 6 ${h / 2} -3 ${h}`, }, bark));

  // old crown fades as the fig crown grows over it
  const figC = back(seg(p, c.year - 0.05, c.own + 0.05));
  crown(g, OLD_CROWN, { fill: OLD_LEAF, stroke: C.soft, o: lerp(1, 0.0, seg(p, c.year, c.own + 0.05)) });
  if (figC > 0) {
    crown(g, FIG_CROWN, { fill: FIG_LEAF, stroke: FIG_DARK, s: figC, oy: 640 });
    // a few fig leaves with a midrib
    [[420, 470, 30], [520, 400, -20], [650, 420, 15], [740, 520, -35], [330, 560, 40], [600, 540, 10], [470, 570, -15]].forEach(([x, y, r], k) => {
      const ls = clamp(figC * 1.4 - k * 0.06);
      if (ls <= 0) return;
      const lg = group(g, { x, y, r, s: ls });
      el("path", { d: "M-34 0 Q 0 -24 34 0 Q 0 24 -34 0 Z", fill: FIG, stroke: FIG_DARK, "stroke-width": 3 }, lg);
      el("path", { d: "M-28 0 L 28 0", stroke: FIG_DARK, "stroke-width": 2 }, lg);
    });
  }

  // roots in front of the trunk: dark outline + green body = a round, woody look
  for (let i = 0; i < N; i++) {
    if (reach(i) <= 0) continue;
    const w = 12 + (i % 3) * 3;
    runs(rootPoints(i, N, reach(i)), true).forEach((d) => {
      el("path", { d, fill: "none", stroke: FIG_DARK, "stroke-width": w + 6, "stroke-linecap": "round", "stroke-linejoin": "round", filter: "url(#wobble)" }, g);
      el("path", { d, fill: "none", stroke: FIG, "stroke-width": w, "stroke-linecap": "round", "stroke-linejoin": "round", filter: "url(#wobble)" }, g);
    });
  }

  // the seed drops into the fork of the old tree and sprouts
  const fall = easeOut(seg(p, c.seed - 0.04, c.seed + 0.06)), sprout = back(seg(p, c.seed + 0.06, c.seed + 0.14));
  if (fall > 0 && grow < 0.25) {
    const sy = lerp(420, 680, fall), so = 1 - seg(grow, 0.08, 0.25);
    el("ellipse", { cx: CX, cy: sy, rx: 15, ry: 11, fill: FIG_DARK, opacity: so }, g);
    if (sprout > 0) {
      el("path", { d: `M${CX} ${sy - 8} q -4 ${-36 * sprout} 24 ${-56 * sprout}`, stroke: FIG_DARK, "stroke-width": 6, fill: "none", "stroke-linecap": "round", opacity: so }, g);
      const lg = group(g, { x: CX + 24 * sprout, y: sy - 8 - 56 * sprout, r: -30, s: sprout, o: so });
      el("path", { d: "M0 0 Q 14 -16 30 0 Q 14 14 0 0 Z", fill: FIG, stroke: FIG_DARK, "stroke-width": 3 }, lg);
      text(L, 880, 470, "a seed lands", { size: 50, font: F.head, color: FIG_DARK, weight: 700, o: so * sprout });
    }
  }

  // labels
  g = L;
  text(g, 930, 800, `year ${year}`, { size: 84, font: F.letter, weight: 700, color: FIG_DARK });
  text(g, 190, 860, "old tree", { size: 48, font: F.head, color: BARK, weight: 700, o: lerp(1, 0.4, hollow) });
  arrow(g, 210, 880, 455, 930, { color: BARK, sw: 3, bend: 30, o: lerp(1, 0.4, hollow) });
  text(g, 930, 1060, p > c.own ? "stands on\nits own" : "a root at\na time", { size: 52, font: F.head, color: FIG_DARK, weight: 700 });
}

// ---------------------------------------------------------------- 4 · how it works
function how(g, p, c) {
  // route state: 0 = monolith, 1 = new service; orders moves, is switched back, then moves again
  const search = ease(seg(p, c.search - 0.02, c.search + 0.06));
  const ordersOut = ease(seg(p, c.orders, c.orders + 0.06)), ordersBack = ease(seg(p, c.back, c.back + 0.03)), ordersAgain = ease(seg(p, c.back + 0.04, c.back + 0.075));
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
    const o = seg(p, c.back, c.back + 0.02) * (1 - seg(p, c.back + 0.06, c.back + 0.09));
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
