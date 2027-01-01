// The story page: first what came of what you did, then the history, season by season.
import { annals, complete } from './annals.js';
import * as sheets from './sheets.js';
import * as winter from './winter.js';
import * as words from './words.js';

const { el } = sheets;

export function story(sim, which, today, yours, go) {
  const again = () => story(sim, which, today, yours, go), { year } = sim.sky(which), began = ((sim.day(which) - today) % year + year) % year;
  const mine = yours.slice(0, 6).map(o => el('li', {}, el('button', { onclick: () => { if (o.work) return sheets.family(sim, which, o.work, today, undefined, again); sheets.close(); go(o); } }, sheets.badge(o), el('span', {}, o.text))));
  const w = winter.when(sim, which), ahead = !sim.folk(which).length ? 'Nobody is left.' : w.winter ? `Winter, ${w.left} more day${w.left > 1 ? 's' : ''}.` : `Winter comes ${winter.days(w.to)}.`, past = winter.account(sim, which);
  const told = o => el('p', { cls: o.big ? 'big' : '' }, o.work ? el('button', { cls: 'idea', onclick: () => sheets.family(sim, which, o.work, today, o.doing, again) }, o.text) : o.text, o.you ? el('span', { cls: 'you bad' }, 'You') : '');
  const uses = sim.homes(which).flatMap((_, t) => [...words.DOINGS.keys()].map(doing => ({ doing, line: sim.line(which, sim.best(which, t, doing).number ?? 0) }))).filter(u => u.line.length);
  const history = annals(complete(sim.tales(which), uses, sim.folk(which)), work => sim.line(which, work), { began, year }).map(s => el('li', {}, el('h4', {}, s.title), ...s.lines.map(told), s.sum && el('p', { cls: 'soft' }, s.sum)));
  sheets.open('The story so far', [el('p', { id: 'ahead' }, el('b', {}, `${ahead} `), w.winter || w.to < 60 ? winter.outlooks(sim, which) : w.lived > 90 ? '' : 'Nobody here has seen one yet.'), past.length && el('h3', {}, 'What winter did'), ...past.map(o => el('p', { cls: 'toll' }, el('span', { cls: 'dot', style: { background: words.COLOURS[o.tribe] } }), `${o.text} ${o.fed ?? ''}`)), el('h3', {}, 'Because of you'), mine.length ? el('ul', { id: 'because-you' }, ...mine) : el('p', { cls: 'soft' }, sim.deeds(which) ? 'Nothing has come of it yet. Look again in a few days.' : 'Nothing yet. Praise, carve or use your powers, and come back in a few days to see what became of it.'), el('h3', { style: { marginTop: '18px' } }, 'What happened'), history.length ? el('ul', { id: 'story' }, ...history) : el('p', { cls: 'soft' }, 'Nothing worth telling yet.')]);
}
