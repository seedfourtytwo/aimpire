// What is known of a people that is gone while others live on: how long they were, who was last, what you did to them, and what of them goes on in
// the others. All of it is looked up in the simulator; if nothing is left, it says so.
import { told } from './legends.js';
import * as words from './words.js';

const BORN = 0, DIED = 1, BETTER = 2, GONE = 5, LEFT = 9, LOAN = 15, WOKE = 18, HELD = 19, ASHORE = 24;
const cap = s => s[0].toUpperCase() + s.slice(1), times = n => n === 1 ? 'once' : n === 2 ? 'twice' : `${n} times`;
const ACTS = [['praised', 'them'], ['scolded', 'them'], ['lifted', 'one of them up'], ['healed', 'them'], ['hurt', 'them']]; // the signs 0 to 4

/** The peoples that are gone, the latest first: { tribe, day }. */
export const gone = tales => tales.filter(t => t.what === GONE).map(t => ({ tribe: t.tribe, day: t.day })).reverse().filter((g, i, all) => all.findIndex(o => o.tribe === g.tribe) === i);

/** What is known of them: { days, died, last, why, yours: [text], on: [text] }, or null if they still live. */
export function part(sim, which, t) {
  const tales = sim.tales(which), folk = sim.folk(which); if (folk.some(p => p.tribe === t)) return null;
  // A name can be taken up again by a later people, so only what came after they began counts.
  const end = tales.findLastIndex(o => o.what === GONE && o.tribe === t); if (end < 0) return null;
  const start = tales.findLastIndex((o, i) => i < end && o.tribe === t && ([LEFT, WOKE].includes(o.what) || o.what === ASHORE && o.work)), from = start < 0 ? 0 : tales[start].day, own = tales.slice(Math.max(0, start), end + 1).filter(o => o.tribe === t), dead = own.filter(o => o.what === DIED), last = dead.at(-1) ?? null, until = tales[end].day, late = dead.filter(o => o.day > until - 30);
  const among = new Map(); for (const o of tales) if ((o.what === BORN || o.what === BETTER || o.what === DIED) && !among.has(o.who)) among.set(o.who, o.tribe); const theirs = id => among.get(id) === t;

  const yours = [], signs = sim.signs(which).filter(s => s.tribe === t && s.on !== null && s.step / 14400 >= from), hand = dead.filter(o => o.god).length;
  if (hand) yours.push(`${hand === dead.length ? 'All' : hand} of them died by your hand.`);
  const did = ACTS.flatMap(([verb, rest], act) => { const n = signs.filter(s => s.act === act).length; return n ? [`${verb} ${rest} ${times(n)}`] : []; }); if (did.length) yours.push(`You ${words.list(did)}.`); if (!yours.length) yours.push('You never touched any of them.');

  const on = [], living = [...new Set(folk.map(p => p.tribe))].sort();
  for (const b of tales.filter((o, i) => o.what === LEFT && o.with === t && i > start)) if (living.includes(b.tribe)) on.push(`${cap(words.tribe(b.tribe))} came from them, and live.`);
  const kin = folk.filter(p => theirs(p.id)); if (kin.length) on.push(`${words.list(kin.slice(0, 3).map(p => words.name(p.id)))}${kin.length > 3 ? ` and ${kin.length - 3} others` : ''}, who once ${kin.length > 1 ? 'were' : 'was'} one of them, ${kin.length > 1 ? 'live' : 'lives'} with ${words.list([...new Set(kin.map(p => words.tribe(p.tribe)))])}.`);
  for (const b of living) {
    const lent = tales.filter(o => o.what === LOAN && o.with >> 5 === t && o.tribe === b), kept = [...new Set(sim.words(which, b).filter(w => w.use > 1).flatMap(w => lent.some(o => o.work === w.sound && (o.with & 31) === w.doing) ? [`“${words.spell(w.sound)}” for ${words.DOINGS[w.doing].like}`] : []))];
    if (kept.length) on.push(`${cap(words.tribe(b))} still say ${words.list(kept.slice(0, 3))}. ${kept.length > 1 ? 'Those were their words' : 'It was their word'}.`);
  }
  for (const c of sim.creeds(which)) if (living.includes(c.tribe) && tales.some((o, i) => i > start && o.what === HELD && o.tribe === c.tribe && o.with - 1 === t && o.work === c.name)) on.push(`${cap(words.tribe(c.tribe))} still hold to “${words.spell(c.name)}”, which they had from them.`);
  for (const b of living) { // the thing of each living people that owes them most
    const best = [...words.DOINGS.keys()].flatMap(d => { const { number, thing } = sim.best(which, b, d); if (!thing) return []; const from = sim.line(which, number).filter(w => theirs(w.maker)); return from.length ? [{ d, number, n: from.length, by: from[0].maker }] : []; }).sort((x, y) => y.n - x.n)[0];
    if (best) { const line = sim.line(which, best.number).reverse(); on.push(`In ${words.owned(words.inventor(line, best.d), best.d)}, which ${words.tribe(b)} use, ${best.n === 1 ? 'one step is' : `${best.n} steps are`} the work of ${words.name(best.by)}${best.n > 1 ? ' and others of theirs' : ''}.`); }
  }
  for (const b of living) { const l = sim.legends(which, b).find(l => l.tell > 1 && l.on !== null && theirs(l.on)); if (l) on.push(`${cap(words.tribe(b))} tell a story that began among them. ${told(l)}`); }
  return { days: until - from, died: dead.length, last, why: late.length > 2 ? words.causes(late) : '', yours, on };
}
