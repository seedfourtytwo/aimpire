// The account of a land where nobody is left: how long it went on, who was last, what they came up with, and what can come next.
import { account } from './account.js';
import * as sheets from './sheets.js';
import * as words from './words.js';

const { el, pic } = sheets, cap = s => s[0].toUpperCase() + s.slice(1);

/** `yours`: lines about what the player caused. `does`: { wake, again, fresh, story, old }, where `wake` is missing if no more peoples can come, and `old` says that `fresh` brings an older land back. */
export function ended(sim, which, yours, does) {
  const a = account(sim, which); if (!a) return false; const today = Math.floor((sim.step(which) - 1) / 28800), thing = a.things[0];
  const button = (text, more, act, cls = 'edge') => act && el('button', { cls: `${cls} choice`, onclick: () => { sheets.close(); act(); } }, el('b', {}, text), el('span', {}, more));
  const line = thing?.line, makers = line && new Set(line.map(w => w.maker)).size, again = () => ended(sim, which, yours, does);
  sheets.open('Nobody is left', [
    el('p', { cls: 'big' }, `${a.lived} people lived here in ${a.days} days. ${cap(words.name(a.last.who))} was the last of them, and died ${words.cause([a.last])}${a.last.god ? ', by your hand' : ''}.`),
    a.why && a.lived > 1 && el('p', { cls: 'soft' }, `In the last thirty days most of them died ${a.why}.`),
    thing && el('div', { cls: 'heir' }, el('button', { ariaLabel: 'See where it came from', onclick: () => sheets.family(sim, which, thing.work, today, thing.doing, again) }, pic(sim.work(which, thing.work))), el('p', {}, el('b', {}, `${cap(words.owned(words.inventor(line, thing.doing), thing.doing))}. `), `${line.length > 1 ? `${line.length} steps by ${makers > 1 ? `${makers} people` : 'one person'} led to it` : 'It took one step'}, and ${words.tribe(thing.tribe)} still had it at the end.`)),
    yours.length > 0 && el('h3', {}, 'Because of you'), yours.length > 0 && el('ul', { cls: 'mine' }, ...yours.slice(0, 3).map(t => el('li', {}, t))),
    el('h3', {}, 'And now'),
    button('Let new people wake here', 'Two new peoples, as blank as the first. The land stays as it is, and they may find what the old ones left and wonder what it was for.', does.wake, 'gold'),
    button('Watch it all again', 'From the first moment, just as it happened.', does.again), button('Read their story', 'Season by season.', does.story), !does.wake && el('p', { cls: 'soft' }, 'Eight peoples have lived here, and no more will come.'), does.old ? button('Bring my old land back', 'You have not touched this one.', does.fresh) : button('New land', 'Another island. This one can be brought back until you touch the new one.', does.fresh)]);
  return true;
}
