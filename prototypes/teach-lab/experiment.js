// node experiment.js [seeds] [first seed - 1]  ->  runs every simulated player on the same valleys, prints a summary, writes results.json
import { fork } from 'node:child_process'; import { writeFileSync } from 'node:fs'; import { cpus } from 'node:os';
import { run, TEACHERS, ACTS } from './valley.js';
const rainGap = (people, see) => people.reduce((q, p) => { const x = see(p), a = x.slice(), b = x.slice(); a[4] = 1; b[4] = 0; return q + p.mind.think(a).p[6] - p.mind.think(b).p[6]; }, 0) / people.length;
if (process.send) process.on('message', j => process.send({ ...j, r: run({ seed: j.real, teacher: TEACHERS[j.t], opt: j.opt, probe: rainGap }) }));
else {
  const SEEDS = +(process.argv[2] || 20), FROM = +(process.argv[3] || 0), jobs = [], res = {};
  const add = (name, t, opt = {}) => { res[name] = []; for (let seed = 1; seed <= SEEDS; seed++) jobs.push({ name, t, opt, seed, real: seed + FROM }); };
  for (const t of Object.keys(TEACHERS)) add(t, t);
  add('farmer+stones', 'farmer', { stones: 4 }); add('keeper+stones', 'keeper', { stones: 4 });
  add('farmer, nobody copies', 'farmer', { copy: 0 }); add('farmer, no memories at night', 'farmer', { dream: 0 });
  await Promise.all(cpus().map(() => new Promise(done => { const c = fork(process.argv[1]); const next = () => { const j = jobs.shift(); if (j) c.send(j); else { c.kill(); done(); } };
    c.on('message', m => { res[m.name][m.seed - 1] = m.r; next(); }); next(); })));
  const med = a => { a = a.sort((x, y) => x - y); return a.length ? a[a.length >> 1] : NaN; }, F = (x, d = 2) => x.toFixed(d);
  for (const [k, rs] of Object.entries(res)) for (const y of [20, 40, 60]) { const L = rs.map(r => r.log[y - 1]).filter(Boolean), g = f => med(L.map(f));
    console.log(k.padEnd(28), y, `alive ${L.length}/${SEEDS}`); if (L.length) console.log('   pop', g(l => l.n), 'forest', F(g(l => l.forest)), 'soilCap', F(g(l => l.soilCap)), 'huts', F(g(l => l.huts), 0), '| spring field', F(g(l => l.spring[2])), 'spring plant', F(g(l => l.spring[5])), 'rain->dance', F(g(l => l.rainy)), '|', ACTS.map((a, i) => a + ' ' + F(100 * g(l => l.did[i]), 0)).join(' ')); }
  // Could a stranger tell who the teacher was just from the land and habits in year 20? (leave-one-out, nearest average; tribes that died out are left out and counted)
  for (const [label, vec] of [['land only', l => [l.forest, l.soilCap, l.fish, Math.log(l.huts) / 4]], ['land and habits', l => [l.forest, l.soilCap, l.fish, Math.log(l.huts) / 4, ...l.did]]]) for (const y of [20, 60]) {
    const names = ['none', 'farmer', 'fisher', 'builder', 'keeper'], P = names.flatMap(k => res[k].map(r => r.log[y - 1]).filter(Boolean).map(l => ({ k, v: vec(l) })));
    let ok = 0; for (const p of P) { let b = [1e9]; for (const k of names) { const C = P.filter(q => q.k === k && q !== p); if (!C.length) continue; const d = p.v.reduce((s, x, i) => s + (x - C.reduce((a, q) => a + q.v[i], 0) / C.length) ** 2, 0); if (d < b[0]) b = [d, k]; } ok += b[1] === p.k; }
    console.log(`guess the teacher, ${label}, year ${y}: ${ok}/${P.length} (blind guess ${F(P.length / 5, 0)})`); }
  console.log('numbers in one mind', res.none.find(r => r.size)?.size, '| lessons given', med(res.farmer.map(r => r.lessons)));
  const t = performance.now(), r = run({ seed: 1 }), dec = r.log.reduce((a, l) => a + l.n * 32, 0); console.log('ms per person-turn, all learning included', F((performance.now() - t) / dec, 3));
  writeFileSync('results.json', JSON.stringify(Object.fromEntries(Object.entries(res).map(([k, rs]) => [k, rs.map(r => r.log.map(l => [l.n, +F(l.forest, 3), +F(l.soilCap, 3), +F(l.spring[2], 3), +F(l.spring[5], 3)]))]))));
}
