// Draws what people left standing: things to lie under, to climb on, to catch fish with. It decides nothing.
import { Things } from './things.js';
import * as words from './words.js';

const GREAT = 4; // lengths from which it is news
const MOST = 6000, STAKES = 6, THIN = 1.4, CELL = 0.28; // so that the people of folk.js fit under what they lie under

export class Works {
  constructor(scene, look) { this.look = look; this.key = ''; this.all = []; this.great = null; this.news = []; this.things = new Things(scene, MOST, CELL); }
  clear() { this.key = ''; this.all = []; this.great = null; this.news = []; this.things.start(); this.things.finish(); }

  /** Standing things: { id, x, z, doing, long, thing }; `long` counts lengths as one person makes them, and each is drawn on the ground it stands on. Built anew only when one came, went or lost a piece. */
  show(all, homes) {
    this.all = all;
    const key = all.map(s => `${s.id}:${Math.round(s.long)}:${s.thing?.cells.reduce((n, c, i) => c ? (n * 31 + i) % 9973 : n, 7)}`).join() + this.look.formed; if (key === this.key) return; this.key = key; this.things.start();
    for (const s of all) {
      if (!s.thing) continue; const near = homes.reduce((a, h) => Math.hypot(h[0] - s.x, h[1] - s.z) < Math.hypot(a[0] - s.x, a[1] - s.z) ? h : a, homes[0] ?? [0, 0]);
      // Its open side looks towards the home it belongs to, and it grows away from there.
      const turn = Math.atan2(near[0] - s.x, near[1] - s.z), deep = s.doing === 1 ? STAKES : THIN, bays = Math.max(1, Math.round(s.long));
      for (let k = 0; k < bays; k++) { const off = k * deep * CELL * 0.97, x = s.x - Math.sin(turn) * off, z = s.z - Math.cos(turn) * off; this.things.add(s.thing, x, Math.max(this.look.height(x, z), -0.3) - 0.03, z, turn, 0, deep); }
    }
    this.things.finish();
  }

  /** What has grown large since the land was opened: news. `whose(s)` is the people that lives beside it, or null; `yours(t, doing)` whether its taste goes back to you. */
  watch(all, whose, yours, day) {
    const now = all.filter(s => s.long >= GREAT), had = this.great; this.great = new Set(now.map(s => s.id)); this.news = this.news.filter(n => day - n.day < 6);
    if (had) for (const s of now) { const t = whose(s); if (had.has(s.id) || t === null) continue; const own = yours(t, s.doing); this.news.push({ key: `great${t}|${s.doing}|${Math.round(s.x / 6)}|${Math.round(s.z / 6)}`, day, at: [s.x, s.z], tribe: t, worth: own ? 9.5 : 7, text: [`${words.tribe(t).replace('the', 'The')} keep building.`, ` What they made ${words.DOINGS[s.doing].plain} is ${Math.round(s.long)} times as long as one person makes it${own ? '. They like doing that because of you' : ''}.`] }); }
  }
  /** The nearest one under a finger at `p`, in words, or nothing. */
  at(p) {
    const far = s => Math.hypot(s.x - p.x, s.z - p.z), s = this.all.filter(s => s.thing && far(s) < 1.6 + Math.round(s.long) * 0.3).sort((a, b) => far(a) - far(b))[0]; if (!s) return null;
    const n = Math.round(s.long), of = words.madeOf(s.thing); return `Made ${words.DOINGS[s.doing].plain}${of ? `, of ${of}` : ''}. ${n > 1 ? `Many hands made it ${n} times as long as one person would` : 'The work of one person'}, and it has stood like this for ${s.age < 1 ? 'less than a day' : s.age === 1 ? 'a day' : `${s.age} days`}.`;
  }
}
