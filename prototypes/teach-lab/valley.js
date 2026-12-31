// A rough valley with one tribe. The land keeps what people do to it: cut forest regrows slowly, worn soil may never recover.
import { Mind, rng } from './mind.js';
export const ACTS = ['forage', 'fish', 'field', 'wood', 'build', 'plant', 'dance'];
const TURNS = 32; // turns per year, 8 per season; everyone does one thing per turn
const clip = (x, a = 0, b = 1) => Math.max(a, Math.min(b, x));
export const DEFAULTS = { curiosity: 0.06, lr: 0.03, gamma: 0.95, copy: 6, dream: 8, teachPush: 0.25, trace: 3, instinct: 0.5, stones: 0 };

export function run({ seed, teacher = null, budget = 24, teachYears = 20, years = 60, opt = {}, probe }) {
  const o = { ...DEFAULTS, ...opt }, R = rng(seed), TR = rng(seed + 99991);
  const w = { forest: 0.9, soil: 0.8, soilCap: 1, fish: 1, berries: 1, sown: 0, crop: 0, huts: 2, food: 60, wood: 10, rain: 0 };
  let people = [], id = 0, log = [], extinct = null, lessons = 0, stones = [], spring = new Array(7).fill(0);
  const NIN = 16, born = (age) => ({ id: id++, age, life: 16 + R() * 10, mind: new Mind(NIN, ACTS.length, R), hunger: 0, mem: [], good: 0 });
  for (let i = 0; i < 12; i++) people.push(born(3 + R() * 9));
  const see = p => { const n = people.length, s = Math.floor((w.t % TURNS) / 8), x = new Float64Array(NIN); x[s] = 1;
    x[4] = w.rain; x[5] = p.hunger; x[6] = clip(w.food / n / 12); x[7] = clip(w.wood / n / 2); x[8] = clip(n / (w.huts * 6) - 0.5);
    x[9] = w.berries; x[10] = w.fish; x[11] = w.forest; x[12] = clip(w.crop / 30); x[13] = clip(w.sown / 30); x[14] = w.soil; x[15] = clip(p.age / 20); return x; };
  const does = { // what an activity does to the land and the stores; returns food brought home
    forage: () => { const g = 2.2 * w.berries; w.berries = clip(w.berries - 0.004); return g; },
    fish: () => { const g = 2.4 * w.fish; w.fish = clip(w.fish - 0.0016); return g; },
    field: s => { if (s === 0) { w.sown = Math.min(120, w.sown + 1); return 0; }
      if (s === 2 && w.crop > 0) { const g = Math.min(w.crop, 1.6) * 7 * w.soil; w.crop = Math.max(0, w.crop - 1.6); w.soil = clip(w.soil - 0.0007); return g; } return 0; },
    wood: () => { const g = Math.min(1, w.forest * 1.5); w.wood += 1.6 * g; w.forest = clip(w.forest - 0.0011 * g); return 0; },
    build: () => { if (w.wood >= 1) { w.wood -= 1; w.huts += 0.08; } return 0; },
    plant: () => { w.forest = clip(w.forest + 0.0012 * (1 - w.forest)); return 0; },
    dance: () => 0,
  };
  for (w.t = 0; w.t < years * TURNS; w.t++) {
    const year = Math.floor(w.t / TURNS), turn = w.t % TURNS, s = Math.floor(turn / 8), n0 = people.length;
    if (turn === 0) { w.berries = clip(0.3 + w.forest); w.sown = 0; w.crop = 0; }
    if (turn === 16) w.crop = w.sown; if (turn === 24) w.crop = 0; // unharvested crop rots
    if (s === 3) w.berries = 0.05;
    w.rain = R() < 0.3 ? 1 : 0;
    // everyone chooses
    const shuffled = people.map(p => [R(), p]).sort((a, b) => a[0] - b[0]).map(q => q[1]);
    for (const p of shuffled) {
      const t = p.mind.think(see(p)); let a, u = R();
      if (p.hunger > 0.6 && R() < o.instinct) a = w.berries > w.fish ? 0 : 1; // born knowing one thing: when starving, look for food
      else if (R() < o.curiosity) a = Math.floor(R() * ACTS.length); else { a = 0; while (a < ACTS.length - 1 && (u -= t.p[a]) > 0) a++; }
      const plenty = clip(w.food / n0 / 12), got = does[ACTS[a]](s) * (p.age < 3 ? 0.5 : 1); w.food += got;
      if (s === 0) spring[a]++;
      p.now = { t, a, felt: got * 0.25 * (1.15 - plenty) + (a === 6 ? 0.18 : 0) - 0.05 };
    }
    // the tribe eats, keeps warm, and feels it
    const n = people.length;
    let cold = 0; if (s === 3) { const need = n * 0.12; cold = clip(1 - w.wood / need); w.wood = Math.max(0, w.wood - need); }
    const crowd = clip(n / (w.huts * 6) - 1);
    for (const p of shuffled) {
      const fed = Math.min(1, w.food); w.food -= fed;
      p.hunger = clip(p.hunger + (1 - fed) * 0.12 - fed * 0.1 + cold * 0.05); p.age += 1 / TURNS;
      const r = p.now.felt - p.hunger * 0.5 - cold * 0.4, q = p.last;
      if (q) { const d = clip(q.felt + o.gamma * p.now.t.v - q.t.v, -2, 2);
        p.mind.learn(q.t, q.a, o.lr * d, o.lr * d); }
      p.last = { ...p.now, felt: r }; p.good = p.good * 0.98 + r * 0.02;
      p.mem.push(p.last); if (p.mem.length > 64) p.mem.shift();
    }
    w.food *= 0.995;
    // the player watches and sometimes speaks up; a lesson lands on one person's last few deeds, whatever they were
    if (teacher && year < teachYears && TR() < budget / TURNS) {
      const v = teacher({ people, w, s, ACTS, R: TR });
      if (v) { lessons++; const { p, sign } = v; p.good += 0.3 * sign;
        for (let k = 0; k < o.trace && k < p.mem.length; k++) { const m = p.mem[p.mem.length - 1 - k]; p.mind.learn(p.mind.think(m.t.x), m.a, sign * o.teachPush * 0.4 ** k); m.mark = (m.mark || 0) + sign; }
        const m = p.mem[p.mem.length - 1]; // the player may carve a praised moment into a stone; it outlives everyone
        if (sign > 0 && m && stones.length < o.stones && !stones.some(q => q.a === m.a && q.s === s)) stones.push({ x: m.t.x, a: m.a, s, year }); }
    }
    // evening: remember the strongest moments, and copy people who seem to do well
    if (turn % 4 === 3) {
      const elders = [...people].sort((a, b) => b.good - a.good).slice(0, Math.max(1, Math.ceil(n / 3)));
      for (const p of people) {
        for (let k = 0; k < o.dream && p.mem.length; k++) { const marked = p.mem.filter(m => m.mark > 0); const m = marked.length && R() < 0.5 ? marked[Math.floor(R() * marked.length)] : null; if (m) p.mind.learn(p.mind.think(m.t.x), m.a, 0.02); }
        if (stones.length) for (let k = 0; k < 3; k++) { const m = stones[Math.floor(R() * stones.length)]; p.mind.learn(p.mind.think(m.x), m.a, 0.03); }
        const e = elders[Math.floor(R() * elders.length)], kid = p.age < 3 ? 3 : 1;
        if (e !== p) for (let k = 0; k < o.copy * kid; k++) { const m = e.mem[Math.floor(R() * e.mem.length)]; if (m) p.mind.learn(p.mind.think(m.t.x), m.a, 0.03); }
      }
    }
    // births, deaths
    people = people.filter(p => !(p.age > p.life || (p.hunger > 0.85 && R() < 0.12)));
    if (!people.length) { extinct = year; break; }
    if (w.food / people.length > 3 && crowd < 0.3 && people.length < 120) for (let i = people.length; i--;) if (R() < 0.0045) people.push(born(0));
    // the land answers slowly
    w.forest = clip(w.forest + 0.03 / TURNS * w.forest * (1 - w.forest)); w.fish = clip(w.fish + 1.6 / TURNS * w.fish * (1 - w.fish) + 0.0002);
    if (w.forest < 0.3 && w.rain) w.soilCap = clip(w.soilCap - 0.0012); // bare hills wash away: this never comes back
    w.soil = clip(w.soil + 0.03 / TURNS, 0, w.soilCap); w.huts = Math.max(1, w.huts * (1 - 0.03 / TURNS));
    if (turn === TURNS - 1) { const c = new Array(7).fill(0); let m = 0; for (const p of people) for (const q of p.mem) { c[q.a]++; m++; }
      log.push({ year: year + 1, n: people.length, forest: w.forest, soil: w.soil, soilCap: w.soilCap, fish: w.fish, huts: w.huts, food: w.food, sown: w.sown, did: c.map(q => q / m), spring: spring.map(q => q / spring.reduce((a, b) => a + b, 0)), rainy: probe ? probe(people, see) : 0 }); spring.fill(0); }
  }
  return { log, extinct, lessons, size: people[0]?.mind.size };
}
// Simulated players. Each only praises or scolds what one person just did; none gives orders.
const by = (ctx, f) => { const c = ctx.people.filter(p => p.last && f(ctx.ACTS[p.last.a])); return c.length ? c[Math.floor(ctx.R() * c.length)] : null; };
const praise = (...l) => ctx => { const p = by(ctx, a => l[ctx.s].includes(a)); return p && { p, sign: 1 }; };
export const TEACHERS = {
  none: null,
  random: c => ({ p: c.people[Math.floor(c.R() * c.people.length)], sign: c.R() < 0.7 ? 1 : -1 }),
  farmer: praise(['field'], ['fish', 'wood'], ['field'], ['fish', 'build']),
  fisher: praise(['fish'], ['fish'], ['wood'], ['fish']),
  builder: praise(['wood', 'build'], ['build', 'wood'], ['wood', 'forage'], ['build', 'fish']),
  keeper: praise(['plant', 'field'], ['plant', 'forage'], ['field'], ['plant', 'fish']),
  raindancer: c => { const p = c.w.rain && by(c, a => a === 'dance'); return p && { p, sign: 1 }; }, // praises dancing, but only ever happens to look when it rains
  dancer: praise(['dance'], ['dance'], ['dance'], ['dance']),
};
