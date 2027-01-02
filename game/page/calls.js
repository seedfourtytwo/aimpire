// People who need you now: one who just did what will help the others, and a people that is about to be gone. Each is counted in the simulator.
import { WARM, clad, when } from './winter.js';
import * as words from './words.js';

const WEARS = 9, EARLY = 45, FEW = 3, GROWN = 10, OLD = 105, FULL = 40, OVER = 12, SHORE = 42, YOUNG = 40; // days a people counts as new, and the doing, days before winter, how few is few; and ages and numbers, at home and beyond the sea, as in core/src/people/life.rs, and how many metres out the other shore begins

/** Somebody who has just hung something warm around their shoulders, while most of their people have nothing. Praising it spreads it (core/tests/teaching.txt). */
function warmly(sim, which, folk, w) {
  if (!w.winter && w.to > EARLY) return [];
  return sim.dressed(which).filter(d => d.warm >= WARM).flatMap(d => {
    const p = folk.find(p => p.id === d.who); if (!p || p.carried || sim.why(which, p.id)?.doing !== WEARS) return []; const all = clad(sim, which, [p.tribe]); if (all.n * 2 > all.of || all.of < 3) return [];
    return [{ key: `warm${p.tribe}|${Math.floor(w.lived / 25)}`, who: p.id, tribe: p.tribe, worth: 10, text: [`${words.name(p.id)} put something warm on.`, ` Only ${all.n} of ${all.of} ${words.tribe(p.tribe).slice(4)} ${all.n === 1 ? 'is' : 'are'} dressed for the cold. Praise it now, and more may do it.`] }];
  });
}

/** A people of whom only a few are left, and whether there can be children. */
export function last(sim, which, folk, tribes) {
  const homes = sim.homes(which), over = t => Math.max(...homes[t].map(Math.abs)) > SHORE, full = t => folk.filter(p => over(p.tribe) === over(t)).length >= (over(t) ? OVER : FULL);
  return tribes.flatMap(t => {
    const own = folk.filter(p => p.tribe === t); if (!own.length || own.length > FEW || tribes.length < 2) return []; const can = own.filter(p => p.age < OLD).length, one = own.length === 1;
    const why = !can ? (one ? 'They are too old to have children.' : 'All of them are too old to have children.') : full(t) ? `${one ? 'One is enough here to have a child, but the' : 'The'} island is full, so a child can only come when somebody dies.` : own.some(p => p.age >= GROWN && p.age < OLD && p.strength > 0.9) ? one ? 'One is enough here to have a child, if they stay strong.' : 'If they stay strong, they can still have children.' : 'Only strong ones have children. Heal and Grow can help.';
    // A people that has only just begun was never more than these few.
    const began = sim.tales(which).findLast(o => o.tribe === t && (o.what === 9 || o.what === 24 && o.work))?.day, young = began !== undefined && sim.step(which) / 14400 - began < YOUNG;
    return [{ key: `last${t}|${own.length}`, who: own.sort((a, b) => a.age - b.age)[0].id, tribe: t, worth: young ? 6 : 13, text: [young ? `There ${one ? 'is' : 'are'} only ${own.length} of ${words.tribe(t)} so far.` : `Only ${own.length} of ${words.tribe(t)} ${one ? 'is' : 'are'} left.`, ` ${why}`] }];
  });
}

export function calls(sim, which) { const folk = sim.folk(which); return warmly(sim, which, folk, when(sim, which)).concat(last(sim, which, folk, sim.homes(which).map((_, t) => t).filter(t => folk.some(p => p.tribe === t)))); }
