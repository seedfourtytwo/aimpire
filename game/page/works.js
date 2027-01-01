// Draws what people left standing: things to lie under, to climb on, to catch fish with. It decides nothing.
import { Things } from './things.js';
import * as words from './words.js';

const GREAT = 4; // lengths from which it is news
const MOST = 6000, CELL = 0.28; // so that the people of folk.js fit under what they lie under

export class Works {
  constructor(scene, look) { this.look = look; this.key = ''; this.all = []; this.great = null; this.news = []; this.things = new Things(scene, MOST, CELL); }
  clear() { this.key = ''; this.all = []; this.great = null; this.news = []; this.things.start(); this.things.finish(); }

  /** Standing things: as `standing` in world.js gives them; `long` counts lengths as one person makes them, and each is drawn on the ground it stands on. Built anew only when one came, went or lost a piece. */
  show(all) {
    this.all = all; const key = all.map(s => `${s.id}:${Math.round(s.long)}:${s.thing?.cells.reduce((n, c, i) => c ? (n * 31 + i) % 9973 : n, 7)}`).join() + this.look.formed; if (key === this.key) return; this.key = key; this.things.start();
    for (const s of all) {
      if (!s.thing) continue; const bay = Math.hypot(...s.step), turn = Math.atan2(-s.step[0], -s.step[1]), high = k => Math.max(this.look.height(s.x + s.step[0] * k, s.z + s.step[1] * k), -0.3) - 0.03;
      // Its open side looks towards the home it was built for, and it grows away from there. On a slope each length meets the next halfway.
      for (let k = 0; k < Math.max(1, Math.round(s.long)); k++) this.things.add(s.thing, s.x + s.step[0] * k, (high(k - 0.5) + high(k) + high(k + 0.5)) / 3, s.z + s.step[1] * k, turn, 0, bay / CELL * 1.06);
    }
    this.things.finish();
  }

  /** What has grown large since the land was opened: news. `lives(t)` is whether that people still does, `yours(t, doing)` whether its taste goes back to you. */
  watch(all, lives, yours, day) {
    const now = all.filter(s => s.long >= GREAT), had = this.great; this.great = new Set(now.map(s => s.id)); this.news = this.news.filter(n => day - n.day < 6);
    if (had) for (const s of now) { const t = s.tribe; if (had.has(s.id) || !lives(t)) continue; const own = yours(t, s.doing); this.news.push({ key: `great${s.doing}|${Math.round(s.x)}|${Math.round(s.z)}`, day, at: [s.x, s.z], tribe: t, worth: own ? 9.5 : 7, text: [`${words.tribe(t).replace('the', 'The')} keep building.`, ` Something ${words.DOINGS[s.doing].plain}, most of it their work, is ${Math.round(s.long)} times as long as one person makes it${own ? '. They like doing that because of you' : ''}.`] }); }
  }
  /** The one under a finger at `p`, anywhere along it, in words, or nothing. */
  at(p) {
    const far = s => { const [sx, sz] = s.step, k = Math.max(0, Math.min(Math.round(s.long) - 1, ((p.x - s.x) * sx + (p.z - s.z) * sz) / (sx * sx + sz * sz))); return Math.hypot(s.x + sx * k - p.x, s.z + sz * k - p.z); };
    const s = this.all.filter(s => s.thing && far(s) < 1.6).sort((a, b) => far(a) - far(b))[0]; if (!s) return null; const n = Math.round(s.long), them = words.tribe(s.tribe);
    return `Made ${words.DOINGS[s.doing].plain}, of ${words.madeOf(s.thing)}${n > 1 ? `, and ${n} times as long as one person makes it` : ''}. ${s.works > 1 ? `Most of the work was done by ${them}` : `One of ${them} built it`}, and it was begun ${s.since < 1 ? 'today' : s.since === 1 ? 'yesterday' : `${s.since} days ago`}.`;
  }
}
