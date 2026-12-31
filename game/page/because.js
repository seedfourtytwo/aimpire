// What came of what you did. Every line here is measured in the simulator: who likes a doing because of you, how days are spent, what grew from what.
import * as words from './words.js';

const cap = s => s[0].toUpperCase() + s.slice(1), ago = n => n < 1 ? 'today' : n === 1 ? 'yesterday' : `${n} days ago`;
const part = v => v > 0.45 ? 'half their days' : v > 0.28 ? 'a third of their days' : v > 0.18 ? 'a fifth of their days' : v > 0.08 ? 'a tenth of their days' : 'hardly any time';

/** Lines about what followed from your acts, the most striking first: { key, text, worth, tribe, who, work, doing, good }. */
export function because(sim, which, today, DAY) {
  const out = [], signs = sim.signs(which), folk = sim.folk(which), tales = sim.tales(which), all = sim.homes(which).map((_, t) => sim.tribe(which, t)), day = s => Math.floor(s.step / DAY);
  const share = all.map(t => { const sum = t?.spent.reduce((a, b) => a + b, 0) || 1; return [...t?.spent ?? []].map(v => v / sum); }), alive = t => folk.some(p => p.tribe === t);
  for (const t of [0, 1]) {
    if (!all[t] || !alive(t)) continue; const them = words.tribe(t), other = words.tribe(1 - t);
    // A doing they took up, or left, because of you. `yours` is the part of the liking that came from you.
    for (let d = 0; d < share[t].length; d++) {
      const mine = signs.filter(s => s.on !== null && s.tribe === t && s.doing === d && s.act < 2 && s.act === (all[t].yours[d] > 0 ? 0 : 1)), s = mine[0]; if (!s || Math.abs(all[t].yours[d]) < 0.1 || today - day(s) < 1) continue;
      const here = share[t][d], there = alive(1 - t) ? share[1 - t][d] : null, more = s.act === 0; if (more ? here < 0.1 || there !== null && here < there * 1.3 : there === null || here > there * 0.75) continue;
      out.push({ key: `habit${t}|${d}|${more}`, tribe: t, doing: d, good: more, worth: 6 + Math.abs(here - (there ?? 0)) * 8, text: `You ${more ? 'praised' : 'scolded'} ${words.name(s.on)} for ${words.DOINGS[d].like} ${ago(today - day(s))}. Now ${them} spend ${part(here)} on it${there === null ? '' : `, ${other} ${part(there).replace('their days', 'theirs')}`}.` });
    }
    const dead = signs.filter(s => s.act === 5 && s.tribe === t && s.on !== null), last = dead.at(-1);
    if (last) { const kids = tales.filter(o => o.what === 0 && o.with === last.on).map(o => o.who).filter(id => folk.some(p => p.id === id)), feel = all[t].trust; out.push({ key: `killed${last.on}`, tribe: t, good: false, act: 5, worth: 9.5, text: `You killed ${dead.length > 1 ? `${dead.length} of ${them}, the last was ${words.name(last.on)},` : words.name(last.on)} ${ago(today - day(last))}. ${feel < -0.4 ? `${cap(them)} fear you` : feel < -0.12 ? `${cap(them)} are wary of you` : `${cap(them)} seem to have forgiven you`}${kids.length ? `, and ${words.name(kids[0])} grows up without a parent` : ''}.` }); }
    const hurt = signs.findLast(s => s.act === 4 && s.tribe === t && s.on !== null); if (hurt && !last && all[t].trust < -0.12) out.push({ key: `hurt${t}`, tribe: t, good: false, act: 5, worth: 6, text: `You hurt ${words.name(hurt.on)} ${ago(today - day(hurt))}. ${cap(them)} ${all[t].trust < -0.4 ? 'fear you' : 'are wary of you'} now.` });
    for (const p of sim.spots(which, t)) { const s = signs.findLast(q => Math.hypot(q.x - p.x, q.z - p.z) < 2.5 && q.act > 1); if (s && Math.abs(p.feels) > 0.2) out.push({ key: `spot${t}|${Math.round(p.x)}|${Math.round(p.z)}`, tribe: t, spot: p, good: p.feels > 0, worth: 4 + Math.abs(p.feels), text: `${cap(them)} ${p.feels > 0 ? 'are drawn to' : 'shun'} the place where you ${words.past(s)} ${ago(today - day(s))}.` }); }
  }
  // Inventions that go back to something you praised or carved.
  const from = new Map();
  for (const o of tales.filter(o => o.what === 2)) { const line = sim.line(which, o.work), root = line.slice(1).findLast(w => w.praised || w.carved); if (root) from.set(root.work, { root, last: o, n: line.findIndex(w => w.work === root.work), makers: new Set(line.map(w => w.maker)).size }); }
  for (const { root, last, n, makers } of from.values()) out.push({ key: `grew${root.work}|${last.work}`, tribe: last.tribe, who: last.who, work: last.work, doing: last.with, good: true, worth: 7 + Math.min(2, n / 4), text: `You ${root.carved ? 'carved' : 'praised'} what ${words.name(root.maker)} made ${ago(today - root.day)}. ${n} step${n > 1 ? 's' : ''} and ${makers} ${makers > 1 ? 'people' : 'person'} later, ${words.name(last.who)} has the best thing ${words.DOINGS[last.with].plain} ${words.tribe(last.tribe)} ever had.` });
  // Those you healed.
  const seen = new Set();
  for (const s of signs.filter(s => s.act === 3 && s.on !== null).reverse()) {
    if (seen.has(s.on) || today - day(s) < 3) continue; seen.add(s.on); const p = folk.find(q => q.id === s.on), kids = tales.filter(o => o.what === 0 && o.with === s.on && o.day >= day(s)).length, end = tales.find(o => o.what === 1 && o.who === s.on); if (!p && !end || end?.god) continue;
    out.push({ key: `healed${s.on}|${!!p}|${kids}`, tribe: s.tribe, who: p ? s.on : undefined, good: true, act: 3, worth: 5 + kids, text: `You healed ${words.name(s.on)} ${ago(today - day(s))}. ${p ? `They are ${p.age} days old now` : `They lived ${Math.max(0, end.day - day(s))} days more`}${kids ? ` and had ${kids === 1 ? 'a child' : `${kids} children`} since` : ''}.` });
  }
  return out.sort((a, b) => b.worth - a.worth);
}
