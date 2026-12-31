// THE DATA. Building blocks and the numbers each world hangs on them. To add a block, add one entry to ABOUT (and pairs to FLUX or ALLOY if it acts on others). No other file lists the blocks.
// dens: tonnes per cubic metre. hard: 0 to 10 when solid. melt: degrees Celsius when pure. family decides which laws touch it.
// Metals also need hold (kg of breath per kg when rust or ore) and strip (degrees at which hot ember takes that breath away).
export const ABOUT = {
  rock: { name: 'Rock', family: 'Earths', dens: 2.65, hard: 7, melt: 1700, fuse: 0.62, rgb: [190, 186, 178], says: 'Hard and brittle. Breaks to an edge and melts to glass.' },
  clay: { name: 'Clay', family: 'Earths', dens: 2.6, hard: 6, melt: 1600, fuse: 0.36, rgb: [186, 160, 128], says: 'Takes a shape when wet. Fire makes the shape permanent.' },
  lime: { name: 'Lime', family: 'Earths', dens: 2.9, hard: 3.4, melt: 2500, fuse: 0.62, rgb: [236, 232, 220], says: 'White. Burn it, wet it, and it sets like stone.' },
  salt: { name: 'Salt', family: 'Earths', dens: 2.2, hard: 2.2, melt: 850, fuse: 0.8, rgb: [240, 238, 236], says: 'Dissolves in water, stops rot and helps earths melt.' },
  red: { name: 'Red metal', family: 'Metals', dens: 8.9, hard: 3, melt: 1085, hold: 0.25, strip: 650, stain: [40, 130, 110], rgb: [200, 112, 72], says: 'Soft, and the easiest to win from its ore. Its rust is green.' },
  pale: { name: 'Pale metal', family: 'Metals', dens: 7.3, hard: 1.5, melt: 232, hold: 0.27, strip: 900, stain: [70, 62, 58], rgb: [214, 216, 220], says: 'Melts over a small fire. A little of it hardens red metal.' },
  grey: { name: 'Grey metal', family: 'Metals', dens: 7.9, hard: 4.5, melt: 1538, hold: 0.43, strip: 1080, stain: [156, 62, 34], damp: 1, rgb: [128, 130, 136], says: 'Strong and common, but needs a fierce fire. Rusts. Drinks in ember.' },
  ember: { name: 'Ember', family: 'Living', dens: 1.6, hard: 1.5, melt: 3500, rgb: [34, 32, 32], says: 'The part that burns. When hot, it pulls breath out of ore.' },
  slick: { name: 'Slick', family: 'Living', dens: 0.92, hard: 0.5, melt: 45, rgb: [214, 176, 92], says: 'Fat, wax and resin. Runs when warm, burns bright, keeps water out.' },
  life: { name: 'Life', family: 'Living', dens: 1.3, hard: 1, melt: 3500, rgb: [176, 96, 84], says: 'What feeds people. Boils down to glue. Rots.' },
  water: { name: 'Water', family: 'Movers', dens: 1, hard: 0.5, melt: 0, rgb: [120, 150, 170], says: 'Free, it wets and carries. Locked inside, only fire gets it out.' },
  breath: { name: 'Breath', family: 'Movers', dens: 3, hard: 4, melt: 1500, rgb: [120, 110, 100], says: 'The part of air that feeds fire and turns metal to rust.' },
};
export const BLOCKS = Object.keys(ABOUT), NB = BLOCKS.length, B = Object.fromEntries(BLOCKS.map((k, i) => [k, i])), INFO = BLOCKS.map(k => ABOUT[k]);
const of = fam => BLOCKS.filter(k => ABOUT[k].family === fam).map(k => B[k]);
export const EARTHS = of('Earths'), LIVING = of('Living'), METALS = of('Metals').sort((a, b) => INFO[b].strip - INFO[a].strip); // the metal that clings hardest to breath comes first

// Two earths together melt lower than apart; `rust` is any metal bound with breath. The number is how strongly the pair pulls the melting point down.
export const FLUX = [['rock', 'salt', 3700], ['rock', 'lime', 2600], ['clay', 'lime', 2800], ['clay', 'salt', 2600], ['rock', 'clay', 300], ['rock', 'rust', 2200], ['clay', 'rust', 1600], ['lime', 'rust', 1500]];
// Two metals together are harder than either. Then: the share of the second that works best, how much hardness it adds, and how far the melting point drops.
export const ALLOY = [['red', 'pale', 0.13, 3.4, 500], ['red', 'grey', 0.2, 0.8, 0], ['grey', 'pale', 0.08, 0.9, 200]];
// Ember dissolved in grey metal: best share, hardness it adds, and extra when cooled in water.
export const STEEL = { peak: 0.009, lift: 2.2, quench: 1.6 };

/** Repeatable random numbers. The same seed always gives the same world. */
export function rng(seed) { let a = seed >>> 0; return () => { a = (a + 0x6D2B79F5) >>> 0; let t = a; t = Math.imul(t ^ (t >>> 15), t | 1); t ^= t + Math.imul(t ^ (t >>> 7), t | 61); return ((t ^ (t >>> 14)) >>> 0) / 4294967296; }; }

/** The constants of one world. strange 0 is like Earth; at 1 the blocks act on each other differently, so the best mix of one world is not the best of the next. */
export function makeWorld(seed = 1, strange = 0) {
  const r = rng(seed), wob = amt => 1 + (r() * 2 - 1) * amt * strange;
  return { seed, strange, flux: FLUX.map(([a, b, v]) => [B[a], b === 'rust' ? -1 : B[b], v * wob(0.35)]), alloy: ALLOY.map(([a, b, p, l, d]) => [B[a], B[b], Math.min(0.45, p * wob(0.8)), l * wob(0.8), d]), steel: { peak: STEEL.peak * wob(0.5), lift: STEEL.lift * wob(0.6), quench: STEEL.quench * wob(0.6) } };
}
export const EARTH = makeWorld(1, 0);
