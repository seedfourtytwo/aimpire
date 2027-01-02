// How a people's inventions grew out of each other: a tree with time from left to right. Every branch is a real line of changes, read from the
// simulator. Gold marks what you had a hand in.
import { picture } from './things.js';
import { DOING } from './icons.js';
import { grow, yours } from './tree.js';
import * as sheets from './sheets.js';
import * as words from './words.js';

const ROW = 62, LEFT = 10, TOP = 26, END = 64, LEAP = 0.3; // pixels; the last is how much more than anything before makes a step one to remember
const sum = o => o.gave[0] + o.gave[1] + o.gave[2];
const el = (tag, cls, ...inside) => { const e = document.createElement(tag); if (cls) e.className = cls; e.append(...inside); return e; };
const svg = (tag, at) => { const e = document.createElementNS('http://www.w3.org/2000/svg', tag); for (const [k, v] of Object.entries(at)) e.setAttribute(k, v); return e; };

/** The sheet for one people. */
export function ideas(sim, which, t, today) {
  const lines = [...words.DOINGS.keys()].map(d => ({ d, b: sim.best(which, t, d) })).filter(o => o.b.thing).map(({ d, b }) => ({ d, work: b.number, thing: b.thing, line: sim.line(which, b.number).reverse() })).filter(o => o.line.length), them = words.tribe(t);
  if (!lines.length) return sheets.open(`The ideas of ${them}`, [el('p', 'soft', 'They have not come up with anything that helps them yet.')]);
  const { order, nodes } = grow(lines), wide = Math.max(200, Math.min(560, document.documentElement.clientWidth - 60) - END - 8), tall = TOP + order.length * ROW, last = Math.max(1, today + 1), X = day => LEFT + day / last * (wide - LEFT - 6), Y = y => TOP + (y + 0.5) * ROW;
  const art = svg('svg', { width: wide, height: tall, viewBox: `0 0 ${wide} ${tall}`, 'aria-hidden': 'true' }), { year } = sim.sky(which), began = sim.day(which) - today, years = [];
  // The cold part of each year is shaded, so you see which ideas came through it.
  for (let d = -year; d < last + year; d++) { const at = ((d + began) % year + year) % year; if (at === Math.round(year * 0.75 - year / 24)) { const a = Math.max(0, d), b = Math.min(last, d + year / 4); if (b > a) { art.append(svg('rect', { x: X(a), y: TOP - 4, width: X(b) - X(a), height: tall, fill: '#dfeaf2' })); years.push((a + b) / 2); } } }
  years.forEach((d, i) => { const s = svg('text', { x: Math.min(X(d), wide - 26), y: 15, 'text-anchor': 'middle', 'font-size': 13, fill: '#5d747a' }); s.textContent = X(year) - X(0) > 62 ? `winter ${i + 1}` : i + 1; art.append(s); });
  const colour = words.COLOURS[t];
  for (const n of nodes) {
    const x = X(n.o.day), y = Y(n.y); if (n.up) { const ux = X(n.up.o.day), uy = Y(n.up.y); art.append(svg('path', { d: Math.abs(uy - y) < 0.5 ? `M${ux} ${uy}H${x}` : `M${ux} ${uy}C${ux + 10} ${uy} ${ux + 2} ${y} ${Math.max(ux + 12, Math.min(x, ux + 16))} ${y}H${x}`, fill: 'none', stroke: n.gold || n.up.gold ? '#d9a21b' : colour, 'stroke-width': 2.5, 'stroke-linecap': 'round', opacity: 0.8 })); }
    for (const e of n.ends) art.append(svg('path', { d: `M${x} ${y}C${x + 12} ${y} ${x + 4} ${Y(e)} ${x + 18} ${Y(e)}H${wide}`, fill: 'none', stroke: n.gold ? '#d9a21b' : colour, 'stroke-width': 2.5, opacity: 0.35 }));
  }
  // One thing shaped with another: a dashed line between the two branches, at the day it happened.
  const known = new Map(nodes.map(n => [n.o.work, n])); let shaped = 0;
  for (const n of nodes) { if (!(n.o.tool > 0)) continue; const from = known.get([n.o.tool, ...sim.line(which, n.o.tool).map(o => o.work)].find(w => known.has(w))); if (!from) continue; shaped++; const x = X(n.o.day), a = Y(from.y), b = Y(n.y); if (Math.abs(a - b) > 6) art.append(svg('path', { d: `M${x} ${a}V${b + (a < b ? -7 : 7)}`, stroke: '#3d5a61', 'stroke-width': 1.6, 'stroke-dasharray': '2 4', 'stroke-linecap': 'round' })); art.append(svg('path', { d: `M${x} ${b - 7}l6 7l-6 7l-6 -7z`, fill: '#3d5a61', stroke: '#fff', 'stroke-width': 1.5 })); }
  for (const n of nodes) { const big = !n.up || n.kids.length + n.ends.length > 1 || sum(n.o) > sum(n.up.o) + LEAP, mine = yours(n.o); if (big || mine) art.append(svg('circle', { cx: X(n.o.day), cy: Y(n.y), r: mine ? 6 : big ? 4.5 : 3, fill: mine ? '#f2b92e' : colour, stroke: '#fff', 'stroke-width': 1.5 })); }
  const leaves = el('div', 'leaves', ...order.map(r => {
    const { d, work, thing, line } = lines[r], who = words.inventor(line, d), c = el('canvas', 'pic'), b = el('button', '', c), i = el('span', 'ico'); c.width = c.height = 110; picture(c, thing); i.innerHTML = DOING[d]; b.append(i);
    b.append(el('span', 'name', words.owned(who, d).replace('your', 'Your'))); b.setAttribute('aria-label', `${words.owned(who, d)}, ${line.length} step${line.length > 1 ? 's' : ''}: see where it came from`); b.onclick = () => sheets.family(sim, which, work, today, d, () => ideas(sim, which, t, today)); return b;
  }));
  const roots = new Set(lines.map(l => l.line[0].work)).size, makers = new Set(nodes.map(n => n.o.maker)).size, tree = el('div', 'tree', art, leaves); tree.style.height = `${tall}px`; leaves.style.top = `${TOP}px`;
  sheets.open(`The ideas of ${them}`, [el('p', '', `${nodes.length} step${nodes.length > 1 ? 's' : ''} by ${makers} ${makers > 1 ? 'people' : 'person'}, from ${roots} first idea${roots > 1 ? 's' : ''}. Each branch is something they use today, named after whoever made it work. ${shaped ? 'A dark diamond is where they shaped it with another thing of theirs. ' : ''}${nodes.some(n => yours(n.o)) ? 'Gold is where you had a hand in it. ' : ''}Tap one to see its story.`), tree]);
}
