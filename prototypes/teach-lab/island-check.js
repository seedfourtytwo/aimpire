// Plays the island without a screen: does it survive, does a good hand differ from none, does saving keep everything?
import { Island, ACTS, YEAR } from './island.js';
const good = [[2, 5], [3, 1], [2], [1, 4]], bad = [[3], [3], [3], [3]];
function play(seed, plan, stones, years = 30, taught = 12) { let w = new Island(seed), out = [];
  for (let i = 0; i < years * YEAR * 10; i++) { w.step(0.1);
    if (plan && w.year < taught && i % 40 === 0) { const p = w.people.find(q => q.last && !q.last.praised && q.last.ok && plan[w.season].includes(q.last.a)); if (p) { w.touch(p, 1); if (stones && w.stones.length < 4 && !w.stones.some(s => s.m.a === p.last.a)) w.carve(p); } }
    if (i === 3000) { const s = w.save(); const a = Island.load(s).save(); if (a !== s) throw Error('a saved island does not come back the same'); }
    if ((i + 1) % (YEAR * 10) === 0 && [3, 6, 12, 20, 30].includes(Math.round(w.t / YEAR))) out.push(`${w.people.length}p/${w.homes}h/${(100 * w.forest).toFixed(0)}%`); }
  return { out, h: w.habits(), n: w.people.length, soil: w.soilCap }; }
const only = process.argv[2];
const med = a => a.sort((x, y) => x - y)[a.length >> 1];
for (const [k, plan, st] of [['no god', null], ['good hand', good], ['good + stones', good, 1], ['woodcutter', bad, 1]]) { if (only && only !== k) continue; const rs = []; for (let s = 1; s <= 12; s++) rs.push(play(s, plan, st));
  console.log(k.padEnd(14), [0, 1, 2, 3, 4].map(i => med(rs.map(r => +(r.out[i] || '0').split('p')[0]))).join(' -> '), 'people |', rs.filter(r => r.n).length, 'of 12 alive | first:', rs[0].out.join('  '), '| soil', med(rs.map(r => r.soil)).toFixed(2), '|', ACTS.map((a, i) => a + (100 * rs.reduce((q, r) => q + r.h[i], 0) / (rs.filter(r => r.n).length || 1)).toFixed(0)).join(' ')); }
