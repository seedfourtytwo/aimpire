// The year as a player feels it: winter comes, some are ready, and afterwards you see who was. Every number is measured in the simulator.
import * as words from './words.js';

const STARTS = 85, ENDS = 115, NEAR = 22; // days of the year winter starts and ends, as the date shows it, and how long before it they should think of it
export const days = n => n === 1 ? 'tomorrow' : `in ${n} days`; const cap = s => s[0].toUpperCase() + s.slice(1);

/** Where in the year it is: { day, to, winter, since }: days until winter, whether it is winter, and days since the last one ended (or null in the first year). */
export function when(sim, which) {
  const { year } = sim.sky(which), day = sim.day(which) % year, lived = Math.floor((sim.step(which) - 1) / 14400);
  return { day, year, winter: day >= STARTS && day < ENDS, to: (STARTS - day + year) % year, left: ENDS - day, since: ((day - ENDS + year) % year) < NEAR && lived > 30 ? (day - ENDS + year) % year : null, lived };
}

/** What a people lives off: { doing, lean }: where most of its time for food goes (if it does not lean, of the ways that last), and whether it leans on fruit and strange food, which run out. */
export function diet(sim, which, t) {
  const spent = sim.tribe(which, t)?.spent; if (!spent) return null; const all = [2, 3, 4, 5, 6, 7], sum = all.reduce((s, d) => s + spent[d], 0);
  return sum ? { doing: (all.sort((a, b) => spent[b] - spent[a]), (spent[5] + spent[7]) / sum >= LEAN ? all[0] : all.find(d => d !== 5 && d !== 7)), lean: (spent[5] + spent[7]) / sum >= LEAN } : null;
}
const LEAN = 0.4; // the same as in lab/src/winter.rs
/** Those of a people that are starving, freezing or parched right now. */
const worn = (sim, which, t) => sim.folk(which).filter(p => p.tribe === t && !p.carried && p.strength < 0.6).length;

/** Is a people badly off: in winter, by how many are failing. Before winter nothing tells it: who leaned on fruit lost a quarter or more in 4 of
 * 13 cases, the others in 6 of 25 (RULES 21, `lab winter 16`). */
const poorly = (sim, which, t, w) => w.winter ? worn(sim, which, t) * 3 >= sim.folk(which).filter(p => p.tribe === t).length : false;

/** What winters are like here, known from the first day: 'hard', 'mild', or '' if either may come. Below 6.6 degrees 13 of 31 winters took a quarter
 * of the people or more, above 8.5 none of 33 (`core/tests/winter.txt`, RULES 49). */
export function nature(sim, which) { const { winters } = sim.sky(which); return winters > 8.5 ? 'mild' : winters < 6.6 ? 'hard' : ''; }
const SAYS = { mild: 'Winters are mild on this land and seldom take anybody.', hard: 'Winters are hard on this land, and some of them take many.', '': 'On this land one winter may be mild and the next one hard.' };

export const WARM = 0.5; // from here on clothes take a third or more off the cold
/** How many of these peoples have warm clothes on. It counts: a cold body needs more food (RULES 20, core/tests/teaching.txt). */
export function clad(sim, which, tribes) {
  const own = sim.folk(which).filter(p => tribes.includes(p.tribe) && !p.carried), warm = new Set(sim.dressed(which).filter(d => d.warm >= WARM).map(d => d.who)), n = own.filter(p => warm.has(p.id)).length;
  return { n, of: own.length, text: !own.length ? '' : n * 5 >= own.length * 4 ? 'Most have warm clothes on.' : `${n ? `Only ${n} of ${own.length} who can walk ${n > 1 ? 'have' : 'has'}` : own.length > 1 ? `None of ${own.length} has` : 'They have no'} warm clothes on, and a cold body needs more food.` };
}

/** A line on how a people stands before winter, or in it. Nothing here is a promise. */
export function outlook(sim, which, t) {
  const w = when(sim, which), them = cap(words.tribe(t)), d = diet(sim, which, t), weak = worn(sim, which, t);
  if (w.winter) return weak ? `${weak} of ${words.tribe(t)} ${weak > 1 ? 'are' : 'is'} failing.` : `${them} are holding out for now.`;
  return !d ? '' : d.lean ? `${them} live mostly off fruit and odd things, and in winter hardly any fruit hangs.` : `${them} get much of their food by ${words.DOINGS[d.doing].like}, which goes on in winter${d.doing === 2 || d.doing === 6 ? ' unless the shore freezes' : d.doing === 3 || d.doing === 4 ? ' unless deep snow lies' : ''}.`;
}

/** The peoples still there, and those of them in danger while winter is near or here. */
export const alive = (sim, which) => { const folk = sim.folk(which); return sim.homes(which).map((_, t) => t).filter(t => folk.some(p => p.tribe === t)); };
export function danger(sim, which) { const w = when(sim, which); return w.winter || w.to <= NEAR ? alive(sim, which).filter(t => poorly(sim, which, t, w)) : []; }

/** The same for all who are left, in as few words as it takes. */
export function outlooks(sim, which) {
  const w = when(sim, which), all = alive(sim, which), poor = all.filter(t => poorly(sim, which, t, w)), good = all.filter(t => !poor.includes(t)), names = ts => cap(words.list(ts.map(words.tribe)));
  if (all.length < 2) return all.map(t => outlook(sim, which, t)).join('');
  if (w.winter) return `${poor.map(t => outlook(sim, which, t)).join(' ')}${good.length ? ` ${names(good)} are holding out for now.` : ''}${poor.length ? ' Grow puts food on the ground, even in snow.' : ''} ${clad(sim, which, all).text}`.trim();
  const few = clad(sim, which, all), hint = ` ${few.text}${few.n * 5 < few.of * 4 ? ' Praise whoever hangs something warm around their shoulders, and more will.' : ''}`;
  return `Grow makes food grow near a home, even in snow.${hint}`;
}

/** What a people lived on in the last days, and whether that goes back to you. */
export function fed(sim, which, t, w) {
  const all = sim.tribe(which, t); if (!all) return ''; const each = sim.fare(which, t)?.each ?? [], got = k => all.spent[k] * (each[k] ?? 0), eats = [2, 3, 4, 5, 6, 7].sort((a, b) => got(b) - got(a) || all.spent[b] - all.spent[a]), tried = [2, 3, 4, 5, 6, 7].sort((a, b) => all.spent[b] - all.spent[a])[0], d = eats[0]; if (!(all.spent[d] > 0)) return '';
  const best = sim.best(which, t, d), root = best.thing && sim.line(which, best.number).findLast(o => o.praised || o.carved || o.given || o.dreamt), home = sim.homes(which)[t], from = w.lived - (w.since ?? 0) - (ENDS - STARTS) - 5;
  const nearest = s => alive(sim, which).map(o => [Math.hypot(s.x - sim.homes(which)[o][0], s.z - sim.homes(which)[o][1]), o]).sort((a, b) => a[0] - b[0])[0][1];
  const grew = sim.signs(which).filter(s => s.act === 9 && s.step / 14400 >= from && Math.hypot(s.x - home[0], s.z - home[1]) < 16 && nearest(s) === t).length;
  const yours = [root ? `with a thing that goes back to what you ${root.given ? 'gave them' : root.dreamt ? 'sent in a dream' : root.carved ? 'carved' : 'praised'}` : all.yours[d] > 0.12 && 'which they like because of you', grew && `${root || all.yours[d] > 0.12 ? 'and ' : ''}you made food grow by their home ${grew === 1 ? 'once' : `${grew} times`}`].filter(Boolean);
  return { mine: yours.length > 0, text: `They lived mostly off ${words.DOINGS[d].like}${yours.length ? `, ${yours.join(', ')}` : ''}.${tried !== d && got(tried) < got(d) / 2 ? ` They tried ${words.DOINGS[tried].like} more often, and got little from it.` : ''}` };
}

/** The winter just past, people by people: [{ tribe, text, share }], the hardest hit first. The food is only told while it is fresh. */
export function account(sim, which) {
  const w = when(sim, which); if (w.since === null) return []; const from = w.lived - w.since - (ENDS - STARTS), tales = sim.tales(which);
  const gone = tales.filter(o => o.what === 5 && o.day >= from).map(o => { const k = toll(sim, which, o.tribe, w), why = words.causes(tales.filter(x => x.tribe === o.tribe && x.what === 1 && x.day >= from)); return { tribe: o.tribe, share: 0, text: `${cap(words.tribe(o.tribe))} went in with ${k.before} and are gone${why}.` }; });
  return gone.concat(alive(sim, which).map(t => { const k = toll(sim, which, t, w), f = w.since < 5 && fed(sim, which, t, w), more = [k.cold && `${k.cold} died of want`, k.old && `${k.old} died of old age`, k.hurt && `${k.hurt} died of wounds`, k.went && `${k.went} left`, k.born && `${k.born} ${k.born > 1 ? 'were' : 'was'} born`].filter(Boolean).join(', '); return { tribe: t, share: k.now / k.before, mine: f?.mine, fed: f?.text ?? '', text: k.young ? `${cap(words.tribe(t))} are new, ${k.now} of them.` : `${cap(words.tribe(t))} went in with ${k.before} and came out with ${k.now}${more ? ` (${more})` : ''}.` }; })).sort((a, b) => a.share - b.share);
}

/** What winter did: how many there were and are when it ended, from births and deaths. What happens in spring no longer changes it. */
export function toll(sim, which, t, w) {
  const end = w.lived - (w.since ?? 0), from = end - (ENDS - STARTS), now = sim.folk(which).filter(p => p.tribe === t).length, tales = sim.tales(which).filter(o => o.day >= from);
  const own = tales.filter(o => o.tribe === t), count = (all, what) => all.filter(o => o.what === what).length, left = all => all.filter(o => o.what === 9 && o.with === t).reduce((n, o) => n + o.work, 0), then = all => all.filter(o => o.day < end);
  const died = then(own).filter(o => o.what === 1), born = count(then(own), 0), went = left(then(tales)), before = now - count(own, 0) + count(own, 1) + left(tales);
  return { now: before + born - died.length - went, young: own.some(o => o.what === 9 || o.what === 18), went, before, born, cold: died.filter(o => o.with < 3).length, old: died.filter(o => o.with === 3).length, hurt: died.filter(o => o.with > 3).length };
}

/** News of the year: { key, tribe, worth, text }. */
export function news(sim, which) {
  const w = when(sim, which), out = [], all = alive(sim, which), n = Math.floor(sim.day(which) / w.year), poor = danger(sim, which), tribe = poor[0] ?? all[0]; if (!all.length) return out;
  if (!w.winter && w.to <= NEAR) out.push({ key: `winter-near${n}`, tribe, worth: nature(sim, which) === 'mild' ? 8 : 30, text: [`Winter comes ${days(w.to)}.`, ` ${SAYS[nature(sim, which)]}${nature(sim, which) === 'mild' ? '' : ` ${outlooks(sim, which)}`}`] });
  if (w.winter && w.left > 20) out.push({ key: `winter${n}`, tribe, worth: nature(sim, which) === 'mild' ? 8 : 30, text: ['Winter is here.', ` It lasts ${w.left} more days. ${nature(sim, which) === 'mild' ? SAYS.mild : outlooks(sim, which)}`] });
  // Counted by the winter that ended, because the year turns while this is still news.
  if (w.since !== null && w.since <= 8) { const each = account(sim, which), yours = each.find(o => o.mine && o.share > 0); out.push({ key: `winter-over${Math.floor((w.lived - w.since) / w.year)}`, tribe: each.find(o => all.includes(o.tribe)).tribe, worth: 31, text: ['Winter is over.', ` ${each.map(o => o.text + (o === yours ? ` ${o.fed}` : '')).join(' ')}`] }); }
  return out;
}

/** What stands beside the date, when there is something to say. */
export function sign(sim, which) { const w = when(sim, which); return w.winter ? w.left === 1 ? 'spring tomorrow' : `${w.left} days to spring` : w.to <= 45 ? `winter ${days(w.to)}` : ''; }
