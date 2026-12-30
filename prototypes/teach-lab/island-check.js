// Plays the island without a screen. node island-check.js [islands] [first seed - 1] ['{"crop":20}' to try other rules]
// Compares no god, a careful teacher who stays or leaves after 12 years, the same with stones, and a god who only praises cutting wood.
import { fork } from 'node:child_process'; import { cpus } from 'node:os'; import { Island, ACTS, YEAR, RULES } from './island.js';
const N = +(process.argv[2] || 12), FROM = +(process.argv[3] || 0), YEARS = 30; Object.assign(RULES, JSON.parse(process.argv[4] || '{}'));
const good = [[2, 5], [0, 1, 3], [2], [1, 4]], wood = [[3], [3], [3], [3]], WAYS = { 'no god': [null], 'teacher stays': [good, 30], 'teacher leaves': [good, 12], 'leaves stones': [good, 12, 1], woodcutter: [wood, 12] };
function play(seed, [plan, taught, stones]) { const w = new Island(seed), pop = []; let sum = 0;
  for (let i = 1; i <= YEARS * YEAR * 10; i++) { w.step(0.1); sum += w.people.length;
    if (plan && w.year < taught && i % 40 === 0) { const p = w.people.find(q => q.last && !q.last.praised && q.last.ok && plan[w.season].includes(q.last.a)); if (p) { w.touch(p, 1); if (stones && w.stones.length < 4 && !w.stones.some(s => s.m.a === p.last.a && s.s === p.last.s)) w.carve(p); } }
    if (i === 3000) { const s = w.save(); if (Island.load(s).save() !== s) throw Error('a saved island does not come back the same'); }
    if (i % (YEAR * 50) === 0) pop.push(w.people.length); if (!w.people.length) break; }
  while (pop.length < 6) pop.push(0); return { pop, avg: sum / (YEARS * YEAR * 10), h: w.habits(), soil: w.soilCap, forest: w.forest }; }
if (process.send) process.on('message', j => process.send({ ...j, r: play(j.seed, WAYS[j.k]) }));
else { const jobs = Object.keys(WAYS).flatMap(k => Array.from({ length: N }, (_, i) => ({ k, seed: FROM + i + 1 }))), res = {};
  await Promise.all(cpus().map(() => new Promise(done => { const c = fork(process.argv[1], process.argv.slice(2)), next = () => { const j = jobs.shift(); if (j) c.send(j); else { c.kill(); done(); } }; c.on('message', m => { (res[m.k] ||= []).push(m.r); next(); }); next(); })));
  const mean = a => a.reduce((x, y) => x + y, 0) / a.length, med = a => [...a].sort((x, y) => x - y)[a.length >> 1];
  for (const k in WAYS) { const rs = res[k], al = rs.filter(r => r.pop[5]); console.log(k.padEnd(15), `alive ${al.length}/${N}`, '| people every 5 years', rs[0].pop.map((_, i) => String(med(rs.map(r => r.pop[i]))).padStart(2)).join(' '), '| average', mean(rs.map(r => r.avg)).toFixed(1), '| forest', med(rs.map(r => r.forest)).toFixed(2), '|', al.length ? ACTS.map((a, i) => a + ' ' + (100 * mean(al.map(r => r.h[i]))).toFixed(0)).join(' ') : ''); } }
