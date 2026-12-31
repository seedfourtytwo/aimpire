// node gallery.js: runs 12 fresh free tribes and writes page/gallery.json: their best thing for each movement, every step that led to it, and which pieces it needs.
import fs from 'node:fs'; import { Tribe } from './tribe.js'; import { act } from './body.js'; import { S, N, copy, cells } from './physics.js';
const sum = o => o[0] + o[1] + o[2], code = o => { const ids = [...new Set(o.p)].filter(Boolean); let m = '', p = ''; for (let i = 0; i < N; i++) { m += o.m[i]; p += o.p[i] ? (ids.indexOf(o.p[i]) + 1).toString(36) : 0; } return [m.replace(/0+$/, ''), p.replace(/0+$/, '')]; };
// A piece is needed if the thing serves the body worse without it.
const idle = (o, move) => { const whole = sum(act(o, move).out); return [...new Set(o.p)].filter(Boolean).map(p => { const c = copy(o); for (let i = 0; i < N; i++) if (c.p[i] === p) c.m[i] = c.p[i] = 0; return whole - (cells(c) ? sum(act(c, move).out) : 0) > 0.02 ? 0 : 1; }).join(''); };
const tribes = [];
for (let seed = 1001; seed <= 1012; seed++) { const t = new Tribe(seed), from = []; for (let i = 0; i < 12000; i++) { if (i === 9600) from.push(...t.spent); t.step(); }
  tribes.push({ time: t.spent.map((v, k) => Math.round((v - from[k]) / 24)), best: [0, 1, 2, 3, 4, 5, 6].map(m => { const b = t.best(m); if (!b) return null; const line = []; for (let q = b; q; q = q.from ? t.things.get(q.from) : null) line.unshift([...code(q.o), q.move, +sum(q.out).toFixed(2)]); return { worth: +sum(b.out).toFixed(2), idle: idle(b.o, m), line }; }) }); }
fs.writeFileSync(new URL('./page/gallery.json', import.meta.url), '[\n' + tribes.map(t => JSON.stringify(t)).join(',\n') + '\n]\n');
const all = tribes.flatMap(t => t.best.map((b, m) => b && { m, l: b.line })).filter(Boolean); console.log('things', all.length, 'whose line was once used for another movement', all.filter(a => a.l.some(q => q[2] !== a.m)).length);
