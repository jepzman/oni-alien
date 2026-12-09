// Pattern Shorts kit: shared drawing helpers, page chrome and captions.
// Everything is drawn from a time value, never from the wall clock, so each frame is repeatable.
// Canvas: 1080 x 1920. Keep content in y 440–1300; captions sit in y 1340–1520.

export const W = 1080, H = 1920;
export const C = {
  paper: "#FCFBF7", dot: "#C7C1B4", ink: "#232323", soft: "#66625A",
  pen: "#23395B", red: "#B5452F", green: "#55755C", mustard: "#D9A33A", pink: "#CC8478",
  fill: {
    blue: "rgba(35,57,91,.10)", green: "rgba(122,156,128,.35)", y: "rgba(217,163,58,.38)",
    pink: "rgba(204,132,120,.32)", paper: "#FCFBF7", none: "none",
  },
};
export const F = {
  letter: "'Amatic SC', cursive", head: "'Caveat', cursive", body: "'Kalam', cursive", hand: "'Patrick Hand', cursive",
};
// theme-only values (tape colours, caption highlight, grid); C and F above are switched in place by applyTheme
export const T = { name: "vol1", tape: "rgba(217,163,58,.55)", tapes: ["rgba(217,163,58,.55)"], hi: "rgba(217,163,58,.6)", letterWeight: 700 };

// Themes. "vol1" is the pattern shelf (default). "architect" follows .theme-architect in public/assets/bujo.css:
// drafting sheet, cobalt blueprint grid, orange accent, Architects Daughter headlines, a title block.
const THEMES = {
  architect: {
    C: { paper: "#FFFDF7", dot: "rgba(39,83,201,.13)", ink: "#24211E", soft: "#6B645A", pen: "#2753C9", red: "#D64545",
      green: "#0E9A8A", mustard: "#EE6A2F", pink: "#E58A7A",
      fill: { blue: "rgba(39,83,201,.10)", green: "rgba(14,154,138,.22)", y: "rgba(255,214,0,.45)", pink: "rgba(214,69,69,.16)",
        orange: "rgba(238,106,47,.20)", paper: "#FFFDF7", none: "none" } },
    F: { letter: "'Architects Daughter', cursive" },
    T: { name: "architect", tape: "rgba(238,106,47,.42)", tapes: ["rgba(238,106,47,.42)", "rgba(14,154,138,.36)", "rgba(255,196,30,.52)"],
      hi: "rgba(238,106,47,.45)", letterWeight: 400 },
  },
};
export function applyTheme(name) {
  const th = THEMES[name];
  if (!th) return;
  Object.assign(C, th.C, { fill: { ...C.fill, ...th.C.fill } });
  Object.assign(F, th.F); Object.assign(T, th.T);
}

// ---------- timing ----------
export const clamp = (v, a = 0, b = 1) => Math.min(b, Math.max(a, v));
export const seg = (p, a, b) => clamp((p - a) / (b - a)); // local 0..1 progress of p inside [a, b]
export const ease = (x) => (x < 0.5 ? 4 * x * x * x : 1 - Math.pow(-2 * x + 2, 3) / 2);
export const easeOut = (x) => 1 - Math.pow(1 - x, 3);
export const back = (x) => { const c = 1.7; return 1 + (c + 1) * Math.pow(x - 1, 3) + c * Math.pow(x - 1, 2); };
export const lerp = (a, b, x) => a + (b - a) * x;

// ---------- svg ----------
const NS = "http://www.w3.org/2000/svg";
export function el(tag, attrs = {}, parent) {
  const n = document.createElementNS(NS, tag);
  for (const [k, v] of Object.entries(attrs)) if (v !== undefined && v !== null) n.setAttribute(k, v);
  if (parent) parent.appendChild(n);
  return n;
}
export function group(parent, { x = 0, y = 0, s = 1, r = 0, o = 1, ox = 0, oy = 0 } = {}) {
  return el("g", {
    transform: `translate(${x} ${y}) translate(${ox} ${oy}) rotate(${r}) scale(${s}) translate(${-ox} ${-oy})`,
    opacity: o,
  }, parent);
}

// text with \n line breaks; anchor: start | middle | end
export function text(parent, x, y, str, { size = 40, font = F.body, color = C.ink, anchor = "middle", weight = 400, lh = 1.15, o = 1 } = {}) {
  const t = el("text", { x, y, "font-size": size, "font-family": font, fill: color, "text-anchor": anchor, "font-weight": weight, opacity: o }, parent);
  String(str).split("\n").forEach((line, i) => {
    const s = el("tspan", { x, dy: i ? size * lh : 0 }, t);
    s.textContent = line;
  });
  return t;
}

// hand-drawn box: wobbly stroke (filter), soft fill, optional label + sub
export function box(parent, x, y, w, h, label, { fill = "paper", stroke = C.ink, size = 46, sub, subsize = 32, dash, o = 1, sw = 4, r = 16 } = {}) {
  const g = el("g", { opacity: o }, parent);
  el("rect", { x, y, width: w, height: h, rx: r, fill: C.fill[fill] ?? fill, stroke, "stroke-width": sw, "stroke-dasharray": dash ? "14 10" : null, filter: "url(#wobble)" }, g);
  if (label) {
    const cy = y + h / 2 + size * 0.35 - (sub ? subsize * 0.65 : 0);
    text(g, x + w / 2, cy, label, { size, font: F.body, weight: 700 });
    if (sub) text(g, x + w / 2, cy + subsize * 1.25, sub, { size: subsize, font: F.head, color: C.soft });
  }
  return g;
}

// arrow drawn from (x1,y1) to (x2,y2), bent by `bend` px; `draw` 0..1 animates the stroke
export function arrow(parent, x1, y1, x2, y2, { color = C.ink, draw = 1, bend = 0, dash, sw = 5, label, lx, ly, lsize = 34, lcolor, o = 1 } = {}) {
  const g = el("g", { opacity: o }, parent);
  const mx = (x1 + x2) / 2, my = (y1 + y2) / 2, dx = x2 - x1, dy = y2 - y1, len = Math.hypot(dx, dy) || 1;
  const cx = mx - (dy / len) * bend, cy = my + (dx / len) * bend;
  const d = `M${x1} ${y1} Q${cx} ${cy} ${x2} ${y2}`;
  const p = el("path", { d, fill: "none", stroke: color, "stroke-width": sw, "stroke-linecap": "round", filter: "url(#wobble)" }, g);
  const L = p.getTotalLength();
  if (dash) p.setAttribute("stroke-dasharray", "16 12");
  if (draw < 1) { p.setAttribute("stroke-dasharray", `${L * draw} ${L}`); }
  if (draw > 0.92) {
    const a = Math.atan2(y2 - cy, x2 - cx), hl = 24;
    el("path", {
      d: `M${x2 - hl * Math.cos(a - 0.45)} ${y2 - hl * Math.sin(a - 0.45)} L${x2} ${y2} L${x2 - hl * Math.cos(a + 0.45)} ${y2 - hl * Math.sin(a + 0.45)}`,
      fill: "none", stroke: color, "stroke-width": sw, "stroke-linecap": "round", "stroke-linejoin": "round",
    }, g);
  }
  if (label && draw > 0.5) text(g, lx ?? cx, ly ?? cy - 14, label, { size: lsize, font: F.head, weight: 700, color: lcolor ?? color, o: seg(draw, 0.5, 0.9) });
  return g;
}

// highlighter swipe behind a region
export function highlight(parent, x, y, w, h, { color = C.fill.y, draw = 1 } = {}) {
  return el("rect", { x, y, width: w * draw, height: h, rx: h / 3, fill: color, transform: `rotate(-1.2 ${x} ${y})` }, parent);
}

// washi tape strip with a label
export function washi(parent, x, y, w, label, { color = T.tape, r = -2, size = 34 } = {}) {
  const g = el("g", { transform: `rotate(${r} ${x} ${y})` }, parent);
  el("path", { d: `M${x} ${y} l${w} 0 l-8 12 l8 12 l-8 12 l8 12 l-${w} 0 l8 -12 l-8 -12 l8 -12 z`, fill: color }, g);
  if (label) text(g, x + w / 2, y + 36, label, { size: T.name === "architect" ? size * 0.8 : size, font: F.letter, weight: T.letterWeight, color: C.ink });
  return g;
}

// round rubber stamp
export function stamp(parent, x, y, label, { color = C.red, r = -10, size = 56, o = 1, s = 1 } = {}) {
  const g = group(parent, { x, y, r, s, o });
  const w = label.length * size * 0.42 + 60;
  el("rect", { x: -w / 2, y: -size * 0.95, width: w, height: size * 1.6, rx: 14, fill: "none", stroke: color, "stroke-width": 6, filter: "url(#rough)" }, g);
  el("rect", { x: -w / 2 + 9, y: -size * 0.95 + 9, width: w - 18, height: size * 1.6 - 18, rx: 9, fill: "none", stroke: color, "stroke-width": 2.5, filter: "url(#rough)" }, g);
  text(g, 0, size * 0.32, label, { size: T.name === "architect" ? size * 0.8 : size, font: F.letter, weight: T.letterWeight, color, });
  return g;
}

// ---------- page ----------
export function setupStage(root) {
  root.innerHTML = "";
  const svg = el("svg", { width: W, height: H, viewBox: `0 0 ${W} ${H}` }, root);
  const defs = el("defs", {}, svg);
  const wob = el("filter", { id: "wobble", filterUnits: "userSpaceOnUse", x: -W, y: -H, width: 3 * W, height: 3 * H }, defs);
  el("feTurbulence", { type: "fractalNoise", baseFrequency: "0.018", numOctaves: 2, seed: 3, result: "n" }, wob);
  el("feDisplacementMap", { in: "SourceGraphic", in2: "n", scale: 5 }, wob);
  const rough = el("filter", { id: "rough", filterUnits: "userSpaceOnUse", x: -W, y: -H, width: 3 * W, height: 3 * H }, defs);
  el("feTurbulence", { type: "fractalNoise", baseFrequency: "0.6", numOctaves: 1, seed: 7, result: "n" }, rough);
  el("feDisplacementMap", { in: "SourceGraphic", in2: "n", scale: 3 }, rough);
  if (T.name === "architect") {
    // blueprint grid: minor every 36 px, major every 180 px (the site's 24/120 scaled up for 1080 px), double frame
    const minor = el("pattern", { id: "gmin", width: 36, height: 36, patternUnits: "userSpaceOnUse" }, defs);
    el("path", { d: "M36 0 H0 V36", fill: "none", stroke: "rgba(39,83,201,.07)", "stroke-width": 1.5 }, minor);
    const major = el("pattern", { id: "gmaj", width: 180, height: 180, patternUnits: "userSpaceOnUse" }, defs);
    el("path", { d: "M180 0 H0 V180", fill: "none", stroke: "rgba(39,83,201,.13)", "stroke-width": 2 }, major);
    el("rect", { width: W, height: H, fill: C.paper }, svg);
    el("rect", { width: W, height: H, fill: "url(#gmin)" }, svg);
    el("rect", { width: W, height: H, fill: "url(#gmaj)" }, svg);
    el("rect", { x: 20, y: 20, width: W - 40, height: H - 40, fill: "none", stroke: "rgba(36,33,30,.55)", "stroke-width": 3 }, svg);
    el("rect", { x: 30, y: 30, width: W - 60, height: H - 60, fill: "none", stroke: "rgba(36,33,30,.35)", "stroke-width": 1.5 }, svg);
    return svg;
  }
  const dots = el("pattern", { id: "dots", width: 40, height: 40, patternUnits: "userSpaceOnUse" }, defs);
  el("circle", { cx: 20, cy: 20, r: 2.2, fill: C.dot }, dots);
  el("rect", { width: W, height: H, fill: C.paper }, svg);
  el("rect", { width: W, height: H, fill: "url(#dots)" }, svg);
  return svg;
}

// header: volume tape, pattern title, beat chip
export function chrome(svg, opts) {
  if (T.name === "architect") return chromeArchitect(svg, opts);
  const { vol, title, beat, beatNo, beats } = opts;
  const g = el("g", {}, svg);
  washi(g, 64, 232, 380, vol, { size: 34 });
  const tt = text(g, 66, 392, title, { size: 120, font: F.letter, weight: 700, anchor: "start" });
  const tw = tt.getComputedTextLength(), maxW = 660; // long titles shrink so they clear the beat label
  if (tw > maxW) tt.setAttribute("font-size", Math.floor(120 * maxW / tw));
  el("path", { d: "M66 412 C 300 402, 520 418, 760 406", stroke: C.mustard, "stroke-width": 7, fill: "none", "stroke-linecap": "round", filter: "url(#wobble)" }, g);
  if (beat) {
    text(g, 1014, 300, `${beatNo}/${beats}`, { size: 34, font: F.head, color: C.soft, anchor: "end", weight: 700 });
    text(g, 1014, 352, beat, { size: 48, font: F.head, color: C.pen, anchor: "end", weight: 700 });
  }
  return g;
}

// architect header: tape, title with a leader line ending in a dot, and a drafting title block (top right)
// that carries the beat: book/vol., sheet n of N, and the beat name.
function chromeArchitect(svg, { vol, title, beat, beatNo, beats, block = {} }) {
  const g = el("g", {}, svg);
  const probe = text(g, 0, -200, vol, { size: 34 * 0.8, font: F.letter, anchor: "start" });
  const vw = Math.max(400, probe.getComputedTextLength() + 70); probe.remove(); // long volume names widen the tape
  washi(g, 64, 232, vw, vol, { size: 34, r: -1.5 });
  const tt = text(g, 66, 388, title, { size: 96, font: F.letter, weight: 400, anchor: "start" });
  const tw = tt.getComputedTextLength(), maxW = 600;
  if (tw > maxW) tt.setAttribute("font-size", Math.floor(96 * maxW / tw));
  const lw = Math.min(maxW, tw) + 30;
  el("path", { d: `M66 412 L ${66 + lw} 412`, stroke: C.mustard, "stroke-width": 6, fill: "none", "stroke-linecap": "round", filter: "url(#wobble)" }, g);
  el("circle", { cx: 66 + lw + 12, cy: 412, r: 9, fill: C.mustard }, g);
  if (beat) {
    const x = 714, y = 236, w = 310, rh = 52;
    const rows = [[block.top ?? "BOOK 1 · " + (block.vol ?? ""), null], [`SHEET ${beatNo} / ${beats}`, block.no ? `NOTE ${block.no}` : null], [beat, null]];
    el("rect", { x, y, width: w, height: rh * 3, fill: C.paper, stroke: C.ink, "stroke-width": 3 }, g);
    for (let i = 1; i < 3; i++) el("path", { d: `M${x} ${y + rh * i} H ${x + w}`, stroke: C.ink, "stroke-width": 1.5 }, g);
    el("path", { d: `M${x + w / 2 + 20} ${y + rh} V ${y + rh * 2}`, stroke: C.ink, "stroke-width": 1.5 }, g);
    text(g, x + 14, y + 36, rows[0][0], { size: 26, font: F.letter, anchor: "start", color: C.soft });
    text(g, x + 14, y + rh + 36, rows[1][0], { size: 26, font: F.letter, anchor: "start", color: C.soft });
    if (rows[1][1]) text(g, x + w - 14, y + rh + 36, rows[1][1], { size: 26, font: F.letter, anchor: "end", color: C.soft });
    el("rect", { x: x + 2, y: y + rh * 2 + 2, width: w - 4, height: rh - 4, fill: C.fill.orange }, g);
    text(g, x + w / 2, y + rh * 2 + 38, beat, { size: 36, font: F.head, weight: 700, color: C.ink });
  }
  return g;
}

// caption: words appear in a paper card; `hi` is the index of the word being spoken
export function caption(svg, words, hi = -1, { y = 1430, pop = 1 } = {}) {
  if (!words || !words.length) return;
  const sc = 0.88 + 0.12 * back(pop);
  const g = el("g", { transform: `translate(${W / 2} ${y}) scale(${sc}) translate(${-W / 2} ${-y})`, opacity: Math.min(1, pop * 2) }, svg);
  const size = 70, gap = 20;
  const probe = text(g, 0, -100, "x", { size, font: F.body, weight: 700, anchor: "start" });
  const widths = words.map((w) => { probe.firstChild.textContent = w; return probe.getComputedTextLength(); });
  probe.remove();
  const total = widths.reduce((a, b) => a + b, 0) + gap * (words.length - 1);
  const pad = 34, cw = total + pad * 2, ch = size * 1.7;
  el("rect", { x: W / 2 - cw / 2 + 6, y: y - ch / 2 + 8, width: cw, height: ch, rx: 18, fill: "rgba(60,50,30,.18)" }, g);
  el("rect", { x: W / 2 - cw / 2, y: y - ch / 2, width: cw, height: ch, rx: 18, fill: C.paper, stroke: C.ink, "stroke-width": 3, filter: "url(#wobble)" }, g);
  let x = W / 2 - total / 2;
  words.forEach((w, i) => {
    if (i === hi) el("rect", { x: x - 8, y: y - size * 0.55, width: widths[i] + 16, height: size * 1.05, rx: 12, fill: T.hi }, g);
    text(g, x, y + size * 0.33, w, { size, font: F.body, weight: 700, anchor: "start", color: i === hi ? C.ink : C.ink });
    x += widths[i] + gap;
  });
  return g;
}

// ---------- shared scene layouts ----------
// "you gain / you pay" cards. gain and pay: [[text, cueP], ...]; each card appears with its first item.
export function gainPay(g, p, { gain, pay }) {
  const card = (y, title, color, fill, items, mark) => {
    const t0 = items[0][1], o = seg(p, t0 - 0.06, t0 + 0.02);
    const cg = group(g, { x: 0, y: lerp(40, 0, easeOut(o)), o });
    box(cg, 80, y, 920, 340, null, { fill: "paper" });
    el("rect", { x: 80, y, width: 920, height: 86, rx: 16, fill, filter: "url(#wobble)" }, cg);
    text(cg, 120, y + 64, title, { size: 64, font: F.letter, weight: 700, anchor: "start" });
    items.forEach(([str, at], i) => {
      const io = seg(p, at, at + 0.08);
      text(cg, 130, y + 170 + i * 90, mark, { size: 62, font: F.body, weight: 700, color, anchor: "start", o: io });
      text(cg, 200, y + 166 + i * 90, str, { size: 50, font: F.body, anchor: "start", o: io });
    });
  };
  card(480, "you gain", C.green, C.fill.green, gain, "✓");
  card(880, "you pay", C.red, C.fill.pink, pay, "✗");
}

// closing card: big pattern name on a highlighter swipe, tagline, Jef's Notes stamp
export function closeTitle(g, p, { title, tagline, titleAt, taglineAt, size = 150, y = 1080 }) {
  const t = seg(p, titleAt, titleAt + 0.2);
  highlight(g, 120, y - 100, 840, 120, { draw: easeOut(t), color: C.fill.green });
  text(g, 540, y, title, { size, font: F.letter, weight: 700, o: t });
  text(g, 540, y + 85, tagline, { size: 58, font: F.head, weight: 700, color: C.pen, o: seg(p, taglineAt, taglineAt + 0.15) });
  const s = seg(p, taglineAt + 0.3, taglineAt + 0.5);
  if (s > 0) stamp(g, 820, y + 188, "Jef's Notes", { color: C.mustard, size: 60, r: -8, s: lerp(1.6, 1, back(s)), o: s });
}

// database cylinder; rows: [[label, fill, opacity], ...] drawn as lines inside
export function db(parent, x, y, w, h, label, { fill = "paper", stroke = C.ink, size = 40, o = 1, rows = [] } = {}) {
  const g = el("g", { opacity: o }, parent), ry = Math.min(26, w * 0.14);
  const f = C.fill[fill] ?? fill;
  el("path", { d: `M${x} ${y + ry} L${x} ${y + h - ry} A ${w / 2} ${ry} 0 0 0 ${x + w} ${y + h - ry} L${x + w} ${y + ry}`, fill: f, stroke, "stroke-width": 4, filter: "url(#wobble)" }, g);
  el("ellipse", { cx: x + w / 2, cy: y + ry, rx: w / 2, ry, fill: f, stroke, "stroke-width": 4, filter: "url(#wobble)" }, g);
  rows.forEach(([str, rf, ro = 1], i) => {
    const rgp = el("g", { opacity: ro }, g), yy = y + ry * 2 + 18 + i * 58;
    el("rect", { x: x + 18, y: yy, width: w - 36, height: 46, rx: 8, fill: C.fill[rf] ?? rf, stroke: C.soft, "stroke-width": 2 }, rgp);
    text(rgp, x + w / 2, yy + 33, str, { size: 30, font: F.head, weight: 700 });
  });
  if (label) text(g, x + w / 2, y + h + size * 1.1, label, { size, font: F.head, weight: 700, color: C.soft });
  return g;
}

// envelope centred on (x, y)
export function envelope(parent, x, y, { s = 1, r = 0, o = 1, fill = C.fill.y } = {}) {
  const g = group(parent, { x, y, s, r, o });
  el("rect", { x: -48, y: -32, width: 96, height: 64, rx: 6, fill, stroke: C.ink, "stroke-width": 3.5 }, g);
  el("path", { d: "M-48 -30 L0 6 L48 -30", fill: "none", stroke: C.ink, "stroke-width": 3.5, "stroke-linejoin": "round" }, g);
  return g;
}
