// What a lump of anything is and how it feels. Shape is not here: an object is a grid of cells that each point at a lump like this (see cell()).
// A lump: s = kilograms of each block; wet = kilograms of free water; fizz = gas locked in lime (kg);
// weave = grown fibre 0..1; bond = loose 0 .. solid 1; grain = fine 0 .. coarse 1; T = degrees; plus cooked, foul, sour, chill (cooled fast), carb (ember dissolved in grey metal, kg).
import { B, NB, INFO, EARTHS, METALS, EARTH } from './blocks.js';
export const clamp = (v, a = 0, b = 1) => v < a ? a : v > b ? b : v, ease = (rate, dt) => 1 - Math.exp(-rate * dt), ramp = (v, a, b) => clamp((v - a) / (b - a));
const bump = (x, peak) => { const v = x / peak; return v <= 0 ? 0 : v * Math.exp(1 - v); }; // 0 at none, 1 at the peak, falling after
const { water: W, breath: O, ember: E, slick: K, life: L, clay: C, lime: LI, salt: S, grey: G } = B, NONE = 9999;

export function lump(mix = {}, st = {}) { const s = new Float64Array(NB); for (const k in mix) s[B[k]] = mix[k]; return { s, wet: 0, fizz: 0, weave: 0, bond: 1, grain: 0.5, T: 15, cooked: 0, foul: 0, sour: 0, chill: 0, carb: 0, molten: false, ...st }; }
export const copy = t => ({ ...t, s: t.s.slice() });
export const dry = t => { let m = t.fizz; for (let i = 0; i < NB; i++) m += t.s[i]; return m; };
export const mass = t => dry(t) + t.wet;
export function scale(t, f) { const c = copy(t); for (let i = 0; i < NB; i++) c.s[i] *= f; c.wet *= f; c.fizz *= f; c.carb *= f; return c; }

/** Split a lump into the parts that behave as one: earths, bare metal, metal bound with breath (ore, rust), and living stuff. bare and ox are per block. */
export function parts(t) {
  const s = t.s, bare = new Float64Array(NB), ox = new Float64Array(NB); let br = s[O], metal = t.carb, oxide = 0, earth = t.fizz;
  for (const i of METALS) { const h = INFO[i].hold, m = Math.min(s[i], br / h); ox[i] = m; bare[i] = s[i] - m; br = Math.max(0, br - m * h); metal += bare[i]; oxide += m; }
  for (const i of EARTHS) earth += s[i];
  oxide += s[O]; const ember = Math.max(0, s[E] - t.carb), organic = ember + s[K] + s[L];
  return { bare, ox, metal, oxide, earth, ember, organic, mineral: earth + oxide, all: earth + oxide + metal + organic + s[W] };
}
/** Where the earths in a lump start to flow. Mixtures melt lower than their parts. */
export function earthMelt(t, w = EARTH, p = parts(t)) {
  let M = p.oxide, T = p.oxide * 1450; for (const i of EARTHS) { M += t.s[i]; T += t.s[i] * INFO[i].melt; } if (M <= 1e-12) return NONE;
  T /= M; for (const [a, b, v] of w.flux) T -= v * (t.s[a] / M) * ((b < 0 ? p.oxide : t.s[b]) / M); return Math.max(720, T);
}
/** Where the bare metal in a lump starts to flow. */
export function metalMelt(t, w = EARTH, p = parts(t)) {
  const m = p.metal - t.carb; if (m <= 1e-12) return NONE; let T = 0; for (const i of METALS) T += p.bare[i] / m * INFO[i].melt;
  for (const [a, b, , , drop] of w.alloy) T -= drop * p.bare[a] / m * p.bare[b] / m; if (p.bare[G] > 0) T -= p.bare[G] / m * Math.min(0.045, t.carb / p.bare[G]) * 8800; return Math.max(200, T);
}
/** How hard and how brittle the bare metal is. Mixing two makes both harder up to a point, then brittle. */
function metalFeel(t, w, p) {
  const m = p.metal - t.carb; if (m <= 1e-12) return [0, 0]; let h = 0, br = 0; for (const i of METALS) h += p.bare[i] / m * INFO[i].hard;
  for (const [a, b, peak, lift] of w.alloy) { const x = p.bare[a] / m, y = p.bare[b] / m; if (x + y > 0.02 && y > 0) { h += (x + y) * lift * bump(y / (x + y), peak); br += (x + y) * ramp(y / (x + y), peak * 1.6, peak * 2.7) * ramp(x / (x + y), 0.1, 0.5); } }
  const g = p.bare[G] / m, c = p.bare[G] > 0 ? t.carb / p.bare[G] : 0, k = bump(c, w.steel.peak); return [h + g * ((w.steel.lift + w.steel.quench * t.chill) * k + ramp(c, 0.02, 0.04) * 2.5), clamp(br + g * (ramp(c, 0.013, 0.035) + t.chill * k * 0.35))];
}

/** Everything a person could notice about a lump. Always worked out from the mix, never stored. */
export function feel(t, w = EARTH) {
  const s = t.s, p = parts(t), D = Math.max(1e-9, dry(t)), M = D + t.wet, sh = i => s[i] / D, wd = t.wet / D, wetness = t.wet / M;
  const eMelt = earthMelt(t, w, p), mMelt = metalMelt(t, w, p), min = p.mineral / D, met = p.metal / D, org = clamp(1 - min - met), slick = sh(K);
  let eh = t.fizz * INFO[LI].hard + p.oxide * 5; for (const i of EARTHS) eh += s[i] * INFO[i].hard; eh /= Math.max(1e-9, p.mineral);
  const [mh, mBrittle] = metalFeel(t, w, p), oh = 0.5 + 2.6 * t.weave * (1 - wetness * 0.8) + (p.organic > 0 ? p.ember / p.organic : 0);
  const loose = org * (1 - t.weave), soft = clamp(1 - wetness * 1.6 * (1 - t.bond)); // loose char or fat weakens what it sits in
  let hard = (min * eh * (0.12 + 0.88 * t.bond ** 1.6) * clamp(1 - loose * 1.6) + met * mh * (met > 0.5 ? 1 : 0.5) * (0.4 + 0.6 * t.bond) + org * oh * (0.35 + 0.65 * Math.max(t.bond, t.weave))) * soft;
  let tough = min * (0.04 + 0.22 * t.grain * t.bond + 0.05 * t.bond) * (1 - 0.6 * t.chill) + met * (0.95 - 0.8 * mBrittle) * t.bond + org * (0.06 + 0.8 * t.weave) + (t.weave > 0.2 && org < 0.6 ? 1.2 * org * t.weave * Math.max(t.bond, 0.4) : 0); // fibre bridges cracks
  const wetOK = clamp(1 - Math.abs(wd - 0.28) / 0.24), hotSoft = met > 0.5 ? ramp(t.T, mMelt * 0.45, mMelt * 0.8) : 0, glassSoft = min > 0.6 ? ramp(t.T, eMelt * 0.72, eMelt * 0.95) : 0, pasty = sh(LI) * (sh(W) > 0.03 ? 1.4 : 0);
  let shape = clamp(Math.max((sh(C) * 1.6 + pasty + sh(L) * (1 - t.weave) * 0.8) * wetOK * clamp(1 - 2 * t.bond) * (1 - t.grain * 0.7), hotSoft, glassSoft, slick * ramp(t.T, 5, 60) * (1 - t.weave) * 1.3, met * (1 - mBrittle) * clamp(1 - mh / 6) * 0.6));
  const stick = clamp(Math.max(sh(L) * t.cooked * ramp(wd, 0.05, 0.3) * 1.6, slick * ramp(sh(E), 0.02, 0.3) * 2.2 * (1 - t.weave) * (0.4 + 0.6 * ramp(t.T, 20, 60)), (sh(C) + pasty) * wetOK * (1 - t.bond) * 0.45)), flows = min > 0.5 && t.T >= eMelt || met > 0.5 && t.T >= mMelt || slick > 0.5 && t.T > 45 || wd > 1.2 && t.weave < 0.2;
  if (flows) { hard = 0; tough = 0; shape = 0; } hard = clamp(hard * (1 - Math.max(hotSoft, glassSoft) * 0.8), 0, 10);
  let stain = 0; for (const i of METALS) stain += p.ox[i] / D * (i === G ? 1 : 0.4);
  const eat = (s[L] * 1.6 + s[K] * 0.9 * (1 - 0.95 * ramp(sh(E), 0.06, 0.25)) + Math.min(p.ember, s[W]) * 0.7 * (1 - t.weave)) * (1 - t.weave * 0.9) * (0.5 + 0.5 * t.cooked), harm = clamp(t.foul + ramp(sh(S), 0.06, 0.3) + ramp((p.oxide - p.ox[G]) / D, 0.02, 0.1));
  const pores = 1 - 0.55 * (1 - Math.max(t.bond, t.weave * 0.5)) - 0.35 * t.weave * org; let vol = t.fizz / 2.6 + t.wet; for (let i = 0; i < NB; i++) vol += s[i] / INFO[i].dens;
  return {
    hard, tough: clamp(tough), shape, stick, flows, dens: vol > 0 ? pores * M / vol : 0, edge: clamp(hard / 7.5) * clamp(1 - t.grain * 1.3) * (tough < 0.3 || met > 0.5 ? 1 : 0.3), bend: clamp(t.weave * org * (0.55 + wetness * 1.5) + met * (1 - mBrittle) * clamp(1 - mh / 7) * 0.7),
    burns: clamp((p.ember * 1.05 + s[K] * 1.5 + s[L] * 0.6 - s[W] * 0.3) / D * 1.1 - wetness * 1.6), food: clamp(eat / D * (1 - harm) * 1.1), harm, soak: clamp((1 - t.bond) * 0.9 + t.weave * 0.4 * org) * clamp(1 - slick * 4),
    shine: clamp(met * t.bond * 1.1 + (min > 0.8 && t.grain < 0.2 ? t.bond * 0.6 : 0)), clear: min > 0.93 && t.bond > 0.8 && t.grain < 0.2 ? clamp(1 - stain * 14 - sh(W) * 50 - sh(C) * 2.2 - loose * 30) : 0,
    carries: met > 0.5 ? 1 : clamp(0.12 * min * t.bond + 0.02), melts: Math.min(min > 0.3 ? eMelt : NONE, met > 0.3 ? mMelt : NONE, slick > 0.4 ? 45 : NONE), wetness, metal: met, living: org, earth: min, sour: t.sour, T: t.T,
  };
}
/** What the shape-and-cells physics needs to know about one cell of this lump: weight, strength when pulled, hardness, grip on others, whether water gets through. gives = how far it stays bent instead of breaking. Work it out once per stuff and keep it. */
export function cell(t, w = EARTH) { const f = feel(t, w); return { weight: clamp(f.dens, 0.15, 9), pull: 0.5 + 8.5 * Math.sqrt(f.tough * clamp(f.hard / 6)), hard: clamp(f.hard, 0.2, 8), grip: 4 * f.stick, leaks: f.soak * Math.max(t.grain, t.weave * f.living) * (1 - t.bond) > 0.25, bend: f.bend, burns: f.burns, melts: f.melts, gives: f.shape, tough: f.tough }; }
