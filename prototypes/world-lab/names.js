// Words and colours for the player only. The people never see these: they only get what feel() returns.
import { B, NB, INFO, EARTHS, METALS, BLOCKS, EARTH } from './blocks.js';
import { feel, parts, dry, lump, scale, clamp } from './matter.js';
import { heat, mix, pound, soak, wash, wait, FIRES } from './hands.js';
import { NATURE } from './nature.js';

/** The colour of a lump, from what is in it. Rust stains earths, char blackens, wetness darkens. */
export function paint(t) {
  const s = t.s, p = parts(t), c = [0, 0, 0]; let n = 0; const add = (rgb, k) => { if (k > 0) { for (let i = 0; i < 3; i++) c[i] += rgb[i] * k; n += k; } };
  for (const i of EARTHS) add(INFO[i].rgb, s[i]); add(INFO[B.lime].rgb, t.fizz); for (const i of METALS) { add(INFO[i].rgb, p.bare[i] * 1.5); add(INFO[i].stain, p.ox[i] * 7); }
  if (s[B.water] > 0.3 * p.organic && p.organic > 0) add(t.cooked > 0.5 ? [140, 88, 56] : t.wet > dry(t) ? [150, 44, 62] : [168, 126, 78], p.ember * 1.6); else add(INFO[B.ember].rgb, p.ember * 5);
  add(INFO[B.slick].rgb, s[B.slick] * 1.4); add(t.cooked > 0.5 ? [126, 78, 48] : INFO[B.life].rgb, s[B.life] * 1.3); if (n < 1e-9) return [90, 140, 170]; const d = 1 - 0.35 * clamp(t.wet / (dry(t) + t.wet)), f = 1 - 0.35 * t.foul; return c.map((v, i) => Math.round(v / n * d * (i === 1 ? 1 : f)));
}
const metalMade = () => { const char = heat(NATURE.wood.make(), { ...FIRES.camp, air: 0.08 }).t, get = (k, f) => heat(mix(pound(NATURE[k].make()), scale(char, f)), { ...FIRES.furnace, air: 0.08 }); const red = get('greenstone', 1).bead, pale = get('blacksand', 1).bead, iron = get('redearth', 1.5); return { char, red, pale, iron: iron.bead || iron.t }; };
/** Earth things to compare with. Each is made by the same laws, not typed in. */
export function earthShelf() {
  const n = k => NATURE[k].make(), { char, red, pale, iron } = metalMade(), F = (a, k, o) => heat(a, { ...FIRES[k], ...o }).t, ash = scale(F(n('wood'), 'camp', { h: 12 }), 40), pot = F(wash(ash)[1], 'beside', { h: 24 }), melt = (a, b, f) => { const h = heat(mix(a, scale(b, f * dry(a) / dry(b))), { T: 1200, air: 0.05 }); return h.bead || h.t; }, paste = soak(F(n('chalk'), 'blown'), 0.5);
  const made = { charcoal: char, ash: scale(ash, 1), pottery: F(n('clay'), 'camp'), stoneware: F(n('clay'), 'blown'), 'dried mud': F(n('clay'), 'sun', { h: 72 }), 'mud and straw brick': F(mix(n('clay'), scale(n('reed'), 0.08)), 'sun', { h: 96 }), glass: F(mix(n('sand'), scale(pot, 0.28 / dry(pot))), 'furnace'), 'burnt lime': F(n('chalk'), 'blown'), mortar: wait(mix(paste, scale(n('sand'), 1.2)), 120).t, copper: red, tin: pale, bronze: melt(red, pale, 0.13), 'cast iron': iron, 'cooked meat': F(n('meat'), 'beside', { h: 2 }), 'dried meat': F(n('meat'), 'sun', { h: 96, damp: 0.1 }), 'pitch glue': mix(n('resin'), scale(pound(char), 0.3)), 'wet mud': mix(n('clay'), soak(n('sand'), 0.4)) };
  for (const k in NATURE) made[NATURE[k].name.toLowerCase()] = n(k); return Object.entries(made).map(([name, t]) => ({ name, v: sense(t) }));
}
const sense = (t, w) => { const f = feel(t, w), c = paint(t); return [f.hard / 5, f.tough * 1.4, f.shape, f.stick, f.burns * 1.3, f.food, f.clear * 1.2, f.dens / 6, f.metal * 1.6, f.living, f.earth, f.flows ? 1 : 0, f.harm * 0.6, f.wetness, f.edge, c[0] / 400, c[1] / 400, c[2] / 400]; };
/** The Earth thing it resembles most, and how far off it is. Under 0.3 is close, over 0.75 is strange. */
export function nearest(t, shelf, w = EARTH) { const v = sense(t, w); let best = null; for (const e of shelf) { const d = Math.hypot(...v.map((x, i) => x - e.v[i])); if (!best || d < best.d) best = { name: e.name, d }; } return best; }

const hue = ([r, g, b]) => { const M = Math.max(r, g, b), m = Math.min(r, g, b), l = (M + m) / 2; if (M - m < Math.max(22, M * 0.2)) return l > 205 ? 'white' : l > 150 ? 'pale grey' : l > 85 ? 'grey' : 'black'; if (l < 60) return 'dark'; if (g >= r && g >= b) return 'green'; if (b > r) return b - g > 15 ? 'blue' : 'blue-green'; return g > r * 0.8 ? (l > 175 ? 'cream' : 'yellow-brown') : g > r * 0.6 ? (l > 140 ? 'tan' : 'brown') : 'red'; };
/** A plain description, such as "Hard, glassy green lump". */
export function describe(t, w = EARTH) {
  if (dry(t) + t.wet < 1e-3) return 'Nothing left'; const f = feel(t, w), a = [], loose = t.bond < 0.2 && t.weave < 0.3, D = dry(t);
  if (D < 0.02 * t.wet) return 'Water'; if (t.foul > 0.4) a.push('foul'); else if (t.sour > 0.4) a.push('sour'); if (f.flows && f.T > 100) a.push('molten'); else if (f.wetness > 0.12) a.push(f.wetness > 0.5 && t.weave < 0.2 ? 'runny' : 'wet');
  if (!f.flows && !(loose && f.wetness < 0.12)) a.push(f.hard > 6 ? 'very hard' : f.hard > 3.5 ? 'hard' : f.hard > 1.6 ? 'firm' : 'soft'); if (f.hard > 1.6 && f.tough < 0.12) a.push('brittle'); else if (f.tough > 0.55) a.push('tough'); if (f.stick > 0.4) a.push('sticky'); if (f.clear > 0.35) a.push('see-through'); else if (f.metal > 0.5) a.push('shiny'); else if (f.earth > 0.8 && t.bond > 0.8 && t.grain < 0.2) a.push('glassy');
  const kind = f.flows ? 'liquid' : f.metal > 0.5 ? (loose ? 'metal grains' : 'metal') : loose ? (f.wetness > 0.12 ? 'paste' : t.grain > 0.35 ? 'grit' : 'powder') : t.weave > 0.5 ? 'fibre' : 'lump'; const s = `${a.slice(0, 3).join(', ')}${a.length ? ' ' : ''}${hue(paint(t))} ${kind}`; return s[0].toUpperCase() + s.slice(1);
}
export const DID = { boil: 'Its water boiled away.', cook: 'It cooked.', char: 'It went black as the water locked inside was driven out.', burn: 'It burned.', fizz: 'A gas left it and it crumbled.', strip: 'Ember pulled the breath out of the ore.', drink: 'The grey metal soaked up ember.', rust: 'Bare metal took breath back and rusted.', slake: 'It grabbed the water and got hot by itself.', set: 'It took gas from the air and began to set.', fuse: 'Its grains gripped each other.', melt: 'It melted.', run: 'Something heavy and bright ran out of it.', harden: 'It set as it cooled.', crack: 'It cracked in the cold water.', chill: 'The cold water locked it hard.', rot: 'It rotted.', sour: 'It turned sour.' };
