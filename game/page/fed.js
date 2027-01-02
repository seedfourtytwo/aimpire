// Why a people goes hungry, or does not: what share of what they use up they also eat, what they try for food, and what a try brings.
// All of it is counted in the simulator as it happens, and older days count less.
import { DOING } from './icons.js';
import { lasts, reading, why } from './fare.js';
import * as sheets from './sheets.js';
import * as words from './words.js';

const { el } = sheets, cap = s => s[0].toUpperCase() + s.slice(1);
/** `unlearn(t, doing)` makes them forget what you taught, and is missing in a replay. */
export function fed(sim, which, t, unlearn, back) {
  const tribe = sim.tribe(which, t), fare = sim.fare(which, t); if (!tribe?.people || !fare) return; const r = reading(fare, tribe), name = d => words.DOINGS[d].like, again = () => fed(sim, which, t, unlearn, back);
  const row = w => { const i = el('span', { cls: 'ico' }), you = w.yours > 0.12 ? 'you taught them' : w.yours < -0.12 ? 'you put them off it' : ''; i.innerHTML = DOING[w.doing]; return el('li', {}, i, el('div', {}, el('b', {}, cap(name(w.doing))), el('div', { cls: 'part', style: { width: `${Math.max(2, w.part * 100)}%`, background: words.COLOURS[t] } }), el('p', {}, `${Math.round(w.part * 100)} of 100 tries. ${w.each < 0.04 ? 'They bring nothing.' : `Each feeds one person for ${lasts(w.each)}.`}`), you && el('p', { cls: 'you' }, cap(you), !which && unlearn && el('button', { cls: 'word', onclick: () => { unlearn(t, w.doing); again(); } }, 'Let them forget')))); };
  const advice = !r.most ? 'They hardly try to get food at all.' : r.better ? `${cap(name(r.better.doing))} feeds them ${r.most.each > 0.04 ? `${(r.better.each / r.most.each).toFixed(1).replace(".0", "")} times as long` : 'far better'}, yet they go for ${name(r.most.doing)} most often${r.most.yours > 0.12 ? ', because of you' : ''}. Praise whoever does the better thing, and more will.` : r.food < 0.3 && r.share < 0.85 ? `Only ${Math.round(r.food * 100)} of 100 things they do are for food.` : r.share !== null && r.share < 0.85 ? 'Nothing else they tried feeds them much better, and it is not enough. Grow puts food near their home.' : '';
  sheets.open(`How ${words.tribe(t)} are fed`, [el('p', { cls: 'big' }, why(r)), advice && el('p', {}, advice), r.ways.length > 0 && el('h3', { style: { marginTop: '16px' } }, 'What they do for food'), el('ul', { cls: 'fare' }, ...r.ways.slice(0, 5).map(row)), el('p', { cls: 'soft' }, 'Counted over the last days. They also pick what they can with bare hands, and eat what was put by. In the cold a body uses up to two and a half times as much.'), back && el('button', { cls: 'edge', style: { width: '100%', marginTop: '10px' }, onclick: back }, 'Back')]);
}
