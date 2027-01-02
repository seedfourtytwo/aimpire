// What is undecided on a land right now, in one line: the thing a player would want to know the end of. Nothing here foretells anything.
import { chain } from './chain.js';
import { loudest, told } from './legends.js';
import { last } from './calls.js';
import { pleas } from './rites.js';
import * as winter from './winter.js';
import * as words from './words.js';

const cap = s => s[0].toUpperCase() + s.slice(1);

/** The weightiest open matter, or nothing. */
export function pending(sim, which) {
  const folk = sim.folk(which); if (!folk.length) return ''; const count = t => folk.filter(p => p.tribe === t).length, all = sim.homes(which).map((_, t) => t).filter(count), w = winter.when(sim, which), out = [], add = (worth, text) => out.push([worth, text]);
  const few = all.filter(t => count(t) < 4).sort((a, b) => count(a) - count(b))[0]; if (few !== undefined) add(9, all.length > 1 ? last(sim, which, folk, all).find(c => c.tribe === few).text.join('') : `Only ${count(few)} ${count(few) > 1 ? 'are' : 'is'} left on the whole land.`);
  if (!w.winter && w.to <= 22) add(7, `Winter comes ${winter.days(w.to)}.`);
  if (all.length < 4 && sim.homes(which).length < 8) for (const t of all) { const r = sim.rift(which, t); if (r && r.deep > 0.45) add(8, `${cap(words.tribe(t))} are growing apart, and may split.`); }
  for (const a of all) for (const b of all) if (a < b) { const x = sim.between(which, a, b).feels ?? 0, y = sim.between(which, b, a).feels ?? 0; if (x + y < -0.9) add(6, `${cap(words.tribe(a))} and ${words.tribe(b)} are enemies now.`); else if (x + y > 0.9) add(4, `${cap(words.tribe(a))} and ${words.tribe(b)} are friends, for now.`); }
  for (const c of sim.creeds(which)) if (count(c.tribe) && c.hold && c.hold * 2 < c.of) add(7.5, `Only ${c.hold} of ${c.of} grown ${words.tribe(c.tribe).slice(4)} still hold to “${words.spell(c.name)}”.${c.harmed >= 0 && sim.step(which) / 14400 - c.harmed < 20 ? ' You did harm there.' : ' Kindness there makes it go deeper.'}`);
  for (const t of all) { const c = chain(sim, which, t); if (c?.heavy) add(8.5, `What you did to ${words.tribe(t)} still counts. ${c.links.slice(0, 3).join(' ')}`); }
  for (const t of all) { const l = loudest(sim, which, t); if (l && Math.abs(l.feels) > 0.2) add(l.saw ? 5.5 : 8.4, `${cap(words.tribe(t))} still tell of you. ${told(l)}`); }
  for (const p of pleas(sim, which)) add(8.3, `${p.text[0]} ${p.text[1].trim().split(', and still')[0]}.`);
  const sun = sim.omen(which); if (sun.earned && sun.left <= 0) add(5, 'You could darken the sun, and nobody can say what they would make of it.');
  const gift = sim.gifts(which).find(g => !g.uses.length); if (gift) add(3, gift.of < 0 ? 'Nobody has tried your last gift yet.' : 'Something the old ones left still lies there untouched.');
  return out.sort((a, b) => b[0] - a[0])[0]?.[1] ?? '';
}
