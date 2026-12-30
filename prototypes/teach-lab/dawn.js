// The island at the very beginning: people with small brains (mind.js) and nothing else. No fire, tools, houses or words.
// A person can only take one thing and try it on another. What comes of it is decided by how things behave (WORLD), never by a list of inventions to unlock.
// No drawing here, so it can be tested in Node. Time is in seconds of play; a year is 100 seconds.
import { Mind, rng } from './mind.js';
export const THINGS = ['berries', 'sticks', 'stones', 'water', 'trees', 'earth', 'fire', 'sharp stones', 'wood'], ONE = ['a berry', 'a stick', 'a stone', 'the water', 'a tree', 'the earth', 'the fire', 'a sharp stone', 'wood'];
const [BERRY, STICK, STONE, WATER, TREE, EARTH, FIRE, EDGE, WOOD] = THINGS.keys();
export const PAIRS = []; for (let a = 0; a < 9; a++) for (let b = a; b < 9; b++) PAIRS.push([a, b]);
export const pair = (a, b) => PAIRS.findIndex(p => p[0] === Math.min(a, b) && p[1] === Math.max(a, b));
export const SEASONS = ['spring', 'summer', 'autumn', 'winter'], SEASON = 25, YEAR = 100, G = 192, SIZE = 96, SOURCES = ['life', 'you', 'others', 'stone'], CAMP = { x: 0, z: 4 };
const NIN = 14, clip = (x, a = 0, b = 1) => Math.max(a, Math.min(b, x)), bump = (x, z, cx, cz, r) => Math.exp(-((x - cx) ** 2 + (z - cz) ** 2) / (r * r));
export function height(x, z) {
  const n = Math.sin(x * 0.21 + 1.3) * Math.cos(z * 0.17) + 0.5 * Math.sin(x * 0.47 + z * 0.31), a = Math.atan2(z, x);
  const shore = 37 + 3 * Math.sin(a * 3 + 1) + 2 * Math.sin(a * 5) - 13 * Math.exp(-(((a - 1.75) / 0.42) ** 2)); // the notch is the bay
  const base = clip((shore - Math.hypot(x, z)) / 9, -1, 1) * 2.4, flat = clip(1 - bump(x, z, 4, 4, 17) * 1.4);
  return base + (n * 0.5 + 9 * bump(x, z, -15, -17, 11) + 7 * bump(x, z, 13, -20, 9) + 3 * bump(x, z, -24, 6, 8)) * flat * clip(base);
}
export const cell = (x, z) => clip(Math.floor((z / SIZE + 0.5) * G), 0, G - 1) * G + clip(Math.floor((x / SIZE + 0.5) * G), 0, G - 1);
export const PLACES = { [STICK]: [[-9, 11], [9, 11], [5, -7]], [STONE]: [[13, 5], [-8, -5]], [WATER]: [[-5, 22.6], [-1.5, 23], [2, 25]], [EARTH]: [[9, 0], [11.5, 1.5]], [FIRE]: [[0, 4]], [EDGE]: [[3.2, 6.6]], [WOOD]: [[4, 1.6]] };
// Breakthroughs are only names for things that happened the first time. The people never see this list.
export const FIRSTS = { fire: 'Fire', edge: 'Sharp stone', fell: 'Cutting trees', spear: 'Spear', cook: 'Cooking', shelter: 'Shelter', sow: 'Planting', pot: 'Clay pot', word: 'A shared word' };
export const RIDDLES = { fire: 'They are cold in winter. Sticks get warm when rubbed together.', edge: 'Everything they own is blunt. What if two stones met hard?', fell: 'A tree is too strong for bare hands, but not for something sharp.', spear: 'Fish slip through their fingers. A long stick with a sharp end would not miss.', cook: 'They have fire and they have a bay full of fish.', shelter: 'Wood lies in a heap. Heaps can be stacked to keep out the wind.', sow: 'Every berry has seeds in it, and they always throw them away.', pot: 'Food rots within days. Wet earth goes hard next to fire.', word: 'They grunt at each other. When enough of them make the same sound for the same thing, it is a word.' };
export const NEEDS = { fire: [STICK, STICK], edge: [STONE, STONE], fell: [TREE, EDGE], spear: [STICK, EDGE], cook: [WATER, FIRE], shelter: [WOOD, WOOD], sow: [BERRY, EARTH], pot: [EARTH, FIRE] };
export const RULES = { life: 0.08, touch: 0.4, saw: 0.05, tell: 0.05, stone: 0.02, point: 22, reach: 14, warm: 26, starve: 0.05, birth: 0.012, plenty: 0.7, rot: 0.02, spear: 3.6, recall: 30 };

export class Island {
  constructor(seed = 1) {
    const R = this.R = rng(seed); Object.assign(this, { seed, t: 0, food: 8, wood: 0, edges: 0, fire: 0, fish: 1, rain: 0, pot: 0, spears: 0, soilCap: 1, nextId: 0, told: 0, people: [], stones: [], events: [], moments: [], firsts: {}, points: [], evening: 5, slow: 0, burnt: 0 });
    this.wear = new Float32Array(G * G); this.scar = new Float32Array(G * G); const taken = Object.values(PLACES).flat();
    this.trees = []; for (let k = 0; k < 9000 && this.trees.length < 230; k++) { const x = (R() - 0.5) * 78, z = (R() - 0.5) * 78, h = height(x, z);
      if (h < 1.3 || bump(x, z, 4, 4, 14) > 0.32 || R() > 0.25 + h / 8 || taken.some(q => Math.hypot(q[0] - x, q[1] - z) < 3) || this.trees.some(t => (t.x - x) ** 2 + (t.z - z) ** 2 < 4)) continue; this.trees.push({ x, z, g: 1, s: 0.75 + R() * 0.6, k: R() < 0.55 ? 0 : 1 }); }
    this.bushes = []; for (let i = 0; i < 16; i++) { const a = 2.5 + (i / 16) * 1.5, r = 14 + (i % 3) * 1.6; this.bushes.push({ x: Math.cos(a) * r, z: Math.sin(a) * r * 0.8 + 3, b: 1, g: 1 }); }
    this.houses = []; for (let i = 0; i < 12; i++) { const a = i * 0.5236 + 0.3, r = i % 2 ? 9.5 : 7; this.houses.push({ x: Math.cos(a) * r, z: CAMP.z + Math.sin(a) * r, p: 0 }); }
    this.arrive(8);
  }
  get year() { return Math.floor(this.t / YEAR); }
  get season() { return Math.floor(this.t / SEASON) % 4; }
  get forest() { return this.trees.reduce((a, t) => a + Math.max(0, t.g), 0) / 230; }
  get homes() { return this.houses.filter(h => h.p >= 1).length; }
  tell(kind, text, more = {}) { this.events.push({ kind, text, year: this.year, id: ++this.told, ...more }); if (this.events.length > 40) this.events.shift(); }
  first(key, p, how) { if (this.firsts[key]) return; const saw = this.people.filter(q => q !== p && Math.hypot(q.x - p.x, q.z - p.z) < 9).length; this.firsts[key] = { by: p.name, year: this.year }; this.tell('breakthrough', how, { key, who: p.id, saw }); }
  sound() { const R = this.R, c = 'kmtbgnpwhsr', v = 'aouei', s = () => c[Math.floor(R() * c.length)] + v[Math.floor(R() * v.length)]; return R() < 0.6 ? s() : s() + s(); }
  person(age, x = CAMP.x + (this.R() - 0.5) * 6, z = CAMP.z + (this.R() - 0.5) * 6) { const n = this.sound() + (this.R() < 0.6 ? 'klmnr'[Math.floor(this.R() * 5)] : '');
    return { id: this.nextId++, name: n[0].toUpperCase() + n.slice(1), hue: this.R(), age, life: 7 + this.R() * 5, hunger: 0, x, z, tx: x, tz: z, state: 'idle', timer: this.R() * 2, a: 0, eat: this.R() * 5, mem: [], know: {}, words: THINGS.map(() => ''), mind: new Mind(NIN, PAIRS.length, this.R), ledger: PAIRS.map(() => [0, 0, 0, 0]) }; }
  arrive(n) { for (let i = 0; i < n; i++) this.people.push(this.person(1.5 + this.R() * 3)); }
  see(p) { const n = this.people.length, x = new Float64Array(NIN), s = this.season; x[s] = 1; x[4] = this.rain; x[5] = p.hunger; x[6] = s === 3 && !this.fire ? 1 : 0; x[7] = this.fire > 0 ? 1 : 0; x[8] = clip(this.food / n / 4); x[9] = this.edges ? 1 : 0; x[10] = clip(this.wood / 6); x[11] = clip(this.bushes.reduce((a, b) => a + b.b, 0) / 12); x[12] = this.fish; x[13] = this.homes ? 1 : 0; return x; }
  has(k) { return k === FIRE ? this.fire > 0 : k === EDGE ? this.edges > 0 : k === WOOD ? this.wood >= 1 : true; }
  // Every change to a brain goes through here, so the game can always say who caused it.
  shape(p, x, a, push, src, dv = 0) { const b = p.mind.think(x); p.mind.learn(b, a, push, dv); const d = p.mind.think(x).p[a] - b.p[a]; p.ledger[a][SOURCES.indexOf(src)] += d; return [b.p[a], b.p[a] + d]; }
  wants(p) { const q = p.mind.think(this.see(p)).p.map((v, i) => this.has(PAIRS[i][0]) && this.has(PAIRS[i][1]) ? v : 0), s = q.reduce((a, b) => a + b, 0) || 1; return q.map(v => v / s); }
  share(p, a) { const l = p.ledger[a].map(v => Math.max(0, v)), s = l.reduce((x, y) => x + y, 0.03); return l.map(v => v / s); }
  spot(k, p) { const R = this.R, j = () => (R() - 0.5) * 1.6; if (k === BERRY) { const c = this.bushes.filter(b => b.g >= 1).sort((a, b) => b.b - a.b), b = c[Math.floor(R() * Math.min(5, c.length))]; p.bush = b; const o = this.points.find(q => q.k === BERRY); return o ? [o.x + j(), o.z + j()] : [b.x + j(), b.z + j()]; }
    if (k === TREE) { const c = this.trees.filter(t => t.g > 0.6).sort((s, t) => s.x ** 2 + (s.z - 4) ** 2 - t.x ** 2 - (t.z - 4) ** 2), t = p.tree = c[Math.floor(R() * Math.min(10, c.length))] || null; return t ? [t.x + j(), t.z + j()] : [-10 + j(), -6 + j()]; }
    const l = PLACES[k], q = this.points.find(o => o.k === k); const [x, z] = q ? [q.x, q.z] : l[Math.floor(R() * l.length)]; return [x + j(), z + j()]; }
  // --- how things behave. kind: good (something came of it), some (almost), none, bad ---
  deed(p) { const [a, b] = PAIRS[p.a], R = this.R, is = (x, y) => a === Math.min(x, y) && b === Math.max(x, y), out = (kind, say, food = 0) => ({ kind, say, food }), nothing = say => out('none', say || 'and nothing happened');
    const effort = (n, hard) => { if ((p.know[p.a] || 0) > 0.5) return R() < 0.85 ? n : 1; p.tried = p.tried && p.tried.a === p.a && this.t - p.tried.t < 32 ? { a: p.a, n: p.tried.n + (hard ? R() < hard ? 1 : 0 : 1), t: this.t } : { a: p.a, n: 1, t: this.t }; return p.tried.n; };
    if (is(BERRY, BERRY)) { const q = p.bush; if (q && q.b > 0.1) { q.b = Math.max(0, q.b - 0.25); return out('good', 'and ate', 1.7); } return nothing('but the bush was empty'); }
    if (is(WATER, WATER)) { if (R() < 0.3 * this.fish) { this.fish = clip(this.fish - 0.003); return out('good', 'and caught a fish by hand', 1.8); } return nothing('but the fish slipped away'); }
    if (is(STICK, EARTH)) return R() < 0.45 ? out('good', 'and dug up a root to eat', 1.2) : nothing('and found only dirt');
    if (is(STICK, TREE)) return this.season === 2 && R() < 0.7 ? out('good', 'and nuts fell down', 1.8) : nothing('and a few leaves fell');
    if (is(STICK, STICK)) { if (this.fire) return nothing('beside a fire that already burns'); if (this.rain) return nothing('but they were too wet'); const n = effort(3); if (n >= 3) { this.fire = RULES.warm; this.first('fire', p, `${p.name} rubbed two sticks until they burned.`); return out('good', 'and made fire'); } return out('some', n === 2 ? 'and saw smoke' : 'and they got warm'); }
    if (is(STICK, FIRE)) { this.fire = Math.min(70, this.fire + 14); return out('good', 'and the fire grew'); }
    if (is(FIRE, WOOD)) { this.wood -= 1; this.fire = Math.min(110, this.fire + 38); return out('good', 'and the fire will last'); }
    if (is(STONE, STONE)) { const n = effort(3); if (n >= 3) { this.edges = Math.min(9, this.edges + 1); this.first('edge', p, `${p.name} hit two stones together until one split sharp.`); return out('good', 'and one split sharp'); } if (n === 1 && R() < 0.12) { p.hunger = clip(p.hunger + 0.1); return out('bad', 'and hit a finger'); } return out('some', n === 2 ? 'and one cracked' : 'and sparks flew'); }
    if (is(TREE, EDGE)) { const t = p.tree; if (!t || t.g <= 0) return nothing('but found no tree'); const n = effort(2); if (n >= 2) { t.g = -1; this.wood += 3; if (R() < 0.12) this.edges--; this.first('fell', p, `${p.name} cut a tree down with a sharp stone.`); return out('good', 'and it fell'); } return out('some', 'and made a deep cut'); }
    if (is(STICK, EDGE)) { const n = effort(2); if (n >= 2) { this.spears = Math.min(20, this.spears + 1); if (R() < 0.3) this.edges--; this.first('spear', p, `${p.name} put a sharp stone on a stick.`); return out('good', 'and made a spear'); } return out('some', 'and the stick got a point'); }
    if (is(STICK, WATER)) { if (this.spears && R() < 0.85) { const f = RULES.spear * this.fish; this.fish = clip(this.fish - 0.004); if (R() < 0.04) this.spears--; return out('good', 'and speared a fish', f); } return R() < 0.12 ? out('good', 'and pinned a fish', 1.5) : nothing('and only made a splash'); }
    if (is(WATER, FIRE)) { if (this.food >= 1 || R() < 0.4) { this.first('cook', p, `${p.name} held a fish over the fire and then ate it.`); return out('good', 'and cooked a fish', 1.6); } this.fire = 0; return out('bad', 'and put the fire out'); }
    if (is(BERRY, FIRE)) return out('bad', 'and burned good food', -Math.min(1, this.food));
    if (is(FIRE, FIRE)) { p.hunger = clip(p.hunger + 0.12); return out('bad', 'and got burned'); }
    if (is(TREE, FIRE)) { if (this.rain) return nothing('but it was too wet to burn'); const t = p.tree; let n = 0; if (t) for (const q of this.trees) if (q.g > 0 && Math.hypot(q.x - t.x, q.z - t.z) < 5.5) { q.g = -1; q.ash = 1; n++; this.scorch(q, 0.5); } p.hunger = clip(p.hunger + 0.15); this.tell('fire', `${p.name} set the forest on fire. ${n} trees are gone.`); return out('bad', 'and the forest caught fire'); }
    if (is(WOOD, WOOD)) { const h = this.houses.find(q => q.p < 1); if (!h) return nothing('but there is no room'); this.wood -= 1; h.p = Math.min(1, h.p + 0.25); if (h.p >= 1) { this.first('shelter', p, `${p.name} stacked wood until it kept the wind out.`); return out('good', 'and a shelter stands'); } return out('some', 'and the stack held'); }
    if (is(BERRY, EARTH)) { if (this.food < 0.5 || this.bushes.length >= 44) return nothing('but had none to spare'); const i = this.bushes.length - 16; this.bushes.push({ x: 13 + (i % 6) * 2.1, z: -3 + Math.floor(i / 6) * 2.2, b: 0, g: 0.1, by: p.name, who: p.id, a: p.a }); return out('none', 'and covered it up', -0.5); }
    if (is(EARTH, FIRE)) { const n = effort(3); if (n >= 3) { this.pot++; this.first('pot', p, `${p.name} left wet earth by the fire and it turned hard as stone.`); return out('good', 'and it became a pot'); } return out('some', 'and it began to harden'); }
    if (is(EDGE, EDGE)) { this.edges--; return out('bad', 'and broke a good one'); }
    return nothing(); }
  scorch(q, v) { for (let i = -4; i <= 4; i++) for (let j = -4; j <= 4; j++) { const c = cell(q.x + i * 0.5, q.z + j * 0.5); this.scar[c] = Math.min(1, this.scar[c] + v * Math.max(0, 1 - Math.hypot(i, j) / 4.5)); } }
  choose(p) { const R = this.R, x = this.see(p), v = p.mind.think(x).v, w = this.wants(p); let a = -1; p.why = '';
    if (p.last) { const d = clip(p.last.felt + 0.9 * v - p.last.v, -1.2, 1.2); this.shape(p, p.last.x, p.last.a, RULES.life * d, 'life', RULES.life * d); }
    const near = this.points.filter(o => Math.hypot(o.x - p.x, o.z - p.z) < RULES.reach && this.has(o.k));
    if (p.hunger > 0.5 && R() < 0.6) { a = this.season === 3 ? pair(WATER, WATER) : pair(BERRY, BERRY); p.why = 'hungry'; } // the one thing they are born with
    else if (near.length && R() < 0.8) { const c = PAIRS.map((q, i) => this.has(q[0]) && this.has(q[1]) && near.some(o => q.includes(o.k)) ? (w[i] + 0.012) * (near.some(o => o.with.some(k => pair(o.k, k) === i)) ? 10 : 1) : 0); a = this.draw(c); p.why = 'hint'; }
    else a = this.draw(R() < 0.1 ? w.map(q => q > 0 ? 1 : 0) : w);
    if (!p.why && this.share(p, a)[1] > 0.45) p.why = 'you'; p.a = a; p.now = { x, v }; p.bush = p.tree = null; const [k, m] = PAIRS[a]; p.legs = k === m ? [this.spot(k, p)] : [this.spot(k, p), this.spot(m, p)]; if (k === FIRE || (m !== FIRE && k === EARTH)) p.legs.reverse(); [p.tx, p.tz] = p.legs.shift(); p.state = 'walk'; p.asked = this.t; }
  draw(w) { let u = this.R() * w.reduce((a, b) => a + b, 0), i = 0; while (i < w.length - 1 && (u -= w[i]) > 0) i++; while (w[i] === 0 && i > 0) i--; return i; }
  finish(p) { const [a, b] = PAIRS[p.a], R = this.R; const o = this.has(a) && this.has(b) ? this.deed(p) : { kind: 'none', say: 'but it was gone', food: 0 }; this.food = Math.max(0, this.food + o.food);
    const novel = o.kind === 'good' && !p.know[p.a] ? 0.45 : o.kind === 'some' ? 0.1 : 0, full = clip(this.food / this.people.length / 5), felt = Math.max(0, o.food) * 0.3 * (1.1 - full + p.hunger) + novel - (o.kind === 'none' ? 0.09 : 0) - (o.kind === 'bad' ? 0.7 : 0) - 0.03 + (o.kind === 'good' && !o.food ? 0.12 : 0);
    const knew = p.know[p.a] || 0; if (o.kind === 'good') p.know[p.a] = clip(knew + 0.6); const m = p.last = { ...p.now, a: p.a, felt, kind: o.kind, say: o.say, touched: 0, s: this.season, why: p.why, t: this.t }; p.mem.push(m); if (p.mem.length > 24) p.mem.shift(); this.note(p, m, knew);
    for (const q of this.people) if (q !== p && Math.hypot(q.x - p.x, q.z - p.z) < 7) { if (o.kind !== 'none') this.shape(q, m.x, m.a, o.kind === 'bad' ? -RULES.saw * 2 : o.kind === 'good' ? RULES.saw * 2 : RULES.saw * 0.6, 'others'); if (o.kind === 'good') q.know[p.a] = clip((q.know[p.a] || 0) + 0.12); if (R() < 0.3) this.talk(p, q, R() < 0.5 ? a : b); }
    p.state = 'idle'; p.timer = 0.9 + R() * 0.6; }
  // The few moments worth a god's attention: a near miss, something new to that person, harm, or a useless habit. Daily routine is left out.
  note(p, m, knew) { const daily = m.a === pair(BERRY, BERRY) || m.a === pair(WATER, WATER), last = p.mem.slice(-3), why = m.kind === 'bad' ? 'harm' : m.kind === 'some' && knew <= 0.5 ? 'almost' : m.kind === 'good' && !daily && knew <= 0.5 ? 'new' : m.kind === 'none' && !daily && last.length === 3 && last.every(q => q.a === m.a && q.kind === 'none') ? 'habit' : ''; m.note = why; if (!why) return;
    const old = this.moments.find(o => o.who === p.id && o.m.a === m.a); this.moments = this.moments.filter(o => o !== old); this.moments.push({ id: ++this.told, who: p.id, m, why, n: old && !old.m.touched ? old.n + 1 : 1 }); if (this.moments.length > 12) this.moments.shift(); }
  // Two people and one thing: the speaker makes a sound; if the other knows it, both keep only that sound. Shared words come out of this on their own.
  talk(p, q, k) { if (p.age < 0.5) return; if (!p.words[k]) p.words[k] = this.sound(); p.says = { w: p.words[k], k, t: this.t }; if (q.words[k] !== p.words[k]) { q.words[k] = !q.words[k] || this.R() < 0.6 ? p.words[k] : q.words[k]; return; }
    const w = p.words[k]; if (!this.firsts.word && this.people.length > 3 && this.people.filter(o => o.words[k] === w).length > this.people.length * 0.7) this.first('word', p, `“${w}” now means ${THINGS[k]} to almost everyone.`); }
  word(k) { const c = {}; for (const p of this.people) if (p.words[k]) c[p.words[k]] = (c[p.words[k]] || 0) + 1; const [w, n] = Object.entries(c).sort((a, b) => b[1] - a[1])[0] || []; return n > this.people.length * 0.6 ? w : ''; }
  // --- your hand ---
  touch(p, sign, m = p.last) { if (!m) return { no: `${p.name} has not done anything yet` }; if (m.touched) return { no: `${p.name} already felt that. Wait for the next try` }; m.touched = sign;
    const before = this.wants(p)[m.a], n = m.kind === 'some' ? 1.25 : 1; this.shape(p, m.x, m.a, sign * RULES.touch * n, 'you'); if (sign > 0) this.shape(p, this.see(p), m.a, 0.35, 'you'); else this.shape(p, this.see(p), m.a, -0.35, 'you');
    let saw = 0; for (const q of this.people) if (q !== p && Math.hypot(q.x - p.x, q.z - p.z) < 7) { this.shape(q, m.x, m.a, sign * 0.12, 'others'); saw++; } return { a: m.a, from: before, to: this.wants(p)[m.a], saw }; }
  // A hint is a thing you put down. People close by get curious about it, and about whatever lies or stands right next to it.
  place(x, z, but) { const d = (a, b) => Math.hypot(a - x, b - z); if (height(x, z) < 0.45) return WATER; for (const k of [FIRE, EARTH, EDGE, WOOD, STONE, STICK]) if (k !== but && this.has(k) && PLACES[k].some(q => d(...q) < 3)) return k; if (this.bushes.some(b => b.g >= 1 && d(b.x, b.z) < 2.2)) return BERRY; if (this.trees.some(t => t.g > 0.6 && d(t.x, t.z) < 2.6)) return TREE; return -1; }
  drop(k, x, z) { if (this.points.length > 3) this.points.shift(); const with_ = this.points.filter(o => Math.hypot(o.x - x, o.z - z) < 4.5).map(o => o.k), at = this.place(x, z, k); if (at >= 0) with_.push(at); if (!with_.length && [STICK, STONE, WOOD].includes(k)) with_.push(k); /* you always put down two of these */ const o = { k, x, z, left: RULES.point, with: with_, id: ++this.told }; this.points.push(o); return { near: this.people.filter(p => Math.hypot(p.x - x, p.z - z) < RULES.reach).length, with: with_ }; }
  carve(p, m = p.last) { if (!this.firsts.edge) return { no: 'Nobody has anything sharp to carve with yet' }; if (!m) return { no: `${p.name} has not done anything yet` }; if (this.stones.length >= 5) return { no: 'The island holds five stones. Topple one first' };
    const [x, z] = [[-4.3, 7.5], [4.4, 8.4], [0, 9], [-1.7, -1], [1.9, -1.2]].find(([x, z]) => !this.stones.some(q => q.x === x && q.z === z)), st = { x, z, m: { x: m.x, a: m.a, say: m.say, kind: m.kind }, s: m.s, by: p.name, year: this.year }; this.stones.push(st); return { stone: st }; }
  topple(st) { this.stones = this.stones.filter(q => q !== st); }
  // --- time ---
  step(dt) { const R = this.R, was = this.season; this.t += dt; const s = this.season;
    if (s !== was) { this.rain = 0; if (s === 0) for (const b of this.bushes) { if (b.g < 1) { b.g = 1; const p = this.people.find(q => q.id === b.who) || this.people[0]; if (p) { this.first('sow', p, `The berries ${b.by} buried came up as new bushes.`); for (const q of this.people) { this.shape(q, this.see(q), b.a, q === p ? 0.3 : 0.12, 'life'); q.know[b.a] = clip((q.know[b.a] || 0) + 0.4); } } } b.b = 1; } if (s === 3) for (const b of this.bushes) b.b = 0; }
    if (R() < dt / 7) this.rain = R() < 0.25 ? 1 : 0; this.fire = Math.max(0, this.fire - dt * (this.rain && s !== 3 ? 1.8 : 1)); for (const o of this.points) o.left -= dt; this.points = this.points.filter(o => o.left > 0); this.moments = this.moments.filter(o => this.t - o.m.t < RULES.recall && !o.m.touched && !o.gone);
    for (const p of [...this.people].sort(() => R() - 0.5)) { p.age += dt / YEAR; p.eat += dt;
      if (p.eat > 5) { p.eat -= 5; const f = Math.min(1, this.food); this.food -= f; const cold = s === 3 ? (this.fire ? 0 : 0.06) + (this.homes * 5 >= this.people.length ? 0 : 0.03) : 0; p.hunger = clip(p.hunger + (1 - f) * 0.1 - f * 0.14 + cold); if (p.hunger > 0.92 && R() < RULES.starve) p.dead = s === 3 && !this.fire ? 'cold' : 'hunger'; }
      if (p.age > p.life) p.dead = 'old age';
      if (p.state === 'walk') { const dx = p.tx - p.x, dz = p.tz - p.z, d = Math.hypot(dx, dz), v = 7.5 * dt; if (d < v) { p.x = p.tx; p.z = p.tz; if (p.legs.length) [p.tx, p.tz] = p.legs.shift(); else { p.state = 'work'; p.timer = 1.9; } } else { p.x += dx / d * v; p.z += dz / d * v; const c = cell(p.x, p.z); this.wear[c] = Math.min(1, this.wear[c] + dt * 1.1); } }
      else if ((p.timer -= dt) <= 0) { if (p.state === 'work') this.finish(p); else this.choose(p); } }
    this.bury(); const n = this.people.length;
    if (n && n < 50 && n < 11 + this.homes * 4 && this.food / n > RULES.plenty) for (const p of [...this.people]) if (p.age > 2 && R() < dt * RULES.birth) { const b = this.person(0, p.x, p.z); this.people.push(b); this.tell('birth', `${b.name} was born to ${p.name}.`); }
    if ((this.evening -= dt) < 0) { this.evening = 5; this.gather(); } if ((this.slow += dt) > 1) { this.slow -= 1; this.land(); } }
  bury() { const dead = this.people.filter(p => p.dead); if (!dead.length) return; this.people = this.people.filter(p => !p.dead); this.moments = this.moments.filter(o => !dead.some(p => p.id === o.who)); for (const p of dead) { this.tell('death', p.dead === 'old age' ? `${p.name} died of old age.` : p.dead === 'cold' ? `${p.name} froze in winter.` : `${p.name} starved.`);
      for (const key of ['fire', 'edge', 'spear', 'pot']) { const a = pair(...NEEDS[key]); if (this.firsts[key] && (p.know[a] || 0) > 0.5 && !this.people.some(q => (q.know[a] || 0) > 0.5)) this.tell('lost', `${p.name} was the last who knew: ${FIRSTS[key].toLowerCase()}. It has to be found again.`); } } if (!this.people.length) this.tell('gone', 'Everyone is gone.'); }
  gather() { const R = this.R, L = this.people; for (const p of L) { const q = L[Math.floor(R() * L.length)], good = q.mem.filter(m => m.kind === 'good'), m = good[Math.floor(R() * good.length)]; // without a shared word you can only learn what you see
      if (m && q !== p && PAIRS[m.a].some(k => p.words[k] && p.words[k] === q.words[k])) { this.shape(p, m.x, m.a, RULES.tell * (p.age < 2 ? 3 : 1), 'others'); p.know[m.a] = clip((p.know[m.a] || 0) + 0.2); }
      if (this.stones.length) { const st = this.stones[Math.floor(R() * this.stones.length)]; this.shape(p, st.m.x, st.m.a, RULES.stone * 2, 'stone'); if (st.m.kind === 'good') p.know[st.m.a] = clip((p.know[st.m.a] || 0) + 0.12); } } }
  land() { const R = this.R, y = 1 / YEAR, f = this.forest; this.fish = clip(this.fish + 2.6 * y * this.fish * (1 - this.fish) + 0.0003); this.food *= 1 - (this.pot ? 0.003 : RULES.rot); for (const b of this.bushes) if (b.g >= 1 && this.season < 3) b.b = clip(b.b + 0.012);
    for (const t of this.trees) { if (t.g > 0 && t.g < 1) t.g = Math.min(1, t.g + y / 3); else if (t.g < 0 && R() < 0.06 * y * f) t.g = 0.05; } for (const h of this.houses) if (h.p >= 1 && R() < y / 9) h.p = 0.75; for (let i = 0; i < 260; i++) this.wear[Math.floor(R() * G * G)] *= 0.9;
    if (f < 0.55 && this.rain) { const bare = this.trees.filter(t => t.g < 0 && height(t.x, t.z) > 2), t = bare[Math.floor(R() * bare.length)]; if (t) { this.soilCap = clip(this.soilCap - 0.0014, 0.3); this.scorch(t, 0.3); } } }
  // --- keeping it ---
  save() { const r = a => Array.from(a, v => Math.round(v * 1e3) / 1e3), M = m => ({ ...m, x: r(m.x) }), { R, moments, people, wear, scar, stones, ...rest } = this;
    return JSON.stringify({ ...rest, wear: r(wear), scar: r(scar), stones: stones.map(s => ({ ...s, m: M(s.m) })), people: people.map(p => ({ ...p, tree: null, bush: null, legs: [], state: 'idle', timer: 0.5, now: null, last: null, ledger: p.ledger.map(r), mem: p.mem.map(M), mind: [r(p.mind.W), r(p.mind.P), r(p.mind.V)] })) }); }
  static load(txt) { const d = JSON.parse(txt), w = new Island(d.seed); Object.assign(w, d); w.R = rng(d.seed + Math.floor(d.t * 10)); w.wear = Float32Array.from(d.wear); w.scar = Float32Array.from(d.scar); for (const p of w.people) { const m = new Mind(NIN, PAIRS.length, () => 0.5); [m.W, m.P, m.V] = p.mind.map(a => Float64Array.from(a)); p.mind = m; p.last = p.mem.at(-1) || null; } return w; }
}
