// Who is in trouble, where you can see it: a small sign over the weakest, and the news when a people is on its feet again.
import { POWERS } from './icons.js';
import * as words from './words.js';

const pen = inner => `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round">${inner}</svg>`;
const LACKS = [
  pen('<path d="M12 3.5s-6 6.6-6 11a6 6 0 0 0 12 0c0-4.4-6-11-6-11z"/>'),
  pen('<path d="M4 11h16a8 8 0 0 1-16 0z"/><path d="M9 7.5l1.5-2M14 7.5l1.5-2"/>'),
  pen('<path d="M12 3v18M4.2 7.5l15.6 9M19.8 7.5l-15.6 9"/>'),
  POWERS.heal,
];
const MOST = 10; // signs at once; more would hide the people
const WEAK = 0.6, NEAR = 16; // strength from which somebody fails, and how close to a home an act counts as help, in metres
const HELPS = { 3: ['healed one of them', 'healed them'], 7: ['sent them rain', 'sent them rain'], 9: ['made food grow by their home', 'made food grow by their home'] };

/** What somebody who fails lacks most: 0 water, 1 food, 2 warmth, 3 nothing, so they are hurt. */
export const lacks = p => { const n = p.wants.indexOf(Math.max(...p.wants)); return p.wants[n] > 0.6 ? n : 3; };

export class Needs {
  constructor(box, look) { this.box = box; this.look = look; this.signs = new Map(); this.low = new Map(); this.news = []; }
  clear() { for (const s of this.signs.values()) s.e.remove(); this.signs.clear(); this.low.clear(); this.news = []; }

  show(all) {
    const weak = all.filter(p => !p.carried && p.strength < WEAK).sort((a, b) => a.strength - b.strength || a.id - b.id).slice(0, MOST), here = new Set(weak.map(p => p.id));
    for (const [id, s] of this.signs) if (!here.has(id)) { s.e.remove(); this.signs.delete(id); }
    for (const p of weak) {
      const what = lacks(p); let s = this.signs.get(p.id);
      if (!s) { s = { e: document.createElement('div') }; s.e.style.visibility = 'hidden'; this.box.append(s.e); this.signs.set(p.id, s); }
      const look = `need${p.strength < 0.3 ? ' dire' : ''}`; if (s.what !== what) { s.what = what; s.e.innerHTML = LACKS[what]; } if (s.look !== look) s.e.className = s.look = look;
    }
  }
  draw(hides) {
    for (const [id, s] of this.signs) { const head = this.look.folk.head(id), p = head && !hides(id) && this.look.onScreen(...head), seen = p && p[1] > (innerWidth < 700 ? 190 : 90); s.e.style.visibility = seen ? 'visible' : 'hidden'; if (seen) s.e.style.transform = `translate(${p[0].toFixed(1)}px,${p[1].toFixed(1)}px)`; }
  }

  /** Once a second: which peoples are failing, and which have come through. What you did is told as it happened, in order of time. `day` is days since the land began. */
  watch(all, homes, signs, day) {
    homes.forEach(([x, z], t) => {
      const own = all.filter(p => p.tribe === t), weak = own.filter(p => p.strength < WEAK).length, low = this.low.get(t);
      if (!own.length) this.low.delete(t);
      else if (weak >= 3 && weak * 3 >= own.length) this.low.set(t, { since: low?.since ?? day, had: low?.had ?? own.length, most: Math.max(low?.most ?? 0, weak), what: lacks(own.filter(p => p.strength < WEAK).sort((a, b) => a.strength - b.strength)[0]) });
      else if (low && weak * 6 <= own.length) {
        this.low.delete(t); const mine = signs.filter(s => HELPS[s.act] && s.step / 14400 >= low.since - 2 && (s.act === 3 ? s.tribe === t : Math.hypot(s.x - x, s.z - z) < NEAR));
        const lost = low.had - own.length, few = own.length * 2 < low.had, want = ['thirst', 'hunger', 'the cold', 'the worst'][low.what], ways = [...new Set(mine.map(s => s.act))].map(a => HELPS[a][+(mine.filter(s => s.act === a).length > 1)]), them = words.tribe(t);
        this.news.push({ key: `through${t}|${Math.floor(low.since)}`, day, tribe: t, worth: 45, text: [few ? `${want[0].toUpperCase()}${want.slice(1)} has let go of ${them}.` : `${them.replace('the', 'The')} are on their feet again.`, ` ${few ? `Only ${own.length} of ${low.had} ${own.length > 1 ? 'are' : 'is'} left.` : `${low.most} of them were ${['dying of thirst', 'starving', 'freezing', 'failing'][low.what]}${lost > 0 ? `, and ${own.length} of ${low.had} are left` : ''}.`}${ways.length ? ` Meanwhile you ${words.list(ways)}.` : few ? '' : ' They did it without you.'}`] });
      }
    });
    this.news = this.news.filter(n => day - n.day < 4);
  }
}
