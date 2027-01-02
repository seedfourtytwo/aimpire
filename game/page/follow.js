// One person you keep an eye on: where they are, what becomes of them, and when they die, their life and who comes after them.
import { heirs, life, lines, own, stops } from './life.js';
import * as sheets from './sheets.js';
import * as words from './words.js';

const KEY = 'first-land-followed', DAY = 14400, { el } = sheets, $ = id => document.getElementById(id), cap = s => s[0].toUpperCase() + s.slice(1);
const read = () => { try { return JSON.parse(localStorage.getItem(KEY)); } catch { return null; } };

export class Follow {
  /** `o`: { sim(), which(), look, say(text), meet(id), slow() }, where `slow` lets days pass slowly for a while and says whether they flew. */
  constructor(o) { Object.assign(this, o); this.now = null; this.seen = 0; this.mark = el('div', { cls: 'pal' }); this.mark.textContent = '★'; this.mark.style.visibility = 'hidden'; $('over').append(this.mark); $('pal').onclick = () => this.now && this.meet(this.now.id); $('follow').onclick = () => { const { chosen } = this.look.folk; if (chosen === null) return; if (this.now?.id === chosen) { this.none(); this.say(`You no longer follow ${words.name(chosen)}.`); } else this.take(chosen); this.show(); }; }
  today() { return this.sim().step(0) / DAY; }
  keep() { try { this.now ? localStorage.setItem(KEY, JSON.stringify(this.now)) : localStorage.removeItem(KEY); } catch { /* then only until the page is closed */ } }
  none() { this.now = null; this.keep(); this.show(); }

  take(id, line = 1) {
    const p = this.look.folk.all.find(q => q.id === id); if (!p || this.which() !== 0) return; this.now = { id, tribe: p.tribe, born: Math.round(this.today() - p.age), line, land: this.sim().seed() }; this.seen = own(this.sim().tales(0), id).length; this.weak = -99; this.keep();
    this.say(`You follow ${words.name(id)} now. Days slow down when something happens to them.`); this.show();
  }
  /** After a land was opened: the one you followed, if this is still their land. Returns what to say about them. */
  back() {
    this.now = null; const kept = read(), was = kept?.land === this.sim().seed() ? kept : null, p = was && this.sim().folk(0).find(q => q.id === was.id && q.tribe === was.tribe && Math.abs(Math.round(this.today() - q.age) - was.born) < 2), tales = this.sim().tales(0), end = was && !p && tales.find(t => t.what === 1 && t.who === was.id && t.tribe === was.tribe);
    this.weak = -99; if (!p && !end) { this.show(); return ''; } this.now = was; this.seen = own(tales, was.id).length; this.show(); return p ? ` ${words.name(p.id)}, whom you follow, is ${p.age} days old${p.strength < 0.6 ? ' and failing' : ''}.` : '';
  }
  clear() { this.now = null; this.show(); }

  show() {
    const { chosen } = this.look.folk, live = this.which() === 0, p = this.now && live && this.look.folk.all.find(q => q.id === this.now.id), on = chosen !== null && this.now?.id === chosen; $('follow').hidden = !live; $('follow').setAttribute('aria-pressed', on); $('follow').textContent = on ? '★ Following' : '☆ Follow';
    $('pal').hidden = !p; if (!p) return; const lack = p.strength < 0.5 ? 'close to death' : p.wants[1] > 0.8 ? 'hungry' : p.wants[0] > 0.8 ? 'thirsty' : p.wants[2] > 0.8 ? 'cold' : '', text = `★ ${words.name(p.id)}, ${p.age} day${p.age === 1 ? '' : 's'}${lack ? `, ${lack}` : ''}`; if ($('pal').textContent !== text) $('pal').textContent = text; $('pal').classList.toggle('danger', p.strength < 0.5); $('pal').style.borderColor = words.COLOURS[p.tribe];
  }
  /** Once a second. */
  watch() {
    this.show(); if (!this.now || this.which() !== 0 || sheets.isOpen()) return; const { id } = this.now, sim = this.sim(), tales = sim.tales(0), all = own(tales, id), p = this.look.folk.all.find(q => q.id === id), fresh = all.slice(this.seen); this.seen = all.length;
    if (!p) { if (all.some(t => t.what === 1)) { this.slow(); this.farewell(); } else if (sim.folk(0).every(q => q.id !== id)) this.none(); return; }
    const big = fresh.findLast(stops) ?? fresh.at(-1); if (big && (stops(big) || !this.flying())) { if (stops(big)) this.slow(); const text = words.tale(big); this.say(`${cap(text)}.`); }
    if (p.strength < 0.5 && this.flying() && sim.step(0) / DAY - this.weak > 8) { this.weak = sim.step(0) / DAY; this.slow(); this.meet(id); this.say(`${words.name(id)} is close to death. You could heal them.`); }
  }
  draw() { const at = this.now && this.which() === 0 && this.look.folk.chosen !== this.now.id && this.look.folk.head(this.now.id), p = at && this.look.onScreen(...at); this.mark.style.visibility = p && p[1] > 130 ? 'visible' : 'hidden'; if (p) this.mark.style.transform = `translate(${p[0].toFixed(1)}px,${p[1].toFixed(1)}px)`; }

  /** They are dead: what their life was, and who of their own you could go on with. */
  farewell() {
    const { id, line } = this.now, sim = this.sim(), tales = sim.tales(0), folk = sim.folk(0), l = life(tales, folk, id), next = heirs(tales, folk, id), age = Math.round(l.died.day - this.now.born); this.none();
    const named = (work, doing) => { const all = sim.line(0, work).reverse(); return all.length ? words.owned(words.inventor(all, doing), doing, id) : ''; };
    sheets.open(`The life of ${words.name(id)}`, [el('p', { cls: 'big' }, `${words.name(id)} died ${words.cause([l.died])}${l.died.god ? ', by your hand' : ''}, ${age} day${age === 1 ? '' : 's'} old.${line > 1 ? ` You have followed this family for ${line} lives.` : ''}`), ...lines(l, id, named).map(t => el('p', { style: { marginBottom: '7px' } }, t)),
      next.all.length > 0 && el('h3', {}, 'Go on with'), ...next.all.map(p => el('button', { cls: 'edge choice', onclick: () => { sheets.close(); this.take(p.id, next.kin !== 'sibling' ? line + 1 : line); this.meet(p.id); } }, el('b', {}, words.name(p.id)), el('span', {}, `Their ${next.kin}, ${p.age} days old, ${words.trust(p.trust)}.`))), !next.all.length && el('p', { cls: 'soft' }, 'Nobody of their own is left. Tap somebody else and choose Follow.')]);
  }
}
