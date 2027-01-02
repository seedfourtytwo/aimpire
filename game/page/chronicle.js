// The history of a land while it is lived again: one line at a time, the gravest of what just happened, and never the same kind over and over.
import * as words from './words.js';

const STAYS = 3200, cap = s => s[0].toUpperCase() + s.slice(1); // milliseconds one line can be read

const key = t => `${t.what}|${t.day}|${t.who}|${t.tribe}|${t.with}|${t.work}`;
/** Where you are in the tales, and all that came after such a place. The simulator forgets the oldest, so counting would go wrong. */
export const place = tales => tales.length ? key(tales.at(-1)) : '';
export const since = (tales, mark) => tales.slice(mark ? tales.findLastIndex(t => key(t) === mark) + 1 : 0);

/** A new idea in words, with what it came from, or nothing if it is only a small step or was told. `all` has the steps of the thing, oldest first, and `line(work)` those of another, newest first. */
export function idea(t, all, told, line = () => []) {
  const by = all.length && words.inventor(all, t.with), name = `${t.with}|${by?.maker}`; if (!by || by.maker !== t.who || told.has(name)) return ''; told.add(name);
  const before = all.slice(0, all.indexOf(by)), from = before.at(-1), plain = words.CALLED[t.with], thing = plain === 'fuel' ? plain : `a ${plain}`, old = from && words.owned(words.inventor(before, from.doing), from.doing, t.who);
  const made = by.tool > 0 ? line(by.tool).reverse() : [], tool = made.length ? words.owned(words.inventor(made, made.at(-1).doing), made.at(-1).doing, t.who) : '', shaped = tool && `, shaping it with ${tool === old ? 'another one' : tool}`;
  return `${words.name(t.who)} of ${words.tribe(t.tribe)} ${by.dreamt ? `made the ${plain} you sent in a dream` : !from ? `thought of ${thing}` : from.doing === t.with ? `made something much better out of ${old}` : `turned ${old} into ${thing}`}${shaped}`;
}

export class Chronicle {
  constructor() { this.clear(); }
  clear() { this.mark = ''; this.fires = new Set(); this.ways = new Set(); this.moved = new Map(); this.waiting = []; this.until = 0; this.before = ''; }

  /** What is worth a line in `tales`, each { worth, day, kind, text }. `line(work)` gives the steps of a thing, newest first. */
  weigh(tales, line) {
    const out = [], lost = new Map();
    for (const t of tales) {
      const them = words.tribe(t.tribe), add = (worth, kind, text) => out.push({ worth, kind, day: t.day, who: t.who, tribe: t.tribe, text });
      if (t.what === 16 && !this.ways.has(`star${t.tribe}|${Math.floor(t.day / 20)}`)) { this.ways.add(`star${t.tribe}|${Math.floor(t.day / 20)}`); add(5, 'star', words.tale(t)); }
      if (t.what === 18) add(10, 'woke', words.tale(t)); else if (t.what === 5) add(10, 'gone', `The last of ${them} died`); else if (t.what === 9) add(9, 'split', words.tale(t)); else if (t.what === 19 || t.what === 20) add(8, 'creed', words.tale(t)); else if (t.what === 25) add(8, 'legend', words.tale(t)); else if (t.what === 26) { if (t.with % 8 < 3) add(t.with ? 5 : 8, 'named', words.tale(t)); } else if (t.what === 21 || t.what === 22) add(7, 'reads', words.tale(t)); else if (t.what === 14) add(9, 'sun', words.tale(t)); else if (t.what === 15) add(5, 'loan', words.tale(t)); else if (t.what === 17) add(6, 'voice', words.tale(t)); else if (t.what === 12) add(8, 'mood', words.tale(t)); else if (t.what === 11) { const star = (t.with & 15) > 6, key = `iron${t.tribe}|${t.with}|${Math.floor(t.day / 30)}`; if (!star || !this.ways.has(key)) { if (star) this.ways.add(key); add(star ? 6 : 3, 'dealt', words.tale(t)); } }
      else if (t.what === 6 && !this.fires.has(t.tribe)) { this.fires.add(t.tribe); add(7, 'fire', `${cap(them)} ${t.with ? 'made' : 'found'} their first fire`); }
      else if (t.what === 1) lost.set(t.tribe, [...lost.get(t.tribe) ?? [], t]);
      else if (t.what === 23) add(7, 'adrift', words.tale(t));
      else if (t.what === 24) add(t.work ? 11 : 7, 'ashore', words.tale(t));
      else if (t.what === 13) add(6, 'custom', words.tale(t));
      else if (t.what === 4) { if (t.day - (this.moved.get(t.tribe) ?? -99) > 20) add(2, 'moved', words.tale(t)); this.moved.set(t.tribe, t.day); }
      else if (t.what === 2) { const all = line(t.work).reverse(), text = idea(t, all, this.ways, line); if (text) add(4 + Math.min(2, all.length / 10), 'idea', text); }
    }
    for (const [t, all] of lost) if (all.length > 2) out.push({ worth: 5 + all.length / 2, kind: 'lost', tribe: t, day: all.at(-1).day, text: `${cap(words.tribe(t))} lost ${all.length}${words.causes(all)}` });
    return out;
  }

  /** The next line, or nothing while the last one is still being read. */
  next(tales, line, now) {
    if (now < this.until) return ''; const fresh = this.weigh(since(tales, this.mark), line); this.mark = place(tales);
    const best = fresh.sort((a, b) => b.worth - (b.kind === this.before) * 3 - a.worth + (a.kind === this.before) * 3)[0]; if (!best) return ''; this.before = best.kind; this.told = best; this.until = now + STAYS; return `Day ${best.day + 1}: ${best.text}.`;
  }
}
