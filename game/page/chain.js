// What one deed of yours led to, told as one story for each people: the deed, what they took it for, what they still hold, how they live now, and
// who died of want since. Every link is looked up in the simulator; that one came of the other is only said where the simulator kept it so.
import { place } from './places.js';
import { clad, when } from './winter.js';
import * as words from './words.js';

const DAY = 14400, FOOD = [2, 3, 4, 5, 6, 7], COVER = 1, CLOTHES = 9, cap = s => s[0].toUpperCase() + s.slice(1), ago = n => n < 1 ? 'today' : n < 2 ? 'yesterday' : `${Math.floor(n)} days ago`;

/** A share of their days, in words. */
const much = v => v > 0.45 ? 'half their days or more' : v > 0.28 ? 'a third of their days' : v > 0.18 ? 'a fifth of their days' : v > 0.08 ? 'a tenth of their days' : 'hardly any of their time';

/** How they stand in what the doing is for, or nothing: { text, bad }. */
function stands(sim, which, t, doing, many) {
  if (doing === COVER) { const room = place(sim.standing(which), sim.homes(which)[t])?.room ?? 0; return { bad: room * 2 < many, text: room >= many ? 'All of them fit under a roof.' : `They have a roof for ${room || 'none'} of ${many}.` }; }
  if (doing === CLOTHES) { const w = when(sim, which); if (!w.winter && w.to > 30) return null; const c = clad(sim, which, [t]); return c.of ? { bad: c.n * 2 < c.of, text: `${c.n || 'None'} of ${c.of} ${c.n === 1 ? 'has' : 'have'} warm clothes on.` } : null; }
  if (FOOD.includes(doing)) { const share = sim.fare(which, t)?.share; return share > 0 ? { bad: share < 0.9, text: share < 0.97 ? `Lately they ate ${share < 0.4 ? 'less than half' : share < 0.6 ? 'about half' : share < 0.85 ? 'about three quarters' : 'almost all'} of what their bodies used up.` : 'Lately they had enough to eat.' } : null; }
  return null;
}

/** The story of a people and you: { tribe, doing, good, step, links: [text], now }, or null while no deed still counts for them. */
export function chain(sim, which, t) {
  const folk = sim.folk(which), many = folk.filter(p => p.tribe === t).length, all = sim.tribe(which, t); if (!many || !all) return null;
  const held = sim.creed(which, t).filter(b => b.god && b.doing >= 0 && Math.abs(b.how) > 0.12), signs = sim.signs(which), whose = new Map(folk.map(p => [p.id, p.tribe])), from = (s, r) => (whose.get(r.who) ?? s.tribe) === t;
  const best = held.flatMap(b => signs.map(s => ({ b, s, read: s.read.filter(r => r.about !== 2 && r.doing === b.doing && r.feels > 0 === b.how > 0 && from(s, r)).length })).filter(x => x.read > 0)).sort((x, y) => y.read * Math.abs(y.b.how) * (y.s.doing === y.b.doing && y.s.act < 2 ? 1 : 1.5) - x.read * Math.abs(x.b.how) * (x.s.doing === x.b.doing && x.s.act < 2 ? 1 : 1.5))[0]; if (!best) return null;
  const { b, s, read } = best, like = words.DOINGS[b.doing].like, sum = [...all.spent].reduce((x, y) => x + y, 0) || 1, part = all.spent[b.doing] / sum, now = sim.step(which) / DAY, since = Math.floor(s.step / DAY), want = sim.tales(which).filter(o => o.what === 1 && o.tribe === t && !o.god && o.with < 3 && o.day >= since);
  const straight = s.act < 2 && s.doing === b.doing, links = [`${cap(ago(now - s.step / DAY))} you ${words.past(s)}.`];
  links.push(straight ? `${read} of them saw what it was for.` : `${read} of them took it to be about ${like}.`);
  links.push(`${b.many} of ${many} ${b.many === 1 ? 'believes' : 'believe'} today that ${words.belief(b)}.`); links.push(`It takes up ${much(part)}.`);
  const how = stands(sim, which, t, b.doing, many); if (how) links.push(how.text); if (want.length) links.push(`Since then ${want.length} died of want.`);
  return { tribe: t, doing: b.doing, good: b.how > 0, step: s.step, straight, heavy: !!how?.bad && b.how < 0 || links.length > 5, links };
}

/** News, once for each such story, when it has become one worth telling: many hold to it, and it was not what you meant or it costs them. */
export function news(sim, which, tribes) {
  return tribes.flatMap(t => { const c = chain(sim, which, t); return !c || c.straight && !c.heavy || sim.step(which) - c.step < 3 * DAY ? [] : [{ key: `chain${t}|${c.doing}|${c.step}`, tribe: t, worth: c.heavy ? 19 : 11, text: [`What you did to ${words.tribe(t)}.`, ` ${c.links.join(' ')}`] }]; });
}
