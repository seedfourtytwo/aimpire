// Who is in trouble, where you can see it: a small sign over the weakest, and the news when a people is on its feet again.
import { POWERS } from './icons.js';
import * as words from './words.js';

const pen = inner => `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round">${inner}</svg>`;
export const LACKS = [
  pen('<path d="M12 3.5s-6 6.6-6 11a6 6 0 0 0 12 0c0-4.4-6-11-6-11z"/>'),
  pen('<path d="M4 11h16a8 8 0 0 1-16 0z"/><path d="M9 7.5l1.5-2M14 7.5l1.5-2"/>'),
  pen('<path d="M12 3v18M4.2 7.5l15.6 9M19.8 7.5l-15.6 9"/>'),
  POWERS.heal,
];
const MOST = 10; // signs at once; more would hide the people
const WEAK = 0.6, NEAR = 16; // strength from which somebody fails, and how close to a home an act counts as help, in metres
const CALM = 3; // days a people must stay well before it counts as through
const LATELY = 8; // days back in which your help still counts as lately
// What you can do about it: the act, which lack it is for (none: any), and how to say it once or several times.
const HELPS = [[3, null, 'healed one of them', 'healed them'], [7, 0, 'sent them rain', 'sent them rain'], [9, 1, 'made food grow by their home', 'made food grow by their home']];
const WANT = ['thirst', 'hunger', 'the cold', 'their wounds'];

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

  /** Once a second: which peoples are failing, and which have come through. Told from what was counted: what the weak lacked all along,
   *  who died of it, and what you did lately for just that. `day` is days since the land began. */
  watch(all, homes, signs, tales, day) {
    const nearest = s => homes.map(([x, z], t) => [all.some(p => p.tribe === t) ? Math.hypot(s.x - x, s.z - z) : 1e9, t]).sort((a, b) => a[0] - b[0])[0];
    homes.forEach((_, t) => {
      const own = all.filter(p => p.tribe === t), weak = own.filter(p => p.strength < WEAK), low = this.low.get(t);
      if (!own.length) return this.low.delete(t);
      if (low || weak.length >= 3 && weak.length * 3 >= own.length) {
        const now = low ?? { since: day, most: 0, lack: [0, 0, 0, 0] }; this.low.set(t, now); now.most = Math.max(now.most, weak.length); for (const p of weak) now.lack[lacks(p)]++;
      }
      if (!low) return; if (weak.length * 6 > own.length) { low.calm = null; return; } low.calm ??= day; if (day - low.calm < CALM) return; // a bad day often follows a good one
     
      this.low.delete(t); const what = low.lack.indexOf(Math.max(...low.lack)), recent = signs.filter(s => s.step / 14400 > low.since - LATELY);
      const died = tales.filter(o => o.what === 1 && o.tribe === t && o.with < 3 && !o.god && o.day >= Math.floor(low.since)).length;
      const ways = HELPS.map(([act, lack, once, often]) => { const n = lack !== null && lack !== what ? 0 : recent.filter(s => s.act === act && (act === 3 ? s.tribe === t && s.on !== null : ((d, who) => d < NEAR && who === t)(...nearest(s)))).length; return n && (n > 1 ? often : once); }).filter(Boolean);
      const them = words.tribe(t), good = died * 4 <= own.length, dead = died ? ` ${died} of them died, ${own.length} ${own.length > 1 ? 'are' : 'is'} left.` : '';
      this.news.push({ key: `through${t}|${Math.floor(low.since)}`, day, tribe: t, worth: 50, text: [good ? `${them.replace('the', 'The')} are on their feet again.` : `${WANT[what].replace(/^./, c => c.toUpperCase())} ${what === 3 ? 'have' : 'has'} let go of ${them}.`, `${good ? ` ${low.most} of them were failing from ${WANT[what]}.` : ''}${dead}${ways.length ? ` Lately you ${words.list(ways)}.` : ''}`] });
    });
    this.news = this.news.filter(n => day - n.day < 12);
  }
}
