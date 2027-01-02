// The moves people make when they lack something, and what they credit them with. All of it is counted in the simulator; the words are ours.
import * as words from './words.js';

const FOR = ['rain', 'food', 'warmth', 'you to spare them'], CAME = ['it rained', 'food came', 'it grew warmer', 'you did them no harm'];
const { moves } = words, cap = s => s[0].toUpperCase() + s.slice(1), times = n => n === 1 ? 'once' : n === 2 ? 'twice' : `${n} times`;
const LINGERS = 0.3; // days an ask may still be told after it began: they hope for half a day
const HOLD = 4; // seconds each move takes, as in core/src/people/rites.rs

/** How often they did it and what followed. */
export function tally(c) {
  const kind = c.kind ? ` You healed or praised them after it ${times(c.kind)}, and they took that for an answer.` : '';
  if (!c.came) return `Done ${times(c.times)}.${kind || (c.lack === 3 ? ' It did not help yet.' : ' Nothing came of it yet.')}`;
  const after = c.times === 1 ? 'after it' : c.came === c.times ? 'every time' : `after ${c.came} of them`; return `Done ${times(c.times)}. ${cap(CAME[c.lack])} ${after}${c.god && c.lack < 3 ? `, ${times(c.god)} because of you` : ''}.${kind}`;
}
/** What a people does against each lack, most believed first: customs as world.js tells them. */
export const held = customs => [0, 1, 2, 3].map(l => customs.filter(c => c.lack === l && c.holds > 0).sort((a, b) => b.holds - a.holds)[0]).filter(Boolean);
export const line = c => `For ${FOR[c.lack]} they ${moves(c.moves)}.`;

/** Where in a rite somebody is: { move, t } with t the seconds into that move, or null while they still walk there. */
export const now = r => r.left > HOLD * 3 ? null : { move: r.moves[Math.min(2, Math.floor((HOLD * 3 - r.left) / HOLD))], t: (HOLD * 3 - r.left) % HOLD };

/** The stance somebody takes for two seconds while they deal with a stranger, as if it were a move: show, hand over, take, drive off, and those two in vain, and a piece of a star handed over or taken. */
const STANCE = [4, 0, 1, 5, 2, 5, 2, 1, 5];
/** What was done to strangers since the last look: each { who, other, deed }. `seen` holds the steps already shown. */
export function meetings(deals, folk, seen) {
  const fresh = deals.filter(d => d.deed > 0 && seen.get(d.who) !== d.step); for (const d of fresh) seen.set(d.who, d.step);
  return fresh.map(d => { const me = folk.find(p => p.id === d.who), far = p => Math.hypot(p.x - me.x, p.z - me.z); return { ...d, moves: [STANCE[d.deed], STANCE[d.deed], STANCE[d.deed]], to: me && folk.filter(p => p.tribe === d.other).sort((a, b) => far(a) - far(b))[0] }; });
}

const OFTEN = [400, 200, 100, 50, 20], VAIN = 8, LATELY = 4; // how often in vain it takes to be told, one in how many may have come true, and days since they last asked
/** Peoples who have begged and begged, and next to nothing came. It is news at each of a few round numbers, and you can answer. */
export function pleas(sim, which) {
  const folk = sim.folk(which), homes = sim.homes(which), day = sim.step(which) / 14400, holy = sim.creeds(which);
  return homes.flatMap((h, t) => {
    if (!folk.some(p => p.tribe === t)) return []; const c = sim.customs(which, t).filter(c => c.lack < 2 && c.holds && c.times >= OFTEN.at(-1) && c.came * VAIN < c.times && day - c.last < LATELY).sort((a, b) => b.times - a.times)[0]; if (!c) return [];
    const at = holy.find(o => o.tribe === t && o.moves.join() === c.moves.join()) ?? { x: h[0], z: h[1] }, gifts = c.god ? `, ${times(c.god)} because of you` : '';
    return [{ key: `plea${t}|${c.lack}|${OFTEN.find(n => c.times >= n)}`, tribe: t, at: [at.x, at.z], near: 26, power: ['rain', 'grow'][c.lack], worth: 15, times: c.times, text: [`${cap(words.tribe(t))} have begged for ${FOR[c.lack]} ${times(c.times)}.`, ` ${c.came ? `It came ${times(c.came)}${gifts}` : 'Nothing ever came of it'}, and still they ${moves(c.moves)}. You could answer, or let them find out.`] }];
  });
}

/** Looks for rites that want an answer, and for answers that came. */
export class Rites {
  constructor() { this.clear(); }
  clear() { this.now = new Map(); this.begun = []; this.met = null; this.had = new Map(); this.news = []; this.asks = []; }

  /** Once a second. `day` is days since the land began. */
  watch(sim, which, folk, day) {
    const every = sim.rites(which), all = every.filter(r => r.left >= 0), hope = new Set(every.map(r => r.who)); this.begun = all.filter(r => r.led && !this.now.has(r.who)); this.now = new Map(all.map(r => [r.who, r])); this.asks = this.asks.filter(a => day - a.day < LINGERS && day >= a.day && hope.has(a.from)); this.news = this.news.filter(n => day - n.day < 2);
    for (const lead of all.filter(r => r.led)) {
      const p = folk.find(q => q.id === lead.who), many = all.filter(r => r.lack === lead.lack && r.moves.join() === lead.moves.join() && folk.find(q => q.id === r.who)?.tribe === p?.tribe).length; if (!p || many < 3) continue;
      const c = sim.customs(which, p.tribe).find(c => c.lack === lead.lack && c.moves.join() === lead.moves.join()); if (!c) continue;
      if (!this.asks.some(a => a.from === p.id)) this.asks.push({ day, key: `ask${p.tribe}|${lead.lack}|${Math.floor(day / 6)}`, from: p.id, at: [p.x, p.z], near: 24, power: ['rain', 'grow'][lead.lack], tribe: p.tribe, worth: lead.lack === 3 ? 12 : 10.5, text: [`${many} of ${words.tribe(p.tribe)} ${moves(lead.moves)}.`, ` They want ${FOR[lead.lack]}. ${c.times > 1 ? tally(c) : 'It is the first time.'}${lead.lack < 2 ? ` If you send it here now, they will think the moves did it.` : ''}`] });
    }
    // What is met for the first time was there before you looked: on opening a land, or when a people splits and both keep the customs.
    const met = this.met; this.met = new Set(folk.map(p => p.tribe));
    for (const t of this.met) for (const c of sim.customs(which, t)) {
      const key = `${t}|${c.lack}|${c.moves}`, was = this.had.get(key) ?? { god: 0, kind: 0 }; this.had.set(key, { god: c.god, kind: c.kind }); if (!met?.has(t) || c.god <= was.god && c.kind <= was.kind) continue;
      const sure = c.holds > 1 ? `${c.holds} of them now believe` : c.holds ? 'One of them now believes' : 'But nobody believes yet'; this.asks = this.asks.filter(a => a.tribe !== t);
      this.news.push({ key: `answer${key}|${c.god}|${c.kind}`, day, tribe: t, worth: 13, text: [c.god > was.god ? `You answered ${words.tribe(t)}.` : `${cap(words.tribe(t))} take your kindness for an answer.`, ` ${sure} that it helps to ${moves(c.moves)}.`] });
    }
  }
}
