// The last page of a people that is gone while others live on. remains.js looks it all up.
import { gone, part } from './remains.js';
import * as sheets from './sheets.js';
import * as words from './words.js';

const HEAD = { style: { marginTop: '14px' } }, { el } = sheets, cap = s => s[0].toUpperCase() + s.slice(1);

/** Opens it, and returns whether there was one to show. */
export function parting(sim, which, t) {
  const p = part(sim, which, t); if (!p) return false; const them = words.tribe(t), rest = gone(sim.tales(which)).filter(g => g.tribe !== t && !sim.folk(which).some(q => q.tribe === g.tribe)), para = s => el('p', { style: { marginBottom: '7px' } }, s);
  sheets.open(`${cap(them)} are gone`, [
    el('p', { cls: 'big' }, `${p.days < 1 ? 'They were a people for less than a day.' : `They were a people for ${p.days} day${p.days === 1 ? '' : 's'}.`}${p.died ? ` ${p.died} of them died.` : ''}${p.last ? ` ${cap(words.name(p.last.who))} was the last, and died ${words.cause([p.last])}${p.last.god ? ', by your hand' : ''}.` : ''}`),
    p.why && el('p', { cls: 'soft' }, `In their last thirty days they died${p.why}.`), el('h3', HEAD, 'You and them'), ...p.yours.map(para),
    el('h3', HEAD, 'What goes on without them'), ...p.on.length ? p.on.slice(0, 7).map(para) : [el('p', { cls: 'soft' }, 'Nothing of theirs that we can find in the others.')],
    rest.length > 0 && el('h3', HEAD, 'Gone before'), ...rest.map(g => el('button', { cls: 'edge', style: { marginRight: '8px' }, onclick: () => parting(sim, which, g.tribe) }, el('span', { cls: 'dot', style: { background: words.COLOURS[g.tribe] } }), cap(words.tribe(g.tribe))))]);
  return true;
}
