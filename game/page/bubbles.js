// Thoughts above heads: what each person took your last act to be about.
import { DOING, SPOT } from './icons.js';

const LASTS = 5.5; // seconds
const BAR = () => innerWidth < 700 ? 175 : 80; // pixels at the top where the names of the peoples stand; a word under them cannot be read

export class Bubbles {
  constructor(box, look) { this.box = box; this.look = look; this.all = []; }
  add(who, icon, good, late = 0) { this.all.filter(b => b.who === who).forEach(b => b.e.remove()); this.all = this.all.filter(b => b.who !== who); const e = document.createElement('div'); e.className = `think ${good === undefined ? '' : good ? 'good' : 'bad'}`; e.innerHTML = icon; e.style.visibility = 'hidden'; this.box.append(e); this.all.push({ who, e, age: -late }); }
  /** What somebody calls out. Only those in the middle of the view, a few at a time, or it would be a crowd shouting. */
  call(calls, spell, sound, chosen) {
    for (const c of calls) {
      const key = `${c.who}|${c.sound}|${c.then}`; if (this.said?.has(key)) continue; const head = this.look.folk.head(c.who), p = head && this.look.onScreen(...head);
      if (!p || p[0] < 40 || p[0] > innerWidth - 40 || p[1] < BAR() || p[1] > innerHeight * 0.75 || this.all.some(b => b.who === c.who) || c.who !== chosen && this.all.filter(b => b.word).length > 2) continue;
      (this.said ??= new Set()).add(key); setTimeout(() => this.said.delete(key), 9000);
      const e = document.createElement('div'); e.className = 'call'; e.textContent = c.then === undefined ? spell(c.sound) : `${spell(c.sound)} ${spell(c.then)}`; e.style.visibility = 'hidden'; this.box.append(e); this.all.push({ who: c.who, e, age: 2, word: true }); sound.speak(c.sound, c.who, this.look.away);
    }
  }
  /** Somebody read two carved words as one name: what they take it for. */
  pairs(all, say) { for (const r of all) { const key = `p${r.who}|${r.sound}|${r.then}`; if (this.said?.has(key)) continue; (this.said ??= new Set()).add(key); setTimeout(() => this.said.delete(key), 20000); this.add(r.who, r.took < 0 ? '<b>?</b>' : SPOT, r.went ? true : undefined); say(r); } }
  /** Somebody read a word you carved: what they take it for, or that it tells them nothing. */
  read(all) { for (const r of all) { const key = `r${r.who}|${r.sound}`; if (this.said?.has(key)) continue; (this.said ??= new Set()).add(key); setTimeout(() => this.said.delete(key), 20000); this.add(r.who, r.took < 0 ? '<b>?</b>' : DOING[r.took], r.went ? true : undefined); } }
  /** One bubble for everybody who made something of it, one after the other. */
  sign(s) { s.read.forEach((r, i) => this.add(r.who, r.about === 2 ? SPOT : DOING[r.doing], r.feels > 0, 0.35 + i * 0.12)); }
  draw(dt) {
    this.all = this.all.filter(b => { b.age += dt; if (b.age > LASTS) b.e.remove(); return b.age <= LASTS; });
    for (const b of this.all) { const head = b.age > 0 && this.look.folk.head(b.who), p = head && this.look.onScreen(...head); b.e.style.visibility = p && p[1] > BAR() ? 'visible' : 'hidden'; if (p) { const s = Math.min(1, b.age * 6); b.e.style.transform = `translate(${p[0].toFixed(1)}px,${p[1].toFixed(1)}px) scale(${s})`; b.e.style.opacity = Math.min(1, (LASTS - b.age) * 2); } }
  }
  clear() { this.all.forEach(b => b.e.remove()); this.all = []; }
}
