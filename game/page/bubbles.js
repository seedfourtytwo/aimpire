// Thoughts above heads: what each person took your last act to be about.
import { DOING, SPOT } from './icons.js';

const LASTS = 5.5; // seconds

export class Bubbles {
  constructor(box, look) { this.box = box; this.look = look; this.all = []; }
  add(who, icon, good, late = 0) { this.all.filter(b => b.who === who).forEach(b => b.e.remove()); this.all = this.all.filter(b => b.who !== who); const e = document.createElement('div'); e.className = `think ${good === undefined ? '' : good ? 'good' : 'bad'}`; e.innerHTML = icon; e.style.visibility = 'hidden'; this.box.append(e); this.all.push({ who, e, age: -late }); }
  /** One bubble for everybody who made something of it, one after the other. */
  sign(s) { s.read.forEach((r, i) => this.add(r.who, r.about === 2 ? SPOT : DOING[r.doing], r.feels > 0, 0.35 + i * 0.12)); }
  draw(dt) {
    this.all = this.all.filter(b => { b.age += dt; if (b.age > LASTS) b.e.remove(); return b.age <= LASTS; });
    for (const b of this.all) { const head = b.age > 0 && this.look.folk.head(b.who), p = head && this.look.onScreen(...head); b.e.style.visibility = p ? 'visible' : 'hidden'; if (p) { const s = Math.min(1, b.age * 6); b.e.style.transform = `translate(${p[0].toFixed(1)}px,${p[1].toFixed(1)}px) scale(${s})`; b.e.style.opacity = Math.min(1, (LASTS - b.age) * 2); } }
  }
  clear() { this.all.forEach(b => b.e.remove()); this.all = []; }
}
