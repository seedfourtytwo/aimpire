// What came of what you did. Every line here is measured in the simulator: who likes a doing because of you, how days are spent, what grew from what.
import * as words from './words.js';

const cap = s => s[0].toUpperCase() + s.slice(1), ago = n => n < 1 ? 'today' : n === 1 ? 'yesterday' : `${n} days ago`;
const part = v => v > 0.45 ? 'half their days' : v > 0.28 ? 'a third of their days' : v > 0.18 ? 'a fifth of their days' : v > 0.08 ? 'a tenth of their days' : 'hardly any time';

/** What you did that made a people feel as it does about a place: the newest act there that one of them took to be about the spot, with the
 * same feeling. Acts that were taken otherwise, or by another people only, don't count. Null if there is none. */
export function behind(signs, folk, t, spot) {
  const from = id => folk.find(p => p.id === id)?.tribe ?? t;
  return signs.findLast(s => s.act > 1 && Math.hypot(s.x - spot.x, s.z - spot.z) < 2.5 && s.read.some(r => r.about === 2 && r.feels > 0 === spot.feels > 0 && from(r.who) === t)) ?? null;
}

/** How long what you praised has been with a people: { days } since the first praise for it, and `outlived` if nobody alive anywhere was there for
 * the last. Null if no praise for it still counts. `tribe` as the simulator tells it, `folk` everybody. */
export function tradition(tribe, folk, doing, now) {
  if (!(tribe?.first[doing] >= 0)) return null;
  return { days: now - tribe.first[doing], since: Math.floor(now - tribe.last[doing]), outlived: folk.length > 0 && folk.every(p => p.age < Math.floor(now - tribe.last[doing])) };
}

/** Lines about what followed from your acts, the most striking first: { key, text, worth, tribe, who, work, doing, good }. */
export function because(sim, which, today, DAY) {
  const out = [], signs = sim.signs(which), folk = sim.folk(which), tales = sim.tales(which), all = sim.homes(which).map((_, t) => sim.tribe(which, t)), day = s => Math.floor(s.step / DAY);
  const share = all.map(t => { const sum = t?.spent.reduce((a, b) => a + b, 0) || 1; return [...t?.spent ?? []].map(v => v / sum); }), many = t => folk.filter(p => p.tribe === t).length, alive = t => many(t) > 0;
  for (const t of all.keys()) {
    if (!all[t] || !alive(t)) continue; const them = words.tribe(t), next = [...all.keys()].filter(o => o !== t && alive(o)).sort((a, b) => many(b) - many(a))[0], other = next === undefined ? '' : words.tribe(next);
    // A doing they took up, or left, because of you. `yours` is the part of the liking that came from you.
    for (let d = 0; d < share[t].length; d++) {
      const here = share[t][d], kept = all[t].yours[d] > 0.1 ? tradition(all[t], folk, d, sim.step(which) / DAY) : null;
      if (kept?.outlived && here >= 0.07) { out.push({ key: `handed${t}|${d}`, tribe: t, doing: d, good: true, worth: 9.8, text: `You praised ${words.DOINGS[d].like} among ${them}, last ${ago(kept.since)}. Nobody who lived then is alive. Those who came after still spend ${part(here)} on it, because their elders handed it down.` }); continue; }
      const mine = signs.filter(s => s.on !== null && s.tribe === t && s.doing === d && s.act < 2 && s.act === (all[t].yours[d] > 0 ? 0 : 1)), s = mine[0]; if (!s || Math.abs(all[t].yours[d]) < 0.1 || today - day(s) < 1 || today - day(s) > 120) continue;
      const there = next === undefined ? null : share[next][d], more = s.act === 0; if (more ? here < 0.1 || there !== null && here < there * 1.3 : there === null || here > there * 0.75) continue;
      out.push({ key: `habit${t}|${d}|${more}`, tribe: t, doing: d, good: more, worth: 6 + Math.abs(here - (there ?? 0)) * 8, text: `You ${more ? 'praised' : 'scolded'} ${words.name(s.on)} for ${words.DOINGS[d].like} ${ago(today - day(s))}. Now ${them} spend ${part(here)} on it${there === null ? '' : `, ${other} ${part(there).replace('their days', 'theirs')}`}.` });
    }
    const dead = signs.filter(s => s.act === 5 && s.tribe === t && s.on !== null), last = dead.at(-1);
    if (last) { const kids = tales.filter(o => o.what === 0 && o.with === last.on).map(o => o.who).filter(id => folk.some(p => p.id === id)), feel = all[t].trust; out.push({ key: `killed${last.on}`, tribe: t, good: false, act: 5, worth: 9.5, text: `You killed ${dead.length > 1 ? `${dead.length} of ${them}, the last was ${words.name(last.on)},` : words.name(last.on)} ${ago(today - day(last))}. ${feel < -0.4 ? `${cap(them)} fear you` : feel < -0.12 ? `${cap(them)} are wary of you` : `${cap(them)} seem to have forgiven you`}${kids.length ? `, and ${words.name(kids[0])} grows up without a parent` : ''}.` }); }
    const hurt = signs.findLast(s => s.act === 4 && s.tribe === t && s.on !== null); if (hurt && !last && all[t].trust < -0.12) out.push({ key: `hurt${t}`, tribe: t, good: false, act: 5, worth: 6, text: `You hurt ${words.name(hurt.on)} ${ago(today - day(hurt))}. ${cap(them)} ${all[t].trust < -0.4 ? 'fear you' : 'are wary of you'} now.` });
    for (const p of sim.spots(which, t)) { const s = behind(signs, folk, t, p); if (s && Math.abs(p.feels) > 0.2) out.push({ key: `spot${t}|${Math.round(p.x)}|${Math.round(p.z)}`, tribe: t, spot: p, good: p.feels > 0, worth: 4 + Math.abs(p.feels), text: `${cap(them)} ${p.feels > 0 ? 'are drawn to' : 'shun'} the place where you ${words.past(s)} ${ago(today - day(s))}.` }); }
  }
  for (const t of all.keys()) { const dead = alive(t) ? [] : tales.filter(o => o.what === 1 && o.tribe === t && o.god); if (dead.length) out.push({ key: `ended${t}`, tribe: t, good: false, act: 5, quiet: true, worth: 9, text: `You killed ${dead.length > 1 ? `${dead.length} of ${words.tribe(t)}` : `${words.name(dead[0].who)} of ${words.tribe(t)}`}${dead.length > 1 ? ', the last' : ''} ${ago(today - dead.at(-1).day)}. ${cap(words.tribe(t))} are gone now.` }); }
  // Inventions that go back to something you praised or carved. Several may; the count is of everybody and every step in between.
  const from = new Map();
  for (const o of tales.filter(o => o.what === 2)) { const line = sim.line(which, o.work), root = line.slice(1).findLast(w => w.praised || w.carved || w.given || w.dreamt); if (!root) continue; const f = from.get(root.work) ?? { root, steps: new Set(), makers: new Set() }; f.last = o; line.slice(0, line.findIndex(w => w.work === root.work)).forEach(w => { f.steps.add(w.work); f.makers.add(w.maker); }); from.set(root.work, f); }
  for (const { root, last, steps, makers } of from.values()) { const n = steps.size, m = makers.size; out.push({ key: `grew${root.work}|${[5, 20, 60].filter(k => n >= k).length}`, tribe: last.tribe, who: last.who, work: last.work, doing: last.with, good: true, worth: 7 + Math.min(2, n / 4), text: `${root.given ? 'You shaped a thing for them' : root.dreamt ? `You sent ${words.name(root.maker)} a dream` : `You ${root.carved ? 'carved' : 'praised'} what ${words.name(root.maker)} made`} ${ago(today - root.day)}. ${n} change${n > 1 ? 's' : ''} by ${m} ${m > 1 ? 'people' : 'person'} later, ${words.name(last.who)} made ${sim.best(which, last.tribe, last.with).number === last.work ? `the best thing ${words.DOINGS[last.with].plain} ${words.tribe(last.tribe)} ever had` : `something better ${words.DOINGS[last.with].plain} than ${words.tribe(last.tribe)} had before`}.` }); }
  // Those you touched once: how their life went on.
  const seen = new Set();
  for (const s of signs.filter(s => s.on !== null && s.act !== 5).reverse()) {
    if (seen.has(s.on) || today - day(s) < 2) continue; seen.add(s.on); const p = folk.find(q => q.id === s.on), end = tales.find(o => o.what === 1 && o.who === s.on); if (!p && !end || end?.god) continue;
    const own = tales.filter(o => o.what === 0 && o.with === s.on), kids = own.filter(o => end || o.day >= day(s)).length, left = own.filter(o => folk.some(q => q.id === o.who)).map(o => words.name(o.who)), did = words.past(s).split(' ')[0] === 'picked' ? `picked ${words.name(s.on)} up` : words.past(s); if (p && !kids && s.act !== 3) continue;
    out.push({ key: `life${s.on}|${!!p}|${end ? '' : kids}`, old: end && today - end.day > 4, tribe: s.tribe, who: p ? s.on : undefined, good: ![1, 4].includes(s.act), act: s.act === 3 ? 3 : s.act === 2 ? 2 : undefined, doing: s.doing, worth: end ? 7.5 - (today - end.day) * 0.2 : 4 + kids, text: end ? `${words.name(s.on)} died ${words.cause([end])} ${ago(today - end.day)}. You ${did.replace(words.name(s.on), 'them')} ${ago(today - day(s))}.${left.length ? ` ${words.list(left)} ${left.length > 1 ? 'are' : 'is'} left of the family.` : ''}` : `You ${did} ${ago(today - day(s))}. They are ${p.age} days old now${kids ? ` and had ${kids === 1 ? 'a child' : `${kids} children`} since` : ''}.` });
  }
  // What each people thinks you want.
  for (const t of all.keys()) for (const b of alive(t) ? sim.creed(which, t).filter(b => b.god && Math.abs(b.how) > 0.15).slice(0, 2) : []) out.push({ key: `creed${t}|${b.doing}|${b.how > 0}`, tribe: t, doing: b.doing, good: b.how > 0, worth: 6.5 + b.many / 14, text: `${b.many} of ${words.tribe(t)} believe${b.many === 1 ? 's' : ''} ${words.belief(b)}.` });
  // Acts nothing has come of yet: at least how they were taken.
  if (out.length < 4) for (const s of signs.filter(s => s.act > 1 && s.read.length).slice(-3).reverse()) { const text = words.sign(s); if (text) out.push({ key: `sign${s.step}`, tribe: s.tribe, spot: s, good: s.read[0].feels > 0, worth: 3, quiet: true, text: `${cap(ago(today - day(s)))}: ${text}` }); }
  return out.sort((a, b) => b.worth - a.worth).filter((o, i, all) => all.findIndex(q => q.text === o.text) === i);
}
