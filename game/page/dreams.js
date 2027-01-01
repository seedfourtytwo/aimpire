// What became of the dreams you sent, as the land remembers it.
import * as words from './words.js';

const GOOD = 0.05, cap = s => s[0].toUpperCase() + s.slice(1); // how much better is better

/** One ended dream in words: { who, doing, end, better }, where `end` is 0 let go, 1 tried, 2 tried but it shows only later. */
export function ended({ who, doing, end, better }) {
  const { like, plain } = words.DOINGS[doing], name = words.name(who); if (!end) return [`${name} let your dream go.`, ` It came to mind, but they expected more of their own ideas ${plain}.`];
  return [`${name} tried what you sent in a dream.`, ` ${end === 2 ? `Whether it helps with ${like} shows only later.` : `${cap(like)} with it ${better > GOOD ? 'gave more than anything they had. They will build on it.' : better > -GOOD ? 'gave as much as what they had.' : 'gave less than what they had.'}`}`];
}

export class Dreams {
  constructor() { this.clear(); }
  clear() { this.last = null; this.news = []; }
  /** Called often. What ended before the land was opened is no news. */
  watch(sim, which, day) {
    const all = sim.dreamt(which), last = this.last ?? all.at(-1)?.number ?? 0; this.last = all.at(-1)?.number ?? last; this.news = this.news.filter(n => day - n.day < 5);
    for (const d of all) if (d.number > last) this.news.push({ key: `dream${d.number}`, day, who: d.who, worth: d.end === 1 && d.better > GOOD ? 14 : 10, text: ended(d) });
  }
}
