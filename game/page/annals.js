// The history of a land as a few lines for each season: who thought of what, who came, who was lost. What happens every day is only counted.
import { idea } from './chronicle.js';
import * as words from './words.js';

const SEASONS = ['spring', 'summer', 'autumn', 'winter'], LINES = 6, AWAY = 20; // lines told of one season; days before another move of the same people is told
const cap = s => s[0].toUpperCase() + s.slice(1), count = (n, one, many) => `${n} ${n === 1 ? one : many}`;

/** Newest season first, each { title, lines: [{ day, text, you, big, work, doing }], sum }. `line(work)` gives the steps of a thing, newest first;
 *  `began` is the day of the year on which the land began, `year` how many days one has. */
export function annals(tales, line, { began, year }) {
  const all = new Map(), told = new Set(), lit = new Set(), moved = new Map(), met = new Set(), spoke = new Map(), left = new Map(), fetched = new Set(), number = d => Math.floor((d + began + year / 24) / year), first = number(0);
  const of = day => { const d = (day + began) % year, q = Math.floor((d + year / 24) / year * 4) % 4, key = `${number(day)}|${q}`; if (!all.has(key)) all.set(key, { title: `Year ${number(day) - first + 1}, ${SEASONS[q]}`, lines: [], born: 0, lost: [], hunts: 0 }); return all.get(key); };
  for (const t of tales) {
    const s = of(t.day), them = words.tribe(t.tribe), They = cap(them), add = (worth, text, more = {}) => s.lines.push({ day: t.day, worth, text: `${text}.`, big: worth > 7, ...more });
    if (t.what === 0) s.born++;
    else if (t.what === 1) {
      const gave = left.get(t.who); s.lost.push(t); if (t.god) add(8, `${words.name(t.who)} of ${them} died ${words.cause([t])}, by your hand`, { you: true }); else if (spoke.get(t.tribe) === t.who) add(7.5, `${words.name(t.who)}, whom ${them} went by, died ${words.cause([t])}`); else if (gave) add(5, `${words.name(t.who)} of ${them} died ${words.cause([t])}, and left them ${gave}`);
    } else if (t.what === 2) { const steps = line(t.work).reverse(), text = idea(t, steps, told, line); if (text) { left.set(t.who, `the ${words.CALLED[t.with]}`); add(4 + Math.min(2, steps.length / 10), text, { work: t.work, doing: t.with }); } }
    else if (t.what === 3) { const pair = [t.tribe, t.with].sort().join(); if (!met.has(pair)) { met.add(pair); add(4, `${They} and ${words.tribe(t.with)} saw each other for the first time`); } }
    else if (t.what === 4) { if (t.day - (moved.get(t.tribe) ?? -99) > AWAY) add(3, words.tale(t)); moved.set(t.tribe, t.day); } // whoever looks for food moves every few days
    else if (t.what === 6) { if (!lit.has(t.tribe)) { lit.add(t.tribe); add(7, `${They} ${t.with ? 'made' : 'found'} their first fire`); } }
    else if (t.what === 8) s.hunts++; else if (t.what === 5) add(10, words.tale(t)); else if (t.what === 18) add(10, words.tale(t), { you: true }); else if (t.what === 9) add(9, words.tale(t)); else if (t.what === 19 || t.what === 20) add(8, words.tale(t), { you: !!t.god }); else if (t.what === 25) add(8, words.tale(t), { you: true }); else if (t.what === 26) { if (t.with % 8 < 3) add(t.with ? 5 : 8, words.tale(t), { you: !t.with }); } else if (t.what === 21 || t.what === 22) add(7, words.tale(t), { you: true }); else if (t.what === 10 || t.what === 13) add(6, words.tale(t)); else if (t.what === 14) add(9, words.tale(t), { you: true }); else if (t.what === 15) { const first = `word${t.tribe}|${t.with >> 5}`; add(met.has(first) ? 4 : 6.5, words.tale(t)); met.add(first); } else if (t.what === 16) { const key = `${t.tribe}|${Math.floor(t.day / 20)}`; if (!fetched.has(key)) { fetched.add(key); add(6, words.tale(t)); } } else if (t.what === 17) { add(spoke.has(t.tribe) ? 4.5 : 6.5, words.tale(t)); spoke.set(t.tribe, t.who); } else if (t.what === 12) add(8, words.tale(t)); else if (t.what === 23) add(4, words.tale(t)); else if (t.what === 24) add(t.work ? 10 : 6, words.tale(t)); else if (t.what === 11) { const first = `${t.tribe}|${t.with}`; if (!met.has(first)) { met.add(first); add(5, words.tale(t)); } }
  }
  return [...all.values()].reverse().map(({ title, lines, born, lost, hunts }) => ({
    title, lines: [...lines].sort((a, b) => b.worth - a.worth).slice(0, LINES).sort((a, b) => a.day - b.day),
    sum: [born && count(born, 'child was born', 'children were born'), lost.length && `${lost.length} died${words.causes(lost)}`, hunts && count(hunts, 'large animal was hunted down', 'large animals were hunted down')].filter(Boolean).map(s => cap(s) + '.').join(' '),
  })).filter(s => s.lines.length || s.sum);
}

/** The tales, and with them the leaps behind what every people uses today, also where somebody else had once got more: they made the present.
 *  `uses` has { doing, line } for each, newest step first, and `folk` who lives now. */
export function complete(tales, uses, folk) {
  // Whoever left with a new people belonged to the old one before that day.
  const on = (t, day) => { for (const s of tales.filter(o => o.what === 9).sort((a, b) => b.day - a.day)) if (s.tribe === t && s.day > day) t = s.with; return t; };
  const whose = new Map(folk.map(p => [p.id, p.tribe])); for (const t of tales) if (t.what < 2) whose.set(t.who, t.tribe);
  const more = uses.flatMap(({ doing, line }) => { const by = words.inventor([...line].reverse(), doing); return by && by.doing === doing && whose.has(by.maker) ? [{ what: 2, who: by.maker, tribe: on(whose.get(by.maker), by.day), with: doing, work: by.work, day: by.day }] : []; });
  return [...tales, ...more].sort((a, b) => a.day - b.day);
}
