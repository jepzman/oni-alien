// One-way vs Two-way Doors: the second Solution Architect short (architect theme).
// Shape: a quick quiz. Hook with the decision queue, the test (how hard is it to undo?) on the airport doors, three
// questions each answered with the reason, after a silent
// countdown ("||" in the script is a held pause), then the score and a one-line rule.
import { C, F, T, el, group, text, box, arrow, highlight, washi, stamp, seg, ease, easeOut, back, lerp, clamp } from "../_kit/kit.js";

export const meta = {
  theme: "architect", vol: "ARCHITECT · VOL. 2 · DECISIONS", title: "One-way Doors",
  block: { vol: "VOL. 2", no: "07" },
};

// ---------- local helpers ----------
// a door in its frame; x, y = top-left of the frame. open 0..1 swings the panel on its left hinge.
function door(g, x, y, w, h, { open = 0, color = C.ink, fill = C.paper, o = 1, sign, signColor = C.red, knob = true } = {}) {
  const dg = el("g", { opacity: o }, g);
  el("rect", { x: x - 12, y: y - 12, width: w + 24, height: h + 12, fill: C.fill.blue, stroke: color, "stroke-width": 5, filter: "url(#wobble)" }, dg);
  el("rect", { x, y, width: w, height: h, fill: "rgba(36,33,30,.55)" }, dg); // the dark beyond
  const pw = w * (1 - 0.72 * ease(open)), skew = 18 * ease(open);
  el("path", { d: `M${x} ${y} L ${x + pw} ${y + skew} L ${x + pw} ${y + h - skew} L ${x} ${y + h} Z`, fill, stroke: color, "stroke-width": 5, "stroke-linejoin": "round", filter: "url(#wobble)" }, dg);
  if (pw > 40) el("rect", { x: x + pw * 0.18, y: y + h * 0.12, width: pw * 0.64, height: h * 0.3, rx: 6, fill: "none", stroke: color, "stroke-width": 3, opacity: 0.6 }, dg);
  if (knob) el("circle", { cx: x + pw - 26 * (1 - open * 0.7), cy: y + h * 0.55, r: 9, fill: color }, dg);
  if (sign) {
    const sw = sign.length * 17 + 40;
    el("rect", { x: x + w / 2 - sw / 2, y: y - 76, width: sw, height: 50, rx: 8, fill: signColor, stroke: C.ink, "stroke-width": 3, transform: `rotate(-3 ${x + w / 2} ${y - 50})` }, dg);
    text(dg, x + w / 2, y - 40, sign, { size: 30, font: F.letter, color: "#fff" });
  }
  return dg;
}
// countdown ring 3-2-1; t 0..1 over the held pause
function countdown(g, x, y, t) {
  if (t <= 0 || t >= 1) return;
  const r = 66, a0 = -Math.PI / 2, a1 = a0 + Math.PI * 2 * (1 - t);
  el("circle", { cx: x, cy: y, r, fill: C.paper, stroke: "rgba(36,33,30,.15)", "stroke-width": 12 }, g);
  const large = a1 - a0 > Math.PI ? 1 : 0;
  if (t < 0.999) el("path", { d: `M${x} ${y - r} A ${r} ${r} 0 ${large} 1 ${x + r * Math.cos(a1)} ${y + r * Math.sin(a1)}`, fill: "none", stroke: C.mustard, "stroke-width": 12, "stroke-linecap": "round" }, g);
  const n = 3 - Math.floor(t * 3), k = (t * 3) % 1;
  text(g, x, y + 34, String(n), { size: 96, font: F.letter, color: C.ink, o: 1 - k * 0.4 });
}
// question card with a numbered tab
function question(g, n, label, o = 1) {
  const qg = group(g, { o, y: lerp(-30, 0, easeOut(o)) });
  box(qg, 70, 460, 940, 150, null, { fill: "paper" });
  el("circle", { cx: 70, cy: 470, r: 44, fill: C.mustard, stroke: C.ink, "stroke-width": 4 }, qg);
  text(qg, 70, 492, `Q${n}`, { size: 50, font: F.letter, color: "#fff" });
  text(qg, 540, 560, label, { size: 52, font: F.body, weight: 700 });
}
// the two answer doors under every question; pick: "two" | "one" | null; pp 0..1 reveal
function answerDoors(g, pick, pp, { lockTwo = 0 } = {}) {
  const dimTwo = pick === "one" ? lerp(1, 0.3, pp) : 1, dimOne = pick === "two" ? lerp(1, 0.3, pp) : 1;
  door(g, 170, 720, 220, 320, { open: pick === "two" ? pp : 0, color: lockTwo > 0.5 ? C.red : C.green, o: dimTwo,
    sign: lockTwo > 0 ? "no re-entry" : null });
  text(g, 280, 1110, lockTwo > 0.5 ? "was two-way" : "two-way", { size: 54, font: F.letter, color: lockTwo > 0.5 ? C.red : C.green, o: dimTwo });
  text(g, 280, 1156, lockTwo > 0.5 ? "hard to undo now" : "easy to undo", { size: 34, font: F.head, weight: 700, color: C.soft, o: dimTwo });
  door(g, 690, 720, 220, 320, { open: pick === "one" ? pp : 0, color: C.red, o: dimOne, sign: "no re-entry" });
  text(g, 800, 1110, "one-way", { size: 54, font: F.letter, color: C.red, o: dimOne });
  text(g, 800, 1156, "hard to undo", { size: 34, font: F.head, weight: 700, color: C.soft, o: dimOne });
}
function lines(g, p, items, y0 = 1215) {
  items.forEach(([t, at, color], i) => {
    const o = seg(p, at - 0.02, at + 0.05);
    if (o > 0) text(g, 540, y0 + i * 56, t, { size: 44, font: F.body, weight: 700, color: color ?? C.ink, o });
  });
}

// ---------------------------------------------------------------- 1 · hook: the queue
function hook(g, p, c) {
  const qz = seg(p, 0, 0.06);
  stamp(g, 300, 520, "QUICK QUIZ", { color: C.mustard, size: 66, r: -6, s: lerp(1.6, 1, back(qz)), o: qz });
  const dr = seg(p, c.door - 0.02, c.door + 0.06);
  door(g, 640, 470, 80, 110, { o: dr, color: C.red, knob: true });
  door(g, 800, 470, 80, 110, { o: seg(p, c.two - 0.02, c.two + 0.06), color: C.green });
  text(g, 680, 620, "one-way", { size: 28, font: F.head, weight: 700, color: C.red, o: dr });
  text(g, 840, 620, "two-way", { size: 28, font: F.head, weight: 700, color: C.green, o: seg(p, c.two - 0.02, c.two + 0.06) });
  // the queue: 31 cards piling into one meeting
  const qq = seg(p, c.stuck - 0.08, c.stuck + 0.1);
  const n = Math.round(31 * qq);
  for (let i = 0; i < n; i++) {
    const col = i % 8, row = Math.floor(i / 8);
    el("rect", { x: 80 + col * 52, y: 700 + row * 64, width: 44, height: 54, rx: 5, fill: i === 30 ? C.fill.pink : C.paper, stroke: i === 30 ? C.red : C.soft, "stroke-width": 3 }, g);
  }
  if (qq > 0) {
    text(g, 290, 990, `${n} decisions waiting`, { size: 40, font: F.head, weight: 700, color: C.soft });
    arrow(g, 520, 820, 640, 820, { draw: easeOut(qq) });
    box(g, 650, 740, 360, 160, "Thursday meeting", { fill: "y", size: 44, sub: "8 decisions a week", subsize: 32, o: qq });
  }
  const bn = seg(p, c.ben - 0.02, c.ben + 0.06);
  if (bn > 0) {
    const bg = group(g, { o: bn, y: lerp(40, 0, easeOut(bn)) });
    box(bg, 120, 1040, 560, 120, null, { fill: "paper", stroke: C.pen });
    text(bg, 150, 1092, "a cache timeout", { size: 40, font: F.body, weight: 700, anchor: "start" });
    text(bg, 150, 1138, "60 s → 120 s?  (one number)", { size: 34, font: F.head, weight: 700, color: C.soft, anchor: "start" });
    // nine days ticking off
    const d = seg(p, c.nine - 0.06, c.nine + 0.04);
    for (let i = 0; i < 9; i++) {
      const x = 730 + (i % 3) * 82, y = 990 + Math.floor(i / 3) * 80;
      box(bg, x, y, 70, 70, null, { fill: "paper", sw: 3, r: 6 });
      if (d * 9 > i) el("path", { d: `M${x + 14} ${y + 14} L ${x + 56} ${y + 56} M${x + 56} ${y + 14} L ${x + 14} ${y + 56}`, stroke: C.red, "stroke-width": 5, "stroke-linecap": "round" }, bg);
    }
    if (d >= 1) text(bg, 842, 1300, "9 days", { size: 46, font: F.letter, color: C.red });
  }
}

// ---------------------------------------------------------------- 2 · the airport doors
function doors(g, p, c) {
  // the test, stated once; every answer applies it
  const ts = seg(p, 0, 0.08);
  highlight(g, 70, 462, 940 * easeOut(ts) + 1, 64, { color: C.fill.y });
  text(g, 540, 510, "if you're wrong, how hard is it to undo?", { size: 46, font: F.letter, o: ts });
  const sh = seg(p, c.shop - 0.03, c.shop + 0.05);
  const swing = sh > 0 ? 0.5 + 0.5 * Math.sin(p * 18) : 0;
  door(g, 150, 680, 250, 360, { open: swing * sh, color: C.green, o: Math.max(0.25, sh) });
  el("rect", { x: 175, y: 590, width: 200, height: 54, rx: 8, fill: C.fill.green, stroke: C.green, "stroke-width": 3, opacity: Math.max(0.25, sh) }, g);
  text(g, 275, 630, "SHOP", { size: 38, font: F.letter, color: C.ink, o: Math.max(0.25, sh) });
  const io = seg(p, c.walk - 0.02, c.walk + 0.06);
  if (io > 0) {
    arrow(g, 100, 1090, 300, 1090, { color: C.green, draw: io, sw: 5 });
    arrow(g, 450, 1130, 250, 1130, { color: C.green, draw: io, sw: 5 });
  }
  text(g, 275, 1210, "easy to undo", { size: 50, font: F.letter, color: C.green, o: seg(p, c.easy - 0.02, c.easy + 0.05) });
  text(g, 275, 1262, "= two-way", { size: 40, font: F.head, weight: 700, color: C.green, o: io });
  const pp = seg(p, c.passport - 0.03, c.passport + 0.05), nr = seg(p, c.nore - 0.01, c.nore + 0.04);
  door(g, 640, 680, 250, 360, { o: Math.max(0.25, pp), color: C.red, sign: nr > 0 ? "NO RE-ENTRY" : null });
  if (nr <= 0) text(g, 765, 630, "PASSPORT EXIT", { size: 34, font: F.letter, color: C.ink, o: Math.max(0.25, pp) });
  if (pp > 0) arrow(g, 590, 1100, 860, 1100, { color: C.red, draw: pp, sw: 5 });
  text(g, 765, 1210, "hard to undo", { size: 50, font: F.letter, color: C.red, o: nr });
  text(g, 765, 1262, "= one-way: stop, check", { size: 40, font: F.head, weight: 700, color: C.red, o: seg(p, c.stop - 0.02, c.stop + 0.05) });
}

// ---------------------------------------------------------------- 3-5 · the three questions
function q1(g, p, c) {
  question(g, 1, "cache timeout: 60 s or 120 s?", seg(p, 0, 0.06));
  const pp = seg(p, c.ans - 0.01, c.ans + 0.08);
  answerDoors(g, pp > 0 ? "two" : null, pp);
  countdown(g, 540, 880, seg(p, c.last + 0.07, c.ans - 0.01));
  if (pp > 0) stamp(g, 540, 960, "TWO-WAY", { color: C.green, size: 46, r: -8, s: lerp(1.6, 1, back(pp)), o: pp });
  lines(g, p, [["why? one line of config", c.why], ["wrong? change it back tomorrow", c.undo, C.green]]);
}
function q2(g, p, c) {
  question(g, 2, "a two-year payment contract?", seg(p, 0, 0.06));
  const pp = seg(p, c.ans - 0.01, c.ans + 0.08);
  answerDoors(g, pp > 0 ? "one" : null, pp);
  countdown(g, 540, 880, seg(p, c.last + 0.1, c.ans - 0.01));
  if (pp > 0) stamp(g, 540, 960, "ONE-WAY", { color: C.red, size: 46, r: 8, s: lerp(1.6, 1, back(pp)), o: pp });
  lines(g, p, [["why? wrong = stuck paying for 2 years", c.why, C.red], ["so: slow down, bring the right people", c.slow, C.pen]]);
}
function q3(g, p, c) {
  question(g, 3, "a new event schema?", seg(p, 0, 0.06));
  const tw = seg(p, c.ans - 0.01, c.ans + 0.06), rd = seg(p, c.reads - 0.02, c.reads + 0.06),
    br = seg(p, c.breaks - 0.02, c.breaks + 0.05), lk = seg(p, c.now - 0.01, c.now + 0.05);
  answerDoors(g, tw > 0 ? "two" : null, tw * (1 - lk), { lockTwo: lk });
  countdown(g, 540, 880, seg(p, c.last + 0.12, c.ans - 0.01));
  if (tw > 0 && lk <= 0) stamp(g, 540, 960, "TWO-WAY…", { color: C.green, size: 46, r: -8, s: lerp(1.5, 1, back(tw)), o: tw });
  if (tw > 0 && rd <= 0) text(g, 540, 1240, "why? only your team uses it", { size: 44, font: F.body, weight: 700, o: seg(p, c.only - 0.02, c.only + 0.05) });
  if (rd > 0) {
    // another team starts reading the schema
    box(g, 640, 1190, 340, 96, "another team", { fill: "blue", size: 40, o: rd });
    arrow(g, 636, 1220, 410, 1000, { color: C.pen, draw: easeOut(rd), sw: 5, bend: -30, label: "reads it", lx: 560, ly: 1100, lsize: 34 });
    if (br > 0) text(g, 70, 1250, "a change breaks them ✗", { size: 42, font: F.body, weight: 700, color: C.red, anchor: "start", o: br });
  }
  if (lk > 0) stamp(g, 540, 960, "NOW ONE-WAY", { color: C.red, size: 42, r: 8, s: lerp(1.6, 1, back(lk)), o: lk });
}

// ---------------------------------------------------------------- 6 · the score and the rule
function close(g, p, c) {
  washi(g, 70, 452, 260, "THE SCORE", { size: 34, r: -2 });
  const s1 = seg(p, c.sorted - 0.02, c.sorted + 0.08), s2 = seg(p, c.tw - 0.02, c.tw + 0.1);
  text(g, 1010, 495, "sorted in 1 hour", { size: 38, font: F.head, weight: 700, color: C.soft, anchor: "end", o: s1 });
  // 31 squares: 24 go green (two-way), 7 red (one-way)
  for (let i = 0; i < 31; i++) {
    const col = i % 11, row = Math.floor(i / 11), x = 80 + col * 84, y = 560 + row * 84;
    const green = i < 24, on = s2 * 31 > i;
    el("rect", { x, y, width: 70, height: 70, rx: 8, opacity: s1, fill: on ? (green ? C.fill.green : C.fill.pink) : C.paper,
      stroke: on ? (green ? C.green : C.red) : C.soft, "stroke-width": 3 }, g);
  }
  if (s2 > 0.5) {
    text(g, 80, 850, "24 two-way: back to the teams", { size: 42, font: F.body, weight: 700, color: C.green, anchor: "start", o: seg(s2, 0.5, 0.8) });
    text(g, 80, 906, "7 one-way: the meeting", { size: 42, font: F.body, weight: 700, color: C.red, anchor: "start", o: seg(s2, 0.7, 1) });
  }
  const r = seg(p, c.undo - 0.02, c.undo + 0.06);
  if (r > 0) {
    text(g, 540, 1010, "can you undo it before lunch?", { size: 54, font: F.letter, o: r });
    // a calendar invite, crossed out
    const ig = group(g, { o: seg(p, c.book - 0.03, c.book + 0.04), x: 0, y: 0 });
    box(ig, 250, 1060, 580, 130, null, { fill: "y" });
    text(ig, 280, 1112, "📅 Meeting: cache timeout", { size: 40, font: F.body, weight: 700, anchor: "start" });
    text(ig, 280, 1160, "Thu 14:00 · 8 people · 1 h", { size: 32, font: F.head, weight: 700, color: C.soft, anchor: "start" });
    const x = seg(p, c.book + 0.02, c.book + 0.1);
    if (x > 0) {
      el("path", { d: `M240 1180 L ${lerp(240, 840, x)} ${lerp(1180, 1070, x)}`, stroke: C.red, "stroke-width": 10, "stroke-linecap": "round" }, g);
      text(g, 540, 1260, "don't book a meeting.", { size: 66, font: F.letter, color: C.red, o: x });
    }
  }
  const s = seg(p, lerp(c.book, 1, 0.6), 1); // p stops at the last word: land by p = 1
  if (s > 0) stamp(g, 870, 1340, "Jef's Notes", { color: C.mustard, size: 42, r: 8, s: lerp(1.6, 1, back(s)), o: s });
}

export const scenes = [
  { id: "hook", beat: "quick quiz", draw: hook, cues: { door: "one-way door", two: "two-way door", stuck: "sat in one meeting", ben: "One engineer waited", nine: "nine days" } },
  { id: "doors", beat: "the doors", draw: doors, cues: { shop: "A shop door", easy: "easy", walk: "walk back out", passport: "The passport", nore: "no re-entry", stop: "Stop, and check" } },
  { id: "q1", beat: "question 1", draw: q1, cues: { last: "a hundred and twenty", ans: "Two-way. Why", why: "one line of config", undo: "change it back" } },
  { id: "q2", beat: "question 2", draw: q2, cues: { last: "payment contract", ans: "One-way. Why", why: "stuck paying", slow: "So slow down" } },
  { id: "q3", beat: "question 3", draw: q3, cues: { last: "event schema", ans: "Two-way, while", only: "only your team", reads: "another team", breaks: "every change", now: "Now it's one-way" } },
  { id: "close", beat: "the score", draw: close, cues: { sorted: "Sorting all", tw: "Twenty-four", undo: "if you can undo", book: "don't book" } },
];

export const storyboard = [
  { p: 1, cap: ["to", "change", "one", "number."], hi: 3 },
  { p: 1, cap: ["Stop,", "and", "check."], hi: 2 },
  { p: 1, cap: ["back", "tomorrow."], hi: 1 },
  { p: 1, cap: ["the", "right", "people."], hi: 2 },
  { p: 1, cap: ["it's", "one-way."], hi: 1 },
  { p: 1, cap: ["book", "a", "meeting."], hi: 2 },
];
