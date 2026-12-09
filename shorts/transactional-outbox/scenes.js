// Transactional Outbox short: six scenes. Each draw(g, p, c) paints its scene at local progress p (0..1)
// of its beat; c holds the cue points (same 0..1 scale) where the phrases in `cues` are spoken.
import { C, F, el, group, text, box, arrow, highlight, stamp, gainPay, closeTitle, db, envelope, seg, ease, easeOut, back, lerp, clamp } from "../_kit/kit.js";

export const meta = { vol: "VOL. 1 · DISTRIBUTED", title: "Transactional Outbox" };

// ---------------------------------------------------------------- 1 · hook
function parcel(g, x, y, s = 1) {
  const pg = group(g, { x, y, s });
  el("path", { d: "M-170 -60 L 170 -60 L 170 110 L -170 110 Z", fill: "rgba(138,113,88,.25)", stroke: "#8A7158", "stroke-width": 5, filter: "url(#wobble)" }, pg);
  el("path", { d: "M-170 -60 L -120 -110 L 220 -110 L 170 -60 M 170 110 L 220 60 L 220 -110", fill: "rgba(138,113,88,.15)", stroke: "#8A7158", "stroke-width": 5, "stroke-linejoin": "round", filter: "url(#wobble)" }, pg);
  el("rect", { x: -30, y: -60, width: 60, height: 170, fill: "rgba(217,163,58,.6)" }, pg);
  return pg;
}
function hook(g, p, c) {
  box(g, 130, 470, 820, 400, null, { fill: "paper" });
  text(g, 170, 540, "order #4127", { size: 56, font: F.letter, weight: 700, anchor: "start" });
  el("path", { d: "M170 560 H 910", stroke: C.dot, "stroke-width": 3 }, g);
  const rows = [
    ["order saved", c.saved, true], ["payment taken", c.paid, true],
    [p > c.wh ? "warehouse never told" : "warehouse notified…", c.wh, false],
  ];
  rows.forEach(([str, at, ok], i) => {
    const y = 640 + i * 90, o = seg(p, at - 0.04, at + 0.03);
    const bad = !ok && p > at;
    text(g, 180, y, ok ? "✓" : bad ? "✗" : "…", { size: 60, font: F.body, weight: 700, color: ok ? C.green : bad ? C.red : C.soft, anchor: "start", o: ok ? o : 1 });
    text(g, 250, y - 4, str, { size: 52, font: F.body, anchor: "start", color: bad ? C.red : C.ink, o: ok ? o : 1 });
  });
  const pc = seg(p, c.wh, c.wh + 0.1);
  parcel(g, 520, 1100, lerp(0.7, 1, easeOut(pc))).setAttribute("opacity", pc);
  const st = seg(p, c.ships, c.ships + 0.05);
  if (st > 0) stamp(g, 540, 1110, "NOT SHIPPED", { color: C.red, size: 80, r: -8, s: lerp(1.6, 1, back(st)), o: st });
}

// ---------------------------------------------------------------- 2 · problem
function problem(g, p, c) {
  box(g, 340, 470, 400, 110, "order service", { fill: "blue", size: 52 });
  db(g, 110, 700, 270, 240, "orders db", { fill: "blue", o: seg(p, c.db - 0.05, c.db) });
  box(g, 700, 730, 290, 120, "broker", { fill: "y", size: 52, o: seg(p, c.broker - 0.05, c.broker) });
  // ① the database write succeeds
  arrow(g, 420, 588, 260, 690, { color: C.green, draw: easeOut(seg(p, c.db, c.db + 0.06)), label: "① save ✓", lx: 270, ly: 625, lsize: 40 });
  // ② the publish never finishes: the service crashes halfway
  const pub = Math.min(0.55, easeOut(seg(p, c.broker, c.broker + 0.12)));
  if (pub > 0) {
    arrow(g, 640, 588, 845, 722, { color: C.red, dash: true, draw: pub });
    text(g, 640, 700, "② publish", { size: 40, font: F.head, weight: 700, color: C.red, o: seg(p, c.broker, c.broker + 0.05) });
  }
  const cr = seg(p, c.crash, c.crash + 0.04);
  if (cr > 0) {
    text(g, 770, 680, "✗", { size: 80 * lerp(1.6, 1, back(cr)), font: F.body, weight: 700, color: C.red, o: cr });
    text(g, 880, 660, "crash!", { size: 52, font: F.head, weight: 700, color: C.red, o: cr });
    const d = seg(p, c.crash + 0.05, c.crash + 0.12);
    box(g, 700, 900, 290, 86, "shipping", { fill: "paper", size: 40, o: 0.55 * d });
    box(g, 700, 1000, 290, 86, "email", { fill: "paper", size: 40, o: 0.55 * d });
    text(g, 845, 1130, "never hear about it", { size: 42, font: F.head, weight: 700, color: C.red, o: d });
  }
  const du = seg(p, c.dual, c.dual + 0.05);
  if (du > 0) stamp(g, 330, 1150, "dual-write problem", { color: C.red, size: 64, r: -5, s: lerp(1.6, 1, back(du)), o: du });
}

// ---------------------------------------------------------------- 3 · analogy
function clerk(g, x, y, { o = 1, step = 0 } = {}) {
  const cg = el("g", { opacity: o, stroke: C.ink, "stroke-width": 6, fill: "none", "stroke-linecap": "round" }, g);
  el("circle", { cx: x, cy: y - 170, r: 34, fill: C.paper }, cg);
  el("path", { d: `M${x - 38} ${y - 200} L ${x + 38} ${y - 200} L ${x + 30} ${y - 222} L ${x - 30} ${y - 222} Z`, fill: C.pen }, cg); // cap
  el("path", { d: `M${x} ${y - 136} L ${x} ${y - 50}`, stroke: C.pen, "stroke-width": 26 }, cg);
  const sw = Math.sin(step) * 26;
  el("path", { d: `M${x} ${y - 50} L ${x + sw} ${y} M${x} ${y - 50} L ${x - sw} ${y}` }, cg);
  el("path", { d: `M${x} ${y - 120} L ${x - 40 - sw / 2} ${y - 70} M${x} ${y - 120} L ${x + 40 + sw / 2} ${y - 70}` }, cg);
  return cg;
}
function analogy(g, p, c) {
  const desk = 1040, tx = 140, tw = 320;
  // desk + out-tray
  el("path", { d: `M80 ${desk} H 1000 M120 ${desk} V ${desk + 160} M960 ${desk} V ${desk + 160}`, stroke: "#8A7158", "stroke-width": 8, "stroke-linecap": "round", filter: "url(#wobble)" }, g);
  const to = seg(p, c.tray - 0.03, c.tray + 0.04);
  el("path", { d: `M${tx} ${desk - 110} L ${tx + 24} ${desk} L ${tx + tw - 24} ${desk} L ${tx + tw} ${desk - 110}`, fill: C.fill.blue, stroke: C.ink, "stroke-width": 5, "stroke-linejoin": "round", opacity: to, filter: "url(#wobble)" }, g);
  text(g, tx + tw / 2, desk + 60, "my out-tray", { size: 44, font: F.head, weight: 700, color: C.soft, o: to });

  // postbox on the right
  const pbx = 860;
  el("path", { d: `M${pbx - 70} ${desk} L ${pbx - 70} ${desk - 250} Q ${pbx} ${desk - 330} ${pbx + 70} ${desk - 250} L ${pbx + 70} ${desk} Z`, fill: C.fill.pink, stroke: C.red, "stroke-width": 5, filter: "url(#wobble)", opacity: seg(p, c.clerk - 0.05, c.clerk) }, g);
  el("rect", { x: pbx - 40, y: desk - 230, width: 80, height: 14, rx: 6, fill: C.ink, opacity: seg(p, c.clerk - 0.05, c.clerk) }, g);
  text(g, pbx, desk + 60, "post", { size: 44, font: F.head, weight: 700, color: C.soft, o: seg(p, c.clerk - 0.05, c.clerk) });

  // letter 1: written, dropped in the tray, collected and posted
  const drop = easeOut(seg(p, c.drop - 0.02, c.drop + 0.06)), post = ease(seg(p, c.posts - 0.04, c.posts + 0.06));
  if (p > c.drop - 0.06 && post < 1) {
    const x = lerp(lerp(300, 300, drop), pbx, post), y = lerp(lerp(620, desk - 50, drop), desk - 225, post);
    envelope(g, x, y, { s: lerp(1, 0.6, post), r: lerp(-8, 0, drop) });
    if (drop < 1) text(g, 300, 540, "write it, drop it in: one go", { size: 44, font: F.head, weight: 700, color: C.pen, o: seg(p, c.drop - 0.06, c.drop) });
  }
  // the clerk walks over, then is off sick
  const walk = ease(seg(p, c.clerk, c.posts - 0.04)), sick = seg(p, c.sick, c.sick + 0.04);
  clerk(g, lerp(1040, 580, walk), desk - 6, { o: seg(p, c.clerk - 0.03, c.clerk) * lerp(1, 0.3, sick), step: walk * 18 });
  if (post > 0.5 && sick <= 0) text(g, 580, 700, "posts everything", { size: 44, font: F.head, weight: 700, color: C.green, o: seg(post, 0.5, 1) });
  if (sick > 0) {
    text(g, 580, 700, "off sick", { size: 52, font: F.head, weight: 700, color: C.red, o: sick });
    text(g, 650, 760, "z z z", { size: 40, font: F.head, color: C.soft, o: sick });
    // new letters pile up safely in the tray
    [[230, -6], [310, 4], [390, -3]].forEach(([x, r], k) => {
      const d = easeOut(seg(p, c.sick + 0.02 + k * 0.05, c.sick + 0.08 + k * 0.05));
      if (d > 0) envelope(g, x, lerp(600, desk - 50 - k * 10, d), { r });
    });
    const w = seg(p, c.wait, c.wait + 0.06);
    text(g, tx + tw / 2, 820, "they just wait ✓", { size: 48, font: F.head, weight: 700, color: C.green, o: w });
  }
}

// ---------------------------------------------------------------- 4 · how it works
function how(g, p, c) {
  box(g, 80, 470, 380, 100, "order service", { fill: "blue", size: 48 });
  const one = seg(p, c.one - 0.03, c.one + 0.04);
  box(g, 60, 610, 960, 400, null, { fill: "none", dash: true, o: one });
  text(g, 90, 660, "ONE transaction", { size: 48, font: F.letter, weight: 700, anchor: "start", color: C.pen, o: one });
  text(g, 990, 660, "BEGIN · insert both · COMMIT", { size: 34, font: F.head, weight: 700, anchor: "end", color: C.soft, o: one });
  arrow(g, 400, 578, 400, 700, { draw: easeOut(seg(p, c.order - 0.05, c.order)) });

  const ro = seg(p, c.order, c.order + 0.04), eo = seg(p, c.event, c.event + 0.04);
  const sent = p > c.sent;
  db(g, 110, 690, 320, 250, null, { fill: "blue", o: one, rows: [["order #4127", "green", ro]] });
  db(g, 650, 690, 320, 250, null, { fill: "y", o: one, rows: [[sent ? "OrderPlaced ✓ sent" : "OrderPlaced", sent ? "green" : "paper", eo]] });
  text(g, 270, 985, "orders", { size: 40, font: F.head, weight: 700, color: C.soft, o: one });
  text(g, 810, 985, "outbox", { size: 40, font: F.head, weight: 700, color: C.soft, o: one });
  const both = seg(p, c.both, c.both + 0.04);
  if (both > 0) stamp(g, 500, 1006, "both, or neither", { color: C.green, size: 42, r: -6, s: lerp(1.5, 1, back(both)), o: both });

  // relay + broker
  const rl = seg(p, c.relay - 0.03, c.relay + 0.03);
  const crashed = p > c.crash && p < c.again;
  box(g, 650, 1080, 320, 96, crashed ? "relay ✗" : "relay", { fill: crashed ? "pink" : "y", stroke: crashed ? C.red : C.ink, size: 46, o: rl });
  arrow(g, 810, 1004, 810, 1074, { draw: easeOut(seg(p, c.relay, c.relay + 0.05)), label: "reads new rows", lx: 690, ly: 1046, lsize: 32 });
  box(g, 110, 1080, 320, 96, "broker", { fill: "green", stroke: C.green, size: 46, o: seg(p, c.pub - 0.04, c.pub) });
  const pub = easeOut(seg(p, c.pub, c.pub + 0.05)), again = easeOut(seg(p, c.again, c.again + 0.05));
  if (pub > 0) arrow(g, 642, 1128, 438, 1128, { color: C.green, draw: crashed ? 0 : Math.max(again, p < c.crash ? pub : 0), label: p > c.again ? "sends again" : "publish", lsize: 34 });
  const al = seg(p, c.again, c.again + 0.04);
  if (al > 0) text(g, 540, 1250, "at least once → consumers dedupe", { size: 44, font: F.head, weight: 700, color: C.pen, o: al });
}

// ---------------------------------------------------------------- 5 · trade-off
function tradeoff(g, p, c) {
  gainPay(g, p, {
    gain: [["no lost or ghost events", c.lost], ["safe even if the broker is down", c.down]],
    pay: [["an extra table + relay to run", c.extra], ["consumers must ignore duplicates", c.dup]],
  });
}

// ---------------------------------------------------------------- 6 · close
function close(g, p, c) {
  const y = 700, steps = [[150, "order\n+ event"], [400, "outbox"], [650, "relay"], [900, "broker"]];
  steps.forEach(([x, label], i) => {
    const s = back(seg(p, i * 0.06, i * 0.06 + 0.12));
    if (s <= 0) return;
    const cg = group(g, { x, y, s });
    el("rect", { x: -100, y: -60, width: 200, height: 120, rx: 16, fill: i === 3 ? C.fill.green : i === 0 ? C.fill.blue : C.fill.y, stroke: i === 3 ? C.green : C.ink, "stroke-width": 4, filter: "url(#wobble)" }, cg);
    text(cg, 0, label.includes("\n") ? -8 : 14, label, { size: 38, font: F.body, weight: 700, lh: 1 });
    if (i < 3) arrow(g, x + 106, y, steps[i + 1][0] - 106, y, { color: C.green, draw: easeOut(seg(p, i * 0.06 + 0.06, i * 0.06 + 0.16)), sw: 4 });
  });
  text(g, 540, 840, "one local write · a relay does the rest", { size: 42, font: F.head, weight: 700, color: C.soft, o: seg(p, 0.2, 0.35) });
  closeTitle(g, p, { title: "Transactional Outbox", tagline: "never write to two places at once", titleAt: c.title, taglineAt: c.tag, size: 116 });
}

export const scenes = [
  { id: "hook", beat: "the hook", draw: hook, cues: { saved: "order is saved", paid: "payment taken", wh: "warehouse", ships: "nothing ships" } },
  { id: "problem", beat: "the problem", draw: problem, cues: { db: "the database", broker: "then the message", crash: "crashed", dual: "dual-write" } },
  { id: "analogy", beat: "the analogy", draw: analogy, cues: { tray: "office out-tray", drop: "drop each", clerk: "A clerk", posts: "posts everything", sick: "Clerk off sick", wait: "letters just wait" } },
  { id: "how", beat: "how it works", draw: how, cues: { one: "In one database", order: "save the order", event: "an event row", both: "Both happen", relay: "A relay", pub: "publishes them", sent: "marks them sent", crash: "If it crashes", again: "sends again" } },
  { id: "tradeoff", beat: "the trade-off", draw: tradeoff, cues: { lost: "No lost", down: "even if", extra: "An extra table", dup: "consumers must" } },
  { id: "close", beat: "remember it", draw: close, cues: { title: "Transactional", tag: "Never write" } },
];

// storyboard: which moment of each scene to show, and a sample caption with one word highlighted
export const storyboard = [
  { p: 1, cap: ["so", "nothing", "ships."], hi: 2 },
  { p: 1, cap: ["dual-write", "problem."], hi: 0 },
  { p: 1, cap: ["letters", "just", "wait."], hi: 2 },
  { p: 1, cap: ["sends", "again."], hi: 0 },
  { p: 1, cap: ["ignore", "duplicates."], hi: 1 },
  { p: 1, cap: ["two", "places", "at", "once."], hi: 3 },
];
