// The year as a player feels it: winter comes, some are ready, and afterwards you see who was. Every number is measured in the simulator.
import * as words from './words.js';

const STARTS = 85, ENDS = 115, NEAR = 22; // days of the year winter starts and ends, as the date shows it, and how long before it they should think of it
const cap = s => s[0].toUpperCase() + s.slice(1), days = n => n === 1 ? 'tomorrow' : `in ${n} days`, FOOD = [2, 3, 4, 5, 6];

/** Where in the year it is: { day, to, winter, since }: days until winter, whether it is winter, and days since the last one ended (or null in the first year). */
export function when(sim, which) {
  const { year } = sim.sky(which), day = sim.day(which) % year, lived = Math.floor((sim.step(which) - 1) / 14400);
  return { day, year, winter: day >= STARTS && day < ENDS, to: (STARTS - day + year) % year, left: ENDS - day, since: ((day - ENDS + year) % year) < NEAR && lived > 30 ? (day - ENDS + year) % year : null, lived };
}

/** What a people could eat in deep winter with the best things they have, best first: { doing, good }. */
export const larder = (sim, which, t) => sim.outlook(which, t).map((good, i) => ({ doing: FOOD[i], good })).sort((a, b) => b.good - a.good);
const LEAN = 1.1; // see `winter` in core/src/people/ground.rs: most peoples with less than this starved in numbers, hardly any with more
const all = food => food.reduce((s, f) => s + f.good, 0);
export const ready = (sim, which, t) => all(larder(sim, which, t)) >= LEAN;

/** A line on how a people stands before winter. */
export function outlook(sim, which, t) {
  const food = larder(sim, which, t), them = cap(words.tribe(t)); if (!food.length) return '';
  return all(food) >= LEAN ? `${them} will probably get through.` : `${them} are in danger: little is left to eat around their home. Grow puts food on the ground, even in snow.`;
}

/** The same for all who are left, in as few words as it takes. */
export function outlooks(sim, which) {
  const alive = sim.homes(which).map((_, t) => t).filter(t => sim.folk(which).some(p => p.tribe === t));
  return alive.length > 1 && alive.every(t => ready(sim, which, t)) ? 'For now all of them will probably get through.' : alive.map(t => outlook(sim, which, t)).join(' ');
}

/** What winter did: how many there were and are, from births and deaths. */
export function toll(sim, which, t, w) {
  const from = w.lived - (w.since ?? 0) - (ENDS - STARTS), now = sim.folk(which).filter(p => p.tribe === t).length, own = sim.tales(which).filter(o => o.tribe === t && o.day >= from), died = own.filter(o => o.what === 1), born = own.filter(o => o.what === 0).length, went = sim.tales(which).filter(o => o.what === 9 && o.day >= from && o.with === t).reduce((n, o) => n + o.work, 0), young = own.some(o => o.what === 9);
  return { now, young, went, before: now - born + died.length + went, cold: died.filter(o => o.with < 3).length };
}

/** News of the year: { key, tribe, worth, text }. */
export function news(sim, which) {
  const w = when(sim, which), out = [], alive = sim.homes(which).map((_, t) => t).filter(t => sim.folk(which).some(p => p.tribe === t)), n = Math.floor(sim.day(which) / w.year), poor = alive.filter(t => !ready(sim, which, t));
  if (!alive.length) return out;
  if (!w.winter && w.to <= NEAR) out.push({ key: `winter-near${n}`, tribe: poor[0] ?? alive[0], worth: 30, text: [`Winter comes ${days(w.to)}.`, ` Fruit and roots run out, fish and herds do not. ${poor.length ? poor.map(t => outlook(sim, which, t)).join(' ') : outlooks(sim, which)}`] });
  if (w.winter && w.left > 20) out.push({ key: `winter${n}`, tribe: poor[0] ?? alive[0], worth: 30, text: ['Winter is here.', ` It lasts ${w.left} more days. ${outlooks(sim, which)}`] });
  if (w.since !== null) { const gone = sim.tales(which).filter(o => o.what === 5 && o.day >= w.lived - w.since - (ENDS - STARTS)).map(o => { const k = toll(sim, which, o.tribe, w), why = words.cause(sim.tales(which).filter(x => x.tribe === o.tribe && x.what === 1 && x.day >= w.lived - w.since - (ENDS - STARTS))); return `${cap(words.tribe(o.tribe))} went in with ${k.before} and are gone${why ? `, most of them ${why}` : ''}.`; }), all = alive.map(t => [t, toll(sim, which, t, w)]); out.push({ key: `winter-over${n}`, tribe: all.sort((a, b) => a[1].now / a[1].before - b[1].now / b[1].before)[0][0], worth: 31, text: ['Winter is over.', ` ${all.sort((a, b) => a[0] - b[0]).map(([t, k]) => k.young ? `${cap(words.tribe(t))} are new, ${k.now} of them.` : `${cap(words.tribe(t))} went in with ${k.before} and came out with ${k.now}${k.cold || k.went ? ` (${[k.cold && `${k.cold} died of want`, k.went && `${k.went} left`].filter(Boolean).join(', ')})` : ''}.`).concat(gone).join(' ')}`] }); }
  return out;
}

/** What stands beside the date, when there is something to say. */
export function sign(sim, which) { const w = when(sim, which); return w.winter ? `${w.left} days to spring` : w.to <= 45 ? `winter ${days(w.to)}` : ''; }
