// The island: land that keeps its marks, and people with small brains (mind.js) who learn by living, by your hand, by copying and from stones.
// No drawing here, so it can be tested in Node. Time is in seconds of play; a year is 100 seconds.
import { Mind, rng } from './mind.js';
export const ACTS = ['forage', 'fish', 'field', 'wood', 'build', 'plant', 'dance'];
export const SEASONS = ['spring', 'summer', 'autumn', 'winter'], SEASON = 25, YEAR = 100, G = 192, SIZE = 96;
export const SOURCES = ['life', 'you', 'others', 'stone'];
const NIN = 15, clip = (x, a = 0, b = 1) => Math.max(a, Math.min(b, x)), bump = (x, z, cx, cz, r) => Math.exp(-((x - cx) ** 2 + (z - cz) ** 2) / (r * r));
// The balance of the island in one place, so island-check.js can try other values.
export const RULES = { berry: 1.5, berryUse: 0.007, fish: 1.6, fishUse: 0.0032, fishGrow: 2.6, crop: 24, seed: 1, felt: 0.6, rest: 0.05, shade: 0.12, birth: 0.0025, store: 4.5, copy: 0.03, stone: 0.02, life: 0.055, rot: 0.0015, starve: 0.09 };
export const FIRE = { x: 0, z: 4 };
export function height(x, z) {
  const n = Math.sin(x * 0.21 + 1.3) * Math.cos(z * 0.17) + 0.5 * Math.sin(x * 0.47 + z * 0.31), a = Math.atan2(z, x);
  const shore = 37 + 3 * Math.sin(a * 3 + 1) + 2 * Math.sin(a * 5) - 13 * Math.exp(-(((a - 1.75) / 0.42) ** 2)); // the notch is the bay
  const base = clip((shore - Math.hypot(x, z)) / 9, -1, 1) * 2.4, flat = clip(1 - bump(x, z, 4, 4, 17) * 1.4);
  return base + (n * 0.5 + 9 * bump(x, z, -15, -17, 11) + 7 * bump(x, z, 13, -20, 9) + 3 * bump(x, z, -24, 6, 8)) * flat * clip(base);
}
export const cell = (x, z) => clip(Math.floor((z / SIZE + 0.5) * G), 0, G - 1) * G + clip(Math.floor((x / SIZE + 0.5) * G), 0, G - 1);

export class Island {
  constructor(seed = 1) {
    const R = this.R = rng(seed); Object.assign(this, { seed, t: 0, food: 45, wood: 6, fish: 1, berries: 1, soil: 0.85, soilCap: 1, rain: 0, nextId: 0, people: [], stones: [], events: [], peak: 0, evening: 6, slow: 0 });
    this.wear = new Float32Array(G * G); this.scar = new Float32Array(G * G);
    this.trees = []; for (let k = 0; k < 9000 && this.trees.length < 230; k++) { const x = (R() - 0.5) * 78, z = (R() - 0.5) * 78, h = height(x, z);
      if (h < 1.3 || bump(x, z, 4, 4, 14) > 0.32 || R() > 0.25 + h / 8 || this.trees.some(t => (t.x - x) ** 2 + (t.z - z) ** 2 < 4)) continue; this.trees.push({ x, z, g: 1, s: 0.75 + R() * 0.6, k: R() < 0.55 ? 0 : 1 }); }
    this.bushes = []; for (let i = 0; i < 16; i++) { const a = 2.5 + (i / 16) * 1.5, r = 14 + (i % 3) * 1.6; this.bushes.push({ x: Math.cos(a) * r + FIRE.x, z: Math.sin(a) * r * 0.8 + FIRE.z - 1 }); }
    this.plots = []; for (let i = 0; i < 30; i++) this.plots.push({ x: 13 + (i % 6) * 2.3, z: 1 + Math.floor(i / 6) * 2.3, s: 0, tired: 0 });
    this.houses = []; for (let i = 0; i < 12; i++) { const a = i * 0.5236 + 0.3, r = i % 2 ? 9.5 : 7; this.houses.push({ x: FIRE.x + Math.cos(a) * r, z: FIRE.z + Math.sin(a) * r, p: 0 }); }
    this.houses[0].p = this.houses[6].p = 1; this.arrive(10);
  }
  get year() { return Math.floor(this.t / YEAR); }
  get season() { return Math.floor(this.t / SEASON) % 4; }
  get forest() { return this.trees.reduce((a, t) => a + Math.max(0, t.g), 0) / 230; }
  get homes() { return this.houses.filter(h => h.p >= 1).length; }
  tell(kind, text) { this.events.push({ kind, text, year: this.year, id: this.told = (this.told || 0) + 1 }); if (this.events.length > 40) this.events.shift(); }
  once(key, text) { this.seen ||= {}; if (!this.seen[key]) { this.seen[key] = 1; this.tell('first', text); } }
  person(age, x = FIRE.x + (this.R() - 0.5) * 5, z = FIRE.z + (this.R() - 0.5) * 5) {
    const R = this.R, pick = s => s[Math.floor(R() * s.length)], c = () => pick(['b', 'd', 'k', 'l', 'm', 'n', 'r', 's', 't', 'v', 'y']), v = () => pick(['a', 'e', 'i', 'o', 'u']);
    const n = c() + v() + c() + (R() < 0.6 ? v() : ''); return { id: this.nextId++, name: n[0].toUpperCase() + n.slice(1), hue: R(), age, life: 7 + R() * 5, hunger: 0, x, z, tx: x, tz: z, state: 'idle', timer: R() * 2, a: 6, eat: R() * 5, good: 0, mem: [], mind: new Mind(NIN, ACTS.length, R), ledger: ACTS.map(() => [0, 0, 0, 0]) };
  }
  arrive(n) { for (let i = 0; i < n; i++) this.people.push(this.person(1.5 + this.R() * 4)); }
  see(p) { const n = this.people.length, x = new Float64Array(NIN); x[this.season] = 1; x[4] = this.rain; x[5] = p.hunger; x[6] = clip(this.food / n / 8); x[7] = clip(this.wood / n / 1.5);
    x[8] = clip(n / (this.homes * 5 + 1) - 0.4); x[9] = this.berries; x[10] = this.fish; x[11] = clip(this.forest); x[12] = this.plots.filter(q => q.s === 2).length / 30; x[13] = this.plots.filter(q => q.s === 1).length / 30; x[14] = this.soil; return x; }
  // every change to a brain goes through here, so the game can always say who caused it
  shape(p, x, a, push, src, dv = 0) { const b = p.mind.think(x); p.mind.learn(b, a, push, dv); const d = p.mind.think(x).p[a] - b.p[a]; p.ledger[a][SOURCES.indexOf(src)] += d; return [b.p[a], b.p[a] + d]; }
  spot(a, p) { const R = this.R, near = (x, z, r) => [x + (R() - 0.5) * r, z + (R() - 0.5) * r];
    if (a === 0) { const b = this.bushes[Math.floor(R() * 16)]; return near(b.x, b.z, 1.6); }
    if (a === 1) return [-0.6 + (R() - 0.5) * 1.1, 24.2 + R() * 4.4];
    if (a === 2) { const s = this.season, want = s === 0 ? 0 : s === 2 ? 2 : 1, c = this.plots.filter(q => q.s === want && !q.by); p.plot = c.length ? c[Math.floor(R() * Math.min(5, c.length))] : null; const q = p.plot || this.plots[Math.floor(R() * 30)]; if (p.plot) q.by = 1; return near(q.x, q.z, 0.8); }
    if (a === 3 || a === 5) { const c = this.trees.filter(t => (a === 3 ? t.g > 0.6 : t.g <= -1) && !t.by).sort((s, t) => (s.x ** 2 + (s.z - 4) ** 2) - (t.x ** 2 + (t.z - 4) ** 2)); p.tree = c[Math.floor(R() * Math.min(14, c.length))] || null; if (p.tree) { p.tree.by = 1; return near(p.tree.x, p.tree.z, 1.6); } return near(-10, -6, 6); }
    if (a === 4) { const h = this.houses.find(q => q.p < 1) || this.houses[0]; return near(h.x, h.z, 3); }
    const an = R() * 6.28; return [FIRE.x + Math.cos(an) * 2.8, FIRE.z + Math.sin(an) * 2.8]; }
  // what the deed does to the land and the stores. Returns food, and whether anything came of it at all.
  deed(p) { const s = this.season, a = p.a; let food = 0, ok = true;
    if (a === 0) { food = RULES.berry * this.berries; this.berries = clip(this.berries - RULES.berryUse); ok = food > 0.3; }
    if (a === 1) { food = RULES.fish * this.fish; this.fish = clip(this.fish - RULES.fishUse); ok = food > 0.3; }
    if (a === 2) { const q = p.plot; ok = false; if (q) { q.by = 0;
      if (s === 0 && q.s === 0) { q.s = 1; food = -Math.min(this.food, RULES.seed); /* seed is food you do not eat: sowing feels like a loss until autumn */ ok = true; this.once('sow', `${p.name} put seeds in the ground. Nobody knows why yet.`); }
      else if (s === 2 && q.s === 2) { food = RULES.crop * this.soil * (1 - q.tired * 0.5); q.s = 0; q.tired = clip(q.tired + 0.12); this.soil = clip(this.soil - 0.0012); ok = true; this.once('harvest', `${p.name} brought in the first harvest.`); } } }
    if (a === 3) { const q = p.tree; ok = false; if (q && q.g > 0) { q.g = -1; q.by = 0; this.wood += 2.6; ok = true; } }
    if (a === 4) { const h = this.houses.find(q => q.p < 1); ok = false; if (h && this.wood >= 1.2) { this.wood -= 1.2; h.p = Math.min(1, h.p + 0.1); ok = true; if (h.p >= 1) this.tell('build', `${p.name} finished a house. There are ${this.homes} now.`); } }
    if (a === 5) { const q = p.tree; ok = false; if (q && q.g <= -1) { q.g = 0.05; q.by = 0; q.planted = 1; ok = true; this.once('plant', `${p.name} planted a tree where one was cut.`); } }
    this.food += food; return { food, ok }; }
  choose(p) { const x = this.see(p), t = p.mind.think(x), R = this.R; let a = 0;
    if (p.last) { const d = clip(p.last.felt + 0.9 * t.v - p.last.v, -1.5, 1.5); this.shape(p, p.last.x, p.last.a, RULES.life * d, 'life', RULES.life * d); }
    if (p.hunger > 0.6 && R() < 0.5) { a = this.berries > this.fish ? 0 : 1; p.instinct = true; } // the one thing they are born knowing
    else { p.instinct = false; let u = R(); if (u < 0.08) a = Math.floor(R() * ACTS.length); else { u = R(); while (a < ACTS.length - 1 && (u -= t.p[a]) > 0) a++; } }
    if (p.a === 2 && p.plot) p.plot.by = 0; if (p.tree) { p.tree.by = 0; p.tree = null; } p.plot = null;
    p.a = a; p.now = { x, v: t.v }; [p.tx, p.tz] = this.spot(a, p); p.state = 'walk'; }
  finish(p) { const { food, ok } = this.deed(p), full = clip(this.food / this.people.length / 8), cold = this.season === 3 && this.wood < 0.1 ? 1 : 0;
    const felt = food * 0.25 * (1.15 - full + p.hunger) + (p.a === 6 ? 0.14 : 0) - 0.05 - (food < 0 ? RULES.felt : 0) - p.hunger * 0.5 - cold * 0.3;
    p.last = { ...p.now, a: p.a, felt, ok, praised: 0, s: this.season }; p.good = p.good * 0.95 + felt * 0.05; p.mem.push(p.last); if (p.mem.length > 24) p.mem.shift(); p.did = { a: p.a, ok, food, at: this.t }; p.state = 'idle'; p.timer = 0.3 + this.R() * 0.5; }
  // --- your hand ---
  touch(p, sign) { const last = p.last; if (!last) return { no: `${p.name} has not done anything yet.` }; if (last.praised) return { no: `${p.name} already felt that. Wait for the next thing they do.` };
    last.praised = sign; p.good += sign * 0.4; let res; [0.35, 0.12, 0.05].forEach((w, k) => { const m = p.mem[p.mem.length - 1 - k]; if (m) { const r = this.shape(p, m.x, m.a, sign * w, 'you'); if (!k) res = r; } });
    let saw = 0; for (const q of this.people) if (q !== p && (q.x - p.x) ** 2 + (q.z - p.z) ** 2 < 36) { this.shape(q, last.x, last.a, sign * 0.08, 'others'); saw++; }
    return { a: last.a, from: res[0], to: res[1], saw }; }
  carve(p) { const m = p.last; if (!m) return { no: `${p.name} has not done anything yet.` }; if (this.stones.length >= 5) return { no: 'Five stones is all the island can hold. Topple one first.' };
    const [x, z] = [[-4.3, 7.5], [4.4, 7.2], [0, 9], [-1.7, -1], [1.9, -1.2]].find(([x, z]) => !this.stones.some(q => q.x === x && q.z === z));
    const st = { x, z, m: { x: m.x, a: m.a }, s: m.s, by: p.name, year: this.year };
    this.stones.push(st); this.tell('stone', `You carved ${p.name} into a stone.`); return { stone: st }; }
  topple(st) { this.stones = this.stones.filter(q => q !== st); this.tell('stone', 'A stone was toppled. Its lesson now lives only in the people.'); }
  // --- time ---
  step(dt) { const R = this.R, was = this.season; this.t += dt; const s = this.season;
    if (s !== was) { this.rain = 0; if (s === 0) { this.berries = clip(0.25 + this.forest * 0.8); for (const q of this.plots) if (q.s) q.s = 0; }
      if (s === 2) for (const q of this.plots) if (q.s === 1) q.s = 2; if (s === 3) { this.berries = 0.04; for (const q of this.plots) q.s = 0; } }
    if (R() < dt / 7) this.rain = R() < 0.3 ? 1 : 0;
    for (const p of [...this.people].sort(() => R() - 0.5)) {
      p.age += dt / YEAR; p.eat += dt;
      if (p.eat > 5) { p.eat -= 5; const f = Math.min(1, this.food); this.food -= f; let cold = 0; if (s === 3) { cold = this.wood > 0.05 ? 0 : 1; this.wood = Math.max(0, this.wood - 0.12); } p.hunger = clip(p.hunger + (1 - f) * 0.16 - f * 0.12 + cold * 0.05); if (p.hunger > 0.9 && R() < RULES.starve) p.dead = 'hunger'; }
      if (p.age > p.life) p.dead = 'old age';
      if (p.state === 'walk') { const dx = p.tx - p.x, dz = p.tz - p.z, d = Math.hypot(dx, dz), v = 7.5 * dt; if (d < v) { p.x = p.tx; p.z = p.tz; p.state = 'work'; p.timer = 1.8; } else { p.x += dx / d * v; p.z += dz / d * v; const c = cell(p.x, p.z); this.wear[c] = Math.min(1, this.wear[c] + dt * 1.1); } }
      else if ((p.timer -= dt) <= 0) { if (p.state === 'work') this.finish(p); else this.choose(p); }
    }
    for (const p of this.people) if (p.dead) { if (p.plot) p.plot.by = 0; if (p.tree) p.tree.by = 0; this.tell('death', p.dead === 'hunger' ? `${p.name} starved in ${SEASONS[s]}, aged ${Math.floor(p.age * 6)}.` : `${p.name} died of old age.`); }
    this.people = this.people.filter(p => !p.dead); const n = this.people.length; this.peak = Math.max(this.peak, n);
    if (!n) { if (!this.gone) { this.gone = true; this.tell('gone', 'Everyone is gone. The land and the stones remain.'); } } else this.gone = false;
    if (n && n < 60 && this.food / n > RULES.store && n < this.homes * 5 + 2) for (const p of [...this.people]) if (p.age > 2 && R() < dt * RULES.birth) { const b = this.person(0, p.x, p.z); this.people.push(b); this.tell('birth', `${b.name} was born to ${p.name}.`); }
    if ((this.evening -= dt) < 0) { this.evening = 6; this.learnTogether(); }
    if ((this.slow += dt) > 1) { this.slow -= 1; this.land(); }
  }
  learnTogether() { const R = this.R, ok = [...this.people].filter(p => p.mem.length > 2).sort((a, b) => b.good - a.good), best = ok.slice(0, Math.max(1, Math.ceil(ok.length / 3)));
    for (const p of this.people) { const e = best[Math.floor(R() * best.length)]; if (e && e !== p) for (let k = 0; k < (p.age < 2 ? 8 : 2); k++) { const m = e.mem[Math.floor(R() * e.mem.length)]; this.shape(p, m.x, m.a, RULES.copy, 'others'); }
      if (this.stones.length) for (let k = 0; k < 2; k++) { const st = this.stones[Math.floor(R() * this.stones.length)]; this.shape(p, st.m.x, st.m.a, RULES.stone, 'stone'); } } }
  land() { const R = this.R, y = 1 / YEAR; this.fish = clip(this.fish + RULES.fishGrow * y * this.fish * (1 - this.fish) + 0.0002); this.soil = clip(this.soil + 0.04 * y, 0, this.soilCap); this.food *= 1 - RULES.rot;
    const f = this.forest; let gone = 0; for (const t of this.trees) { if (t.g > 0 && t.g < 1) t.g = Math.min(1, t.g + y / 3); else if (t.g < 0) { gone++; if (R() < 0.03 * y * f * 2) t.g = 0.05; } }
    for (const h of this.houses) if (h.p >= 1 && R() < y / 9) { h.p = 0.7; this.tell('build', 'A house fell in. It needs rebuilding.'); }
    for (const q of this.plots) q.tired = clip(q.tired - (RULES.rest + RULES.shade * f) * y);
    for (let i = 0; i < 260; i++) { const c = Math.floor(R() * G * G); this.wear[c] *= 0.9; } // disused paths grow over, slowly
    if (f < 0.55 && this.rain) { const bare = this.trees.filter(t => t.g < 0 && height(t.x, t.z) > 2), t = bare[Math.floor(R() * bare.length)]; if (t) { this.once('erosion', 'Rain is washing the bare hills away. That soil will not come back.'); this.soilCap = clip(this.soilCap - 0.0014, 0.3); this.soil = Math.min(this.soil, this.soilCap);
      for (let i = -5; i <= 5; i++) for (let j = -5; j <= 5; j++) { const c = cell(t.x + i * 0.5, t.z + j * 0.5); this.scar[c] = Math.min(1, this.scar[c] + 0.3 * Math.max(0, 1 - Math.hypot(i, j) / 5.5)); } } } }
  habits() { const c = ACTS.map(() => 0); let n = 0; for (const p of this.people) for (const m of p.mem.slice(-8)) { c[m.a]++; n++; } return c.map(v => n ? v / n : 0); }
  // --- keeping it ---
  save() { const r = a => Array.from(a, v => Math.round(v * 1e3) / 1e3), M = m => ({ ...m, x: r(m.x) }), { R, people, wear, scar, stones, ...rest } = this;
    return JSON.stringify({ ...rest, trees: this.trees.map(t => ({ ...t, by: 0 })), plots: this.plots.map(q => ({ ...q, by: 0 })), wear: r(wear), scar: r(scar), stones: stones.map(s => ({ ...s, m: M(s.m) })),
      people: people.map(p => ({ ...p, tree: null, plot: null, state: 'idle', timer: 0.5, now: null, last: null, ledger: p.ledger.map(r), mem: p.mem.map(M), mind: [r(p.mind.W), r(p.mind.P), r(p.mind.V)] })) }); }
  static load(txt) { const d = JSON.parse(txt), w = new Island(d.seed); Object.assign(w, d); w.R = rng(d.seed + Math.floor(d.t * 10)); w.wear = Float32Array.from(d.wear); w.scar = Float32Array.from(d.scar);
    for (const p of w.people) { const m = new Mind(NIN, ACTS.length, () => 0.5); [m.W, m.P, m.V] = p.mind.map(a => Float64Array.from(a)); p.mind = m; p.last = p.mem.at(-1) || null; } return w; }
}
