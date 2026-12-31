// Do events come out of the weather by themselves, do they answer to the dials, and does the land survive? Usage: node land-check.js islands years [worlds, comma separated]. Run several at once to save time.
import { makeLand, day, YEAR } from './land.js';
const n = +process.argv[2] || 12, years = +process.argv[3] || 30, kinds = ['storm', 'flood', 'drought', 'wildfire', 'slide', 'frost', 'quake', 'lava'];
console.log('Events per 10 years, middle of', n, 'islands,', years, 'years each'); console.log('world'.padEnd(20), kinds.map(k => k.padStart(9)).join(''), '   plants  soil lost%  same day-list?');
const mid = a => a.sort((x, y) => x - y)[a.length >> 1]; let ms = 0, days = 0;
const only = process.argv[4]?.split(',');
for (const [name, d] of [['like Earth', {}], ['dry', { rain: 0.5 }], ['wet', { rain: 2 }], ['hot', { warmth: 10 }], ['cold', { warmth: -9 }], ['calm', { temper: 0.2 }], ['wild', { temper: 2.2 }], ['heavy', { gravity: 1.9 }], ['restless', { fire: 3 }], ['no seasons', { seasons: 0 }]].filter(w => !only || only.includes(w[0]))) {
  const c = kinds.map(() => []), pl = [], so = [], first = new Set(); for (let s = 1; s <= n; s++) { const L = makeLand(s + 100, d); let s0 = 0; for (const i of L.order) s0 += L.soil[i]; const t0 = performance.now(); for (let k = 0; k < years * YEAR; k++) day(L); ms += performance.now() - t0; days += years * YEAR; kinds.forEach((k, i) => c[i].push(L.news.filter(e => e.id === k).length * 10 / years)); let s1 = 0; for (const i of L.order) s1 += L.soil[i]; pl.push(L.now.plant); so.push(100 * (1 - s1 / s0)); first.add(L.news.slice(0, 5).map(e => e.id + e.day).join()); }
  console.log(name.padEnd(20), c.map(a => mid(a).toFixed(1).padStart(9)).join(''), '  ', mid(pl).toFixed(2), '    ', mid(so).toFixed(0).padStart(4), '      ', first.size === n ? 'all differ' : 'repeats'); }
console.log(`One day of land: ${(ms / days).toFixed(3)} thousandths of a second.`);
