// The moves people make when they lack something, and what they credit them with. All of it is counted in the simulator; the words are ours.
import * as words from './words.js';

const FOR = ['rain', 'food', 'warmth', 'you to spare them'], CAME = ['it rained', 'food came', 'it grew warmer', 'nothing bad happened'];
const { moves } = words, cap = s => s[0].toUpperCase() + s.slice(1), times = n => n === 1 ? 'once' : n === 2 ? 'twice' : `${n} times`;
const LINGERS = 0.3; // days an ask may still be told after it began: they hope for half a day
const HOLD = 4; // seconds each move takes, as in core/src/people/rites.rs

/** How often they did it and what followed. */
export function tally(c) {
  if (!c.came) return `Done ${times(c.times)}. ${c.lack === 3 ? 'It did not help yet' : 'Nothing came of it yet'}.`;
  const after = c.times === 1 ? 'after it' : c.came === c.times ? 'every time' : `after ${c.came} of them`; return `Done ${times(c.times)}. ${cap(CAME[c.lack])} ${after}${c.god && c.lack < 3 ? `, ${times(c.god)} because of you` : ''}.`;
}
/** What a people does against each lack, most believed first: customs as world.js tells them. */
export const held = customs => [0, 1, 2, 3].map(l => customs.filter(c => c.lack === l && c.holds > 0).sort((a, b) => b.holds - a.holds)[0]).filter(Boolean);
export const line = c => `For ${FOR[c.lack]} they ${moves(c.moves)}.`;

/** Where in a rite somebody is: { move, t } with t the seconds into that move, or null while they still walk there. */
export const now = r => r.left > HOLD * 3 ? null : { move: r.moves[Math.min(2, Math.floor((HOLD * 3 - r.left) / HOLD))], t: (HOLD * 3 - r.left) % HOLD };

/** Looks for rites that want an answer, and for answers that came. */
export class Rites {
  constructor() { this.clear(); }
  clear() { this.now = new Map(); this.begun = []; this.fresh = null; this.had = new Map(); this.news = []; this.asks = []; }

  /** Once a second. `day` is days since the land began. */
  watch(sim, which, folk, day) {
    const all = sim.rites(which); this.begun = all.filter(r => r.led && !this.now.has(r.who)); this.now = new Map(all.map(r => [r.who, r])); this.asks = this.asks.filter(a => day - a.day < LINGERS && day >= a.day); this.news = this.news.filter(n => day - n.day < 2);
    for (const lead of all.filter(r => r.led)) {
      const p = folk.find(q => q.id === lead.who), many = all.filter(r => r.lack === lead.lack && r.moves.join() === lead.moves.join() && folk.find(q => q.id === r.who)?.tribe === p?.tribe).length; if (!p || many < 3) continue;
      const c = sim.customs(which, p.tribe).find(c => c.lack === lead.lack && c.moves.join() === lead.moves.join()); if (!c) continue;
      if (!this.asks.some(a => a.from === p.id)) this.asks.push({ day, key: `ask${p.tribe}|${lead.lack}|${Math.floor(day / 6)}`, from: p.id, at: [p.x, p.z], tribe: p.tribe, worth: lead.lack === 3 ? 12 : 10.5, text: [`${many} of ${words.tribe(p.tribe)} ${moves(lead.moves)}.`, ` They want ${FOR[lead.lack]}. ${c.times > 1 ? tally(c) : 'It is the first time.'}${lead.lack < 2 ? ` If you send it here now, they will think the moves did it.` : ''}`] });
    }
    for (const t of new Set(folk.map(p => p.tribe))) for (const c of sim.customs(which, t)) {
      const key = `${t}|${c.lack}|${c.moves}`, was = this.had.get(key); this.had.set(key, c.god); if (this.fresh !== which || was === undefined && c.god < 1 || c.god <= (was ?? 0)) continue;
      this.asks = this.asks.filter(a => a.tribe !== t); this.news.push({ key: `answer${key}|${c.god}`, day, tribe: t, worth: 13, text: [`You answered ${words.tribe(t)}.`, ` ${c.holds > 1 ? `${c.holds} of them believe` : 'One of them believes'} that it helps to ${moves(c.moves)}.`] });
    }
    this.fresh = which;
  }
}
