// What can be said of a land where nobody is left.
import * as words from './words.js';

/** In words and numbers, all from the simulator's own tales: { days, lived, last, things }. */
export function account(sim, which) {
  const tales = sim.tales(which), died = tales.filter(t => t.what === 1), last = died.at(-1); if (!last) return null;
  const lived = new Set(tales.filter(t => t.what < 2).map(t => t.who)).size; // everybody who ever lived has died by now
  const things = sim.legacy(which).map(l => ({ ...l, line: sim.line(which, l.work).reverse() })).filter(l => l.line.length).sort((a, b) => b.line.length - a.line.length);
  return { days: Math.ceil(last.day), lived, last, things, why: (all => words.causes(all) && words.cause(all))(died.filter(t => t.day > last.day - 30)) };
}
