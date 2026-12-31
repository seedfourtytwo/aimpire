// Is the matter believable? Part 1: known facts, none of them written into the laws. Part 2: thousands of random mixes that must obey hard limits. Part 3: variety and speed.
import { BLOCKS, B, rng, makeWorld, EARTH } from './blocks.js';
import { feel, dry, mass, scale, copy, parts } from './matter.js';
import { pass, LAWS } from './laws.js';
import { mix, pound, soak, wash, heat, wait, fireHeat, FIRES } from './hands.js';
import { NATURE } from './nature.js';
const N = Object.fromEntries(Object.entries(NATURE).map(([k, v]) => [k, v.make]));
let bad = 0; const f1 = v => typeof v === 'number' ? +v.toFixed(2) : v;
const ok = (name, pass, got) => { if (!pass) bad++; console.log(`${pass ? 'ok  ' : 'FAIL'} ${name}${got !== undefined ? '  [' + (Array.isArray(got) ? got.map(f1).join(', ') : f1(got)) + ']' : ''}`); };
const covered = { air: 0.08 }, fire = (a, k, o = {}) => heat(a, { ...FIRES[k], ...o }), F = t => feel(t);

const char = fire(N.wood(), 'camp', covered).t, cf = F(char), wf = F(N.wood());
ok('wood burned in the open leaves a little ash', dry(fire(N.wood(), 'camp', { h: 12 }).t) < 0.06, dry(fire(N.wood(), 'camp', { h: 12 }).t));
ok('wood heated without air leaves light black fuel that burns better', cf.burns > wf.burns + 0.2 && dry(char) < 0.45 && dry(char) > 0.15, [wf.burns, cf.burns, dry(char)]);
const hot = [fireHeat(N.wood()), fireHeat(char), fireHeat(char, { blown: 1, walls: 1 })]; ok('fires: wood below 850, charcoal hotter, blown and walled above 1250', hot[0] < 850 && hot[0] > 600 && hot[1] > hot[0] && hot[2] > 1250 && hot[2] < 1500, hot);
const cl = N.clay(), pot = fire(cl, 'camp').t; ok('wet clay takes a shape; fired clay is hard, brittle and does not soften in water', F(cl).shape > 0.6 && F(pot).hard > 2.5 && F(pot).tough < 0.3 && F(soak(pot)).shape < 0.1, [F(cl).shape, F(pot).hard, F(pot).tough]);
const dried = fire(cl, 'sun', { h: 72 }).t; ok('sun-dried clay turns back to mud, unlike fired clay', F(dried).hard < F(pot).hard * 0.6 && F(soak(dried)).shape > 0.5, [F(dried).hard, F(soak(dried)).shape]);
const hotpot = fire(cl, 'blown').t; ok('a hotter fire makes harder pots', F(hotpot).hard > F(pot).hard + 0.5, [F(pot).hard, F(hotpot).hard]);
ok('flint gives a better edge than granite, and granite is tougher', F(N.flint()).edge > 0.8 && F(N.granite()).edge < 0.2 && F(N.granite()).tough > F(N.flint()).tough * 1.5, [F(N.flint()).edge, F(N.granite()).edge]);
const ore = pound(N.greenstone()), sm = fire(mix(ore, scale(char, 0.6 / dry(char) * 0.6)), 'furnace', covered); ok('green stone and charcoal in a furnace give red metal', sm.bead && sm.bead.s[B.red] > 0.25, sm.bead && [sm.bead.s[B.red], F(sm.bead).hard]);
ok('the same ore without charcoal gives none', !fire(ore, 'furnace', covered).bead);
ok('a campfire is not hot enough to run it out', !fire(mix(ore, scale(char, 1)), 'camp', covered).bead);
const tin = fire(mix(pound(N.blacksand()), scale(char, 1)), 'furnace', covered).bead, cu = sm.bead, br = heat(mix(cu, scale(tin, 0.13 * dry(cu) / dry(tin))), { T: 1150, air: 0.05 }); const bt = br.bead || br.t;
ok('a little pale metal makes red metal much harder and still tough', F(bt).hard > F(cu).hard + 2 && F(bt).tough > 0.6, [F(cu).hard, F(bt).hard, F(bt).tough]);
const half = heat(mix(cu, scale(tin, dry(cu) / dry(tin))), { T: 1150, air: 0.05 }), ht = half.bead || half.t; ok('half and half is brittle', F(ht).tough < 0.35, [F(ht).hard, F(ht).tough]);
const fe = pound(N.redearth()), bl = fire(mix(fe, scale(char, 1.5)), 'furnace', covered), feP = parts(bl.bead || bl.t); ok('red earth gives grey metal only in a furnace, not in a blown campfire', feP.bare[B.grey] > 0.3 && parts(fire(mix(fe, scale(char, 1.5)), 'camp', covered).t).bare[B.grey] < 0.01, [feP.bare[B.grey], F(bl.bead || bl.t).hard]);
{ const g = NATURE.flint.make(); const st = copy(g); st.s.fill(0); st.s[B.grey] = 1; const plain = F(st).hard; st.s[B.ember] = 0.009; st.carb = 0.009; st.T = 900; const slow = heat(st, { T: 900, h: 0.25, air: 0 }).t, fast = heat(st, { T: 900, h: 0.25, air: 0, dunk: true }).t; ok('grey metal with a trace of ember is harder, and harder still cooled in water, but less tough', F(slow).hard > plain + 1 && F(fast).hard > F(slow).hard + 0.8 && F(fast).tough < F(slow).tough, [plain, F(slow).hard, F(fast).hard, F(fast).tough]); }
const ash = scale(fire(N.wood(), 'camp', { h: 12 }).t, 40), lye = wash(ash)[1], potash = fire(lye, 'beside', { h: 24 }).t; ok('water through ash carries off a salt', dry(potash) > 0.1 && potash.s[B.salt] / dry(potash) > 0.9, dry(potash));
const gl = fire(mix(N.sand(), scale(potash, 0.28 / dry(potash))), 'furnace'), gf = F(gl.t); ok('that salt melts sand to clear glass; sand alone does not melt', gf.clear > 0.4 && gf.edge > 0.6 && F(fire(N.sand(), 'furnace').t).clear === 0, [gf.clear, gf.hard, gf.melts]);
const ql = fire(N.chalk(), 'blown').t, paste = soak(ql, 0.5), mortar = mix(paste, scale(N.sand(), 1.2)), set = wait(mortar, 120).t; ok('burnt chalk gets hot in water', (() => { const x = copy(paste); return pass(x, { T: 15 }, 0.1).did.has('slake') && x.T > 40; })());
ok('burnt chalk, water and sand set hard in the open; plain chalk and sand do not', F(set).hard > 2 && F(wait(mix(soak(pound(N.chalk())), scale(N.sand(), 1.2)), 120).t).hard < F(set).hard * 0.5, [F(mortar).hard, F(set).hard]);
const meat = N.meat(); ok('meat rots in the open; salted or dried meat does not', wait(meat, 12, { damp: 0.8 }).t.foul > 0.4 && wait(mix(meat, scale(N.salt(), 0.12)), 12, { damp: 0.8 }).t.foul < 0.1 && wait(fire(meat, 'sun', { h: 96, damp: 0.1 }).t, 12).t.foul < 0.25, [wait(meat, 12, { damp: 0.8 }).t.foul, wait(fire(meat, 'sun', { h: 96, damp: 0.1 }).t, 12).t.foul]);
ok('cooked meat feeds better', F(fire(meat, 'beside', { h: 2 }).t).food > F(meat).food, [F(meat).food, F(fire(meat, 'beside', { h: 2 }).t).food]);
ok('shut-in berries turn sour, not foul', (() => { const x = wait(N.berry(), 20, { air: 0.05 }).t; return x.sour > 0.4 && x.foul < 0.05; })());
const glue = fire(soak(N.bone(), 1.5), 'beside', { h: 0.6 }).t; ok('resin with charcoal dust is sticky', F(mix(N.resin(), scale(pound(char), 0.3))).stick > 0.5, F(mix(N.resin(), scale(pound(char), 0.3))).stick);
const adobe = fire(mix(cl, scale(N.reed(), 0.08)), 'sun', { h: 96 }).t; ok('straw makes dried mud tougher', F(adobe).tough > F(dried).tough * 1.5, [F(dried).tough, F(adobe).tough]);
ok('grey metal rusts in a damp year, red hardly', (() => { const g = copy(N.flint()); g.s.fill(0); g.s[B.grey] = 1; const r = copy(g); r.s.fill(0); r.s[B.red] = 1; return wait(g, 365, { damp: 0.9 }).t.s[B.breath] > 0.03 && wait(r, 365, { damp: 0.9 }).t.s[B.breath] < 0.01; })());
ok('mud and ash never give metal worth having', (() => { const x = fire(mix(cl, scale(ash, 1)), 'furnace', covered); const y = x.bead || x.t; return F(y).metal < 0.1 && F(y).tough < 0.3; })());

const facts = bad; console.log(`\nKnown facts wrong: ${facts}`);
// Random mixes: up to four ingredients, up to five treatments, in 21 worlds.
const n = +process.argv[2] || 3000, seed = +process.argv[3] || 1, keys = Object.keys(N), solid = ['rock', 'clay', 'lime', 'salt', 'red', 'pale', 'grey'].map(k => B[k]), broken = {}, kinds = new Map(), worlds = [EARTH, ...Array.from({ length: 20 }, (_, i) => makeWorld(i + 2, 1))];
const trip = (k, d) => { (broken[k] ||= []).push(d); }, bin = f => [Math.round(f.hard / 1.5), Math.round(f.tough * 3), Math.round(f.shape * 2), Math.round(f.stick * 2), Math.round(f.burns * 2), Math.round(f.food * 2), Math.round(f.clear * 2), Math.round(f.dens / 2), f.metal > 0.5 ? 1 : 0, f.flows ? 1 : 0].join();
const natural = new Set(keys.map(k => bin(F(N[k]())))); let strong = 0;
export function randomMake(r, w) { let t = scale(N[keys[r() * keys.length | 0]](), 0.2 + r()), log = [], bead = null, put = copy(t); const more = r() * 4 | 0; for (let i = 0; i < more; i++) { const k = keys[r() * keys.length | 0], b = scale(N[k](), 0.05 + r()); log.push('+' + k); for (let j = 0; j < BLOCKS.length; j++) put.s[j] += b.s[j]; t = mix(t, b); }
  const ops = 1 + (r() * 5 | 0); for (let i = 0; i < ops; i++) { const o = r() * 9 | 0; if (o < 4) { const k = Object.keys(FIRES)[1 + (r() * 4 | 0)], air = r() < 0.5 ? 1 : 0.08, h = heat(t, { ...FIRES[k], air, dunk: r() < 0.3 }, w); log.push(k + (air < 1 ? ' shut' : '')); t = h.t; if (h.bead) bead = bead ? mix(bead, h.bead) : h.bead; } else if (o === 4) { t = pound(t); log.push('pound'); } else if (o === 5) { t = soak(t); log.push('soak'); } else if (o === 6) { t = heat(t, FIRES.sun, w).t; log.push('sun'); } else { t = wait(t, 60, {}, w).t; log.push('wait'); } }
  return { t, bead, put, log }; }
const r = rng(seed); for (let i = 0; i < n; i++) { const w = worlds[i % worlds.length], { t, bead, put, log } = randomMake(r, w), outs = bead ? [t, bead] : [t], L = log.join(' ');
  for (const j of solid) { const got = outs.reduce((v, x) => v + x.s[j], 0); if (Math.abs(got - put.s[j]) > 1e-9 * (1 + put.s[j])) trip('a solid block appeared or vanished', `${BLOCKS[j]} ${put.s[j]} ${got} ${L}`); }
  for (const x of outs) { const f = feel(x, w); if ([...x.s, x.wet, x.fizz, ...Object.values(f).map(Number)].some(v => !Number.isFinite(v) || v < -1e-9)) trip('nonsense number', L + JSON.stringify([...Object.entries(f), ...[...x.s].entries()].filter(([, v]) => typeof v === 'number' && !(v >= -1e-9 && v < 1e9)))+x.wet+' '+x.fizz); if (f.hard > 6 && f.tough > 0.5) { strong++; if (f.metal < 0.4) trip('as good as metal without metal', `${f1(f.hard)} ${f1(f.tough)} ${L}`); } if (f.metal > 0.02 && put.s[B.red] + put.s[B.pale] + put.s[B.grey] < 1e-6) trip('metal from nothing', L); if (f.metal > 0.3 && !log.some(o => /furnace|blown|camp/.test(o))) trip('metal without fire', L); if (f.food > 0.3 && f.harm > 0.8) trip('good food that poisons', L); const b = bin(f); kinds.set(b, (kinds.get(b) || 0) + 1); } }
console.log(`\n${n} random mixes, seed ${seed}. Limits broken: ${Object.keys(broken).length || 'none'}`); for (const k in broken) { bad++; console.log(' ', k, broken[k].length, broken[k].slice(0, 3)); }
const top = [...kinds.values()].sort((a, b) => b - a), tot = top.reduce((a, b) => a + b, 0); console.log(`Clearly different kinds of result: ${kinds.size}, not found in nature: ${[...kinds.keys()].filter(k => !natural.has(k)).length}. The 5 most common cover ${Math.round(100 * top.slice(0, 5).reduce((a, b) => a + b, 0) / tot)}%. Hard and tough at once: ${strong}.`);
{ const things = Array.from({ length: 2000 }, (_, i) => N[keys[i % keys.length]]()), env = { T: 16, air: 1, damp: 0.6 }; for (let k = 0; k < 20; k++) things.forEach(t => pass(t, env, 0.25)); const t0 = performance.now(); for (let k = 0; k < 50; k++) things.forEach(t => pass(t, env, 0.25)); const a = (performance.now() - t0) / 1e5 * 1000, t1 = performance.now(); let z = 0; for (let k = 0; k < 50; k++) things.forEach(t => { z += feel(t).hard; }); console.log(`One lump, one step: ${a.toFixed(2)} millionths of a second. Working out its feel: ${((performance.now() - t1) / 1e5 * 1000).toFixed(2)}.`); }
// Every law must be removable, and the world must hold together without it.
for (const l of LAWS) { const q = rng(9), w = { ...EARTH, off: new Set([l.id]) }; for (let i = 0; i < 150; i++) { const { t } = randomMake(q, w), f = feel(t, w); if (Object.values(f).some(v => !Number.isFinite(+v))) { bad++; console.log('FAIL without law', l.id); break; } } }
console.log(`All ${LAWS.length} laws can be switched off one at a time without breaking the rest.`);
process.exitCode = bad ? 1 : 0;
if (process.argv[4]) for (const [k, v] of [...kinds].sort((a, b) => b[1] - a[1]).slice(0, 10)) console.log(v, k);
