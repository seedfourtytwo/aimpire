// node check.js [tribes] [first seed] [json out] [which setups, as a pattern]: do the brains out-invent blind trial and error, and what does inventing depend on?
import { fork } from 'node:child_process'; import { writeFileSync } from 'node:fs'; import { Tribe, edit, rng } from './tribe.js'; import { act, MOVES } from './body.js'; import { empty } from './physics.js';
const TRIES = 9000, sum = o => o[0] + o[1] + o[2], T = o => ({ brain: 'tinker', ...o });
const ALL = {
  'new brains': T({}), 'needs decide, changes are blind': T({ blindchange: true, recall: true }), // same but for one thing: who picks the change
  'any movement, brains change': T({ anymove: true }), 'any movement, blind changes': T({ anymove: true, blindchange: true, recall: true }),
  'first brains': {}, 'guess the outcome instead': T({ goal: 'outcome' }), 'count wins, not their size': T({ goal: 'often' }),
  'never build on old things': T({ build: false }), 'never copy each other': T({ copy: false }), 'random piles': { brain: false, build: false } };
const pick = new RegExp(process.argv[5] || '.'), WAYS = Object.keys(ALL).filter(k => pick.test(k));
const run = (seed, w) => { const t = new Tribe(seed, ALL[w]); for (let i = 0; i < TRIES; i++) t.step(); return { best: MOVES.map((_, m) => { const b = t.best(m); return b ? sum(b.out) : 0; }), dire: t.want.map(v => v / TRIES) }; };
if (process.send) process.on('message', j => process.send({ ...j, r: run(j.seed, j.w) }));
else { const n = +(process.argv[2] || 24), from = +(process.argv[3] || 2001), jobs = WAYS.flatMap(w => Array.from({ length: n }, (_, i) => ({ w, seed: from + i }))), R = {};
  await Promise.all([1, 2, 3, 4].map(() => new Promise(done => { const c = fork(process.argv[1]), next = () => { const j = jobs.shift(); j ? c.send(j) : (c.kill(), done()); }; c.on('message', m => { (R[m.w] ||= []).push(m.r); next(); }); next(); })));
  const mean = l => l.reduce((a, b) => a + b, 0) / l.length, se = l => Math.sqrt(mean(l.map(v => (v - mean(l)) ** 2)) / (l.length - 1)), f = v => v.toFixed(2), G = rng(9), natural = MOVES.map(() => 0); for (let i = 0; i < 20000; i++) { const o = edit(empty(), G).o; MOVES.forEach((_, m) => { natural[m] = Math.max(natural[m], sum(act(o, m).out)); }); }
  console.log('best single natural piece'.padEnd(34), f(natural.reduce((a, b) => a + b)), '|', natural.map(f).join(' '));
  for (const w of WAYS) { const all = R[w].map(r => r.best.reduce((a, b) => a + b)), rest = R[w].map(r => r.best.slice(0, 6).reduce((a, b) => a + b)); console.log(w.padEnd(34), f(mean(all)), '±', f(se(all)), '| without the shallows', f(mean(rest)), '±', f(se(rest)), '|', MOVES.map((_, m) => f(mean(R[w].map(r => r.best[m])))).join(' '), '| dire need', [0, 1, 2].map(i => f(mean(R[w].map(r => r.dire[i])))).join(' ')); }
  if (process.argv[4]) writeFileSync(process.argv[4], JSON.stringify(R)); }
