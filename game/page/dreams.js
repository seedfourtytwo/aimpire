// What became of the dreams you sent. Read from the land and from the dreamer's head; it decides nothing.
import * as words from './words.js';

const GOOD = 0.05, LONG = 3; // how much better is better, and for how many days a try is waited for

export class Dreams {
  constructor() { this.clear(); }
  clear() { this.sleeping = null; this.trying = new Map(); this.news = []; }

  /** Called often. Dreams that were there when the land was opened are followed too, but tell nothing that came before. */
  watch(sim, which, day) {
    const now = new Map(sim.dreams(which).map(d => [d.who, d.doing])), had = this.sleeping ?? now; this.sleeping = now; this.news = this.news.filter(n => day - n.day < 5);
    const tell = (who, doing, worth, text) => this.news.push({ key: `dream${who}|${doing}|${Math.floor(day)}`, day, who, worth, text });
    for (const [who, doing] of had) {
      if (now.has(who)) continue; const h = sim.head(which, who); if (!h) continue;
      if (h.ideas[0]?.dreamt && h.doing === doing) this.trying.set(who, { doing, day, count: h.count }); else tell(who, doing, 9, [`${words.name(who)} let your dream go.`, ` They thought of something they expected more of, ${words.DOINGS[doing].plain}.`]);
    }
    for (const [who, t] of this.trying) {
      const h = sim.head(which, who); if (!h || h.count !== t.count || h.lost || day - t.day > LONG) { this.trying.delete(who); continue; } if (h.came === null) continue;
      this.trying.delete(who); const good = h.came > GOOD; tell(who, t.doing, good ? 14 : 10, [`${words.name(who)} tried what you sent in a dream.`, ` ${words.DOINGS[t.doing].like[0].toUpperCase()}${words.DOINGS[t.doing].like.slice(1)} with it ${good ? 'works better than with anything they had. They will build on it.' : 'is no better than with what they have.'}`]);
    }
  }
}
