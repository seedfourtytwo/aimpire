// Plays the beginning without a screen. node dawn-check.js [islands] [first seed - 1] ['{"touch":0.4}' to try other rules]
// Compares nobody watching, a god who only praises near misses and successes, and one who also points at things. Also checks saving.
import { fork } from 'node:child_process'; import { cpus } from 'node:os'; import { Island, FIRSTS, NEEDS, PLACES, YEAR, RULES } from './dawn.js';
const N = +(process.argv[2] || 12), FROM = +(process.argv[3] || 0), YEARS = 10; Object.assign(RULES, JSON.parse(process.argv[4] || '{}')); const WAYS = ['no god', 'praise', 'praise + hints'];
function play(seed, k) { const w = new Island(seed), at = {}, pop = []; let lost = 0, seen = 0;
  for (let i = 1; i <= YEARS * YEAR * 10; i++) { w.step(0.1); for (const e of w.events) if (e.id > seen) { seen = e.id; if (e.kind === 'breakthrough') at[e.key] = w.t / YEAR; if (e.kind === 'lost') lost++; }
    if (k !== 'no god' && i % 40 === 0) { const p = w.people.find(q => q.last && !q.last.touched && w.t - q.last.t < 4 && (q.last.kind === 'some' || (q.last.kind === 'good' && (q.know[q.last.a] || 0) < 0.7))); if (p) w.touch(p, 1); }
    if (k === 'praise + hints' && i % 200 === 0) { const next = w.aim(); if (next) { const [a, b] = next, n = w.people.length, cx = w.people.reduce((q, p) => q + p.x, 0) / n, cz = w.people.reduce((q, p) => q + p.z, 0) / n, fixed = [3, 4, 5, 6], [mv, st] = fixed.includes(b) ? [a, b] : fixed.includes(a) ? [b, a] : [a, b];
        const near = l => [...l].sort((p, q) => Math.hypot(p[0] - cx, p[1] - cz) - Math.hypot(q[0] - cx, q[1] - cz))[0]; if (fixed.includes(st)) w.drop(mv, ...near(st === 4 ? w.trees.filter(t => t.g > 0.6).map(t => [t.x, t.z]) : PLACES[st])); else { w.drop(mv, cx, cz); w.drop(st, cx + 1, cz); } } }
    if (i === 3000) { const s = w.save(); if (Island.load(s).save() !== s) throw Error('a saved island does not come back the same'); }
    if (i % (YEAR * 20) === 0) pop.push(w.people.length); if (!w.people.length) break; }
  while (pop.length < 5) pop.push(0); return { at, pop, lost, size: 0 }; }
if (process.send) process.on('message', j => process.send({ ...j, r: play(j.seed, j.k) }));
else { const jobs = WAYS.flatMap(k => Array.from({ length: N }, (_, i) => ({ k, seed: FROM + i + 1 }))), res = {};
  await Promise.all(cpus().map(() => new Promise(done => { const c = fork(process.argv[1], process.argv.slice(2)), next = () => { const j = jobs.shift(); if (j) c.send(j); else { c.kill(); done(); } }; c.on('message', m => { (res[m.k] ||= []).push(m.r); next(); }); next(); })));
  const med = a => [...a].sort((x, y) => x - y)[a.length >> 1]; for (const k of WAYS) { const rs = res[k]; console.log(k.padEnd(15), `alive ${rs.filter(r => r.pop[4]).length}/${N}`, 'people', rs[0].pop.map((_, i) => med(rs.map(r => r.pop[i]))).join(' '), '| found by year 1, 3, 10:', [1, 3, 10].map(y => (rs.reduce((q, r) => q + Object.values(r.at).filter(t => t <= y).length, 0) / N).toFixed(1)).join(' '), '| lost', rs.reduce((q, r) => q + r.lost, 0), '|', Object.keys(FIRSTS).map(f => { const t = rs.map(r => r.at[f]).filter(v => v); return `${f} ${t.length}${t.length ? '@' + med(t).toFixed(1) : ''}`; }).join(' ')); } }
