// Finds what nobody foresaw: stuffs that lie nowhere on any land until somebody mixes or bakes them, and things that do far more than what came before.
// It only reads and compares. No model is asked here, and nobody has to say what counts as new.
import * as words from './words.js';
import { baked, far, same } from './drawn.js';

/** What the numbers of `traits` in world.js mean. */
export const TRAITS = ['weight', 'strength', 'strength when wet', 'hardness', 'grip', 'leaks', 'burns', 'food', 'harm', 'bend'];
const APART = 0.3; // how far a mix must be from everything that lies around to be new; 2 would be nothing in common
const LEAP = 0.45, LONG = 5; // how much more a thing must give than all before it, and after how many steps it is an invention and no lucky grab

const much = g => g[0] + g[1] + g[2];
export const sources = k => words.STUFFS.filter((_, n) => k.from >> n & 1);

/** How far a stuff is from the nearest one that lies around. Fire makes a new one too. */
export const strange = (k, natural) => Math.min(...natural.map(n => far(k.of, n.of))) + (baked(k) ? 0.35 : 0);

/** What it can do that none of its parts could, or at least not as well: facts to be told, strongest first. */
export function gains(k, traits, of) {
  const parts = of.filter((_, n) => k.from >> n & 1); if (!parts.length || !traits) return []; const top = i => Math.max(...parts.map(p => p[i])), out = [];
  const more = (i, least, text) => { if (traits[i] > top(i) * 1.15 + least) out.push([traits[i] / (top(i) + least), text]); };
  more(3, 0.4, 'harder than anything in it'); more(1, 0.4, 'stronger than anything in it'); more(2, 0.4, 'stronger in water than anything in it'); more(4, 0.3, 'sticks better than anything in it'); more(6, 0.15, 'burns better than anything in it'); more(7, 0.15, 'feeds better than anything in it');
  if (!traits[5] && parts.every(p => p[5])) out.push([2, 'holds water, which nothing in it does']);
  return out.sort((a, b) => b[0] - a[0]).map(o => o[1]);
}

/** Everything new on a land, the strangest first. `kind: 'stuff'` is a mix and where it was first made, `kind: 'thing'` an invention. `folk` is who lives. */
export function novel(sim, which, folk) {
  const natural = sim.stuffs().map(t => t.kinds[0]), of = sim.traits(which), stuffs = [], things = [], works = new Map();
  for (const t of sim.homes(which).keys()) for (const d of words.DOINGS.keys()) { const b = sim.best(which, t, d); if (b.thing) works.set(b.number, { work: b.number, thing: b.thing, tribe: t, doing: d, best: true }); }
  for (const p of folk) { const w = sim.uses(which, p.id); if (w?.work && !works.has(w.work)) { const thing = sim.work(which, w.work); if (thing) works.set(w.work, { work: w.work, thing, tribe: p.tribe, doing: sim.why(which, p.id)?.doing ?? 0 }); } }
  for (const w of works.values()) {
    const cells = new Map(); for (const c of w.thing.cells) if (c) cells.set(c - 1, (cells.get(c - 1) ?? 0) + 1);
    w.thing.kinds.forEach((k, i) => { if (!cells.has(i) || !k.from || strange(k, natural) < APART) return; const had = stuffs.find(s => same(s.stuff, k)); if (had) { had.in.push({ ...w, kind: i }); return; } stuffs.push({ kind: 'stuff', stuff: k, strange: strange(k, natural), in: [{ ...w, kind: i }] }); });
    if (!w.best) continue; const line = sim.line(which, w.work).reverse(), by = line.length >= LONG && words.inventor(line, w.doing); if (!by) continue;
    const before = line.slice(0, line.indexOf(by)).filter(o => o.doing === w.doing), leap = much(by.gave) - Math.max(0, ...before.map(o => much(o.gave))); if (leap < LEAP) continue;
    things.push({ kind: 'thing', key: `thing${by.work}|${w.doing}`, work: w.work, first: by.work, thing: w.thing, doing: w.doing, tribe: w.tribe, maker: by.maker, day: by.day, leap, steps: line.length, gave: line.at(-1).gave });
  }
  for (const s of stuffs) {
    // Back along the line of each thing to the first one that had it.
    let first = null; for (const w of s.in) for (const o of sim.line(which, w.work)) { const k = sim.work(which, o.work)?.kinds.findIndex(q => same(q, s.stuff)) ?? -1; if (k >= 0 && (!first || o.day < first.day || o.day === first.day && o.work < first.work)) first = { ...o, kind: k }; }
    if (!first) continue; const traits = sim.traits(which, first.work)[first.kind]; Object.assign(s, { key: `stuff${first.work}|${first.kind}`, maker: first.maker, day: first.day, work: first.work, traits, gains: gains(s.stuff, traits, of), tribes: [...new Set(s.in.map(w => w.tribe))], uses: [...new Set(s.in.map(w => w.doing))] });
  }
  const weight = o => o.kind === 'stuff' ? o.strange + 0.5 * o.gains.length + 0.15 * Math.min(4, o.in.length) : o.leap * 0.6 + Math.min(20, o.steps) * 0.03;
  // Two peoples can come to the same invention, or go on with one they share: that is one.
  const seen = new Set(); return [...stuffs.filter(s => s.key), ...things].map(o => ({ ...o, worth: weight(o) })).sort((a, b) => b.worth - a.worth).filter(o => !seen.has(o.key) && seen.add(o.key));
}
