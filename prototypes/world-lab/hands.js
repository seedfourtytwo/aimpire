// What hands can do to lumps: pound together, soak, wash, strike, and put in a fire. These move matter about; matter.js decides what comes of it.
import { B, NB, EARTH } from './blocks.js';
import { lump, copy, dry, mass, feel, parts, scale } from './matter.js';
import { pass } from './laws.js';

/** Break up two lumps and work them together. Every block is kept. */
export function mix(a, b) {
  const t = lump({}), ma = dry(a), mb = dry(b), M = Math.max(1e-9, ma + mb), oa = parts(a).organic, ob = parts(b).organic, avg = k => (a[k] * ma + b[k] * mb) / M, crumb = x => x.bond > 0.5 && !x.molten ? Math.max(0.1, Math.min(0.6, x.grain + 0.15)) : x.grain;
  for (let i = 0; i < NB; i++) t.s[i] = a.s[i] + b.s[i];
  t.wet = a.wet + b.wet; t.fizz = a.fizz + b.fizz; t.carb = a.carb + b.carb; t.T = (a.T * mass(a) + b.T * mass(b)) / (mass(a) + mass(b)); t.weave = oa + ob > 0 ? (a.weave * oa + b.weave * ob) / (oa + ob) * 0.85 : 0;
  t.grain = (crumb(a) * ma + crumb(b) * mb) / M; t.bond = 0; for (const k of ['cooked', 'foul', 'sour']) t[k] = avg(k); return t;
}
export function pound(a) { const t = copy(a), p = feel(a); if (p.tough > 0.45 || p.flows) return t; t.bond *= 0.05; t.grain = Math.min(t.grain, 0.12); t.weave *= 0.6; t.chill = 0; return t; }
export function soak(a, kg = dry(a) * 0.3) { const t = copy(a), room = feel(a).soak; t.wet += kg * (0.1 + 0.9 * room); if (t.bond < 0.2) t.wet = Math.max(t.wet, a.wet + kg); return t; }
/** Pour water through: what dissolves leaves with it. Returns [what stays, the water that ran through]. */
export function wash(a) { const t = copy(a), take = feel(a).soak > 0.3 ? 0.85 : 0.1, l = lump({}, { bond: 0, wet: dry(a) }), sal = t.s[B.salt] * take; t.s[B.salt] -= sal; l.s[B.salt] = sal; t.wet = Math.max(t.wet, dry(a) * 0.2); return [t, l]; }

// Heat people can reach, and what it asks for. air: how much of it gets to the lump.
export const FIRES = { sun: { T: 38, h: 24, damp: 0.2 }, beside: { T: 130, h: 6 }, camp: { T: 760, h: 5 }, blown: { T: 1080, h: 5 }, furnace: { T: 1360, h: 7 } };
/** Fire heat follows from the fuel: how much ember and slick, how dry, how much air, and whether walls keep the heat in. */
export function fireHeat(fuel, { blown = 0, walls = 0 } = {}, w = EARTH) { const q = feel(fuel, w).burns; return q < 0.12 ? 20 : 540 + 400 * q + blown * (230 + 120 * q) + walls * 110; }

/** Heat a lump, then let it cool in air or in water, one step at a time, so a screen can show it. Yields { t, bead, did }. */
export function* heating(a, { T, h = 5, air = 1, dunk = false, damp = 0.5 }, w = EARTH) {
  const t = copy(a), did = new Set(); let bead = null;
  const step = (env, dt) => { const o = pass(t, env, dt, w); o.did.forEach(d => did.add(d)); if (o.bead) bead = bead ? join(bead, o.bead) : o.bead; return { t, bead, did, now: o, env }; };
  for (let i = 0; i < Math.round(h * 4); i++) yield step({ T, air, damp }, 0.25);
  const cool = dunk ? { T: 15, air: 0, dunk: true } : { T: 15, air: T < 200 ? air : 0.1, damp }; // the lump cools under its own ashes
  for (let i = 0; i < (dunk ? 5 : 8); i++) { const r = step(cool, dunk ? 0.1 : 0.5); if (bead) pass(bead, { ...cool, air: 0 }, dunk ? 0.1 : 0.5, w); yield r; }
}
export function heat(a, how, w = EARTH) { let last = { t: copy(a), bead: null, did: new Set() }; for (const s of heating(a, how, w)) last = s; return last; }
function join(a, b) { const t = copy(a); for (let i = 0; i < NB; i++) t.s[i] += b.s[i]; t.carb += b.carb; return t; }
/** Leave a lump outdoors for some days. */
export function wait(a, days, { T = 16, air = 1, damp = 0.55 } = {}, w = EARTH) { const t = copy(a), did = new Set(); for (let i = 0; i < Math.ceil(days / 2); i++) pass(t, { T, air, damp }, 48, w).did.forEach(d => did.add(d)); return { t, did }; }
export { scale };
