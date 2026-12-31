// What lies on the island before anyone touches it: mixes of blocks and how they are held together. Shares are by weight.
import { lump } from './matter.js';
const bed = { bond: 1, grain: 0.7 }, grown = { bond: 0.6, grain: 0.3 };
export const NATURE = {
  granite: { name: 'Granite', make: () => lump({ rock: 0.7, clay: 0.17, salt: 0.07, grey: 0.02, breath: 0.01, lime: 0.02 }, bed) },
  flint: { name: 'Flint', make: () => lump({ rock: 0.98, lime: 0.01, water: 0.01 }, { bond: 1, grain: 0.02 }) },
  sand: { name: 'Sand', make: () => lump({ rock: 0.95, clay: 0.02, lime: 0.02, grey: 0.007, breath: 0.003 }, { bond: 0, grain: 0.5 }) },
  clay: { name: 'River clay', make: () => lump({ clay: 0.62, rock: 0.22, water: 0.07, salt: 0.03, grey: 0.042, breath: 0.018 }, { bond: 0.05, grain: 0.04, wet: 0.26 }) },
  chalk: { name: 'Chalk', make: () => lump({ lime: 0.55, clay: 0.02 }, { bond: 0.55, grain: 0.15, fizz: 0.43 }) },
  shell: { name: 'Shells', make: () => lump({ lime: 0.54, life: 0.03 }, { bond: 0.9, grain: 0.1, fizz: 0.42 }) },
  salt: { name: 'Sea salt', make: () => lump({ salt: 0.98, lime: 0.02 }, { bond: 0.2, grain: 0.4 }) },
  greenstone: { name: 'Green stone', make: () => lump({ red: 0.42, breath: 0.106, rock: 0.4, clay: 0.05, grey: 0.01, water: 0.02 }, bed) },
  blacksand: { name: 'Heavy dark pebbles', make: () => lump({ pale: 0.66, breath: 0.19, rock: 0.13, grey: 0.02 }, { bond: 1, grain: 0.4 }) },
  redearth: { name: 'Red earth', make: () => lump({ grey: 0.52, breath: 0.224, rock: 0.13, clay: 0.08, water: 0.04 }, { bond: 0.4, grain: 0.2 }) },
  wood: { name: 'Dry wood', make: () => lump({ ember: 0.43, water: 0.46, slick: 0.06, life: 0.01, salt: 0.006, lime: 0.012 }, { ...grown, weave: 0.8, wet: 0.08 }) },
  reed: { name: 'Reeds', make: () => lump({ ember: 0.4, water: 0.44, slick: 0.02, life: 0.02, salt: 0.03, rock: 0.05 }, { bond: 0.3, grain: 0.3, weave: 0.9, wet: 0.1 }) },
  resin: { name: 'Tree resin', make: () => lump({ slick: 0.72, ember: 0.26, water: 0.02 }, { bond: 0.5, grain: 0 }) },
  fat: { name: 'Fat', make: () => lump({ slick: 0.93, life: 0.03, ember: 0.04 }, { bond: 0.2, grain: 0, wet: 0.04 }) },
  meat: { name: 'Meat', make: () => lump({ life: 0.75, slick: 0.17, salt: 0.02, ember: 0.05 }, { bond: 0.3, grain: 0.1, weave: 0.35, wet: 2 }) },
  bone: { name: 'Bone', make: () => lump({ lime: 0.55, life: 0.32, breath: 0, slick: 0.05, water: 0.06, salt: 0.02 }, { bond: 0.85, grain: 0.1, weave: 0.5, fizz: 0.02 }) },
  berry: { name: 'Berries', make: () => lump({ ember: 0.4, water: 0.44, life: 0.1, slick: 0.02, salt: 0.01 }, { bond: 0.1, grain: 0.1, weave: 0.05, wet: 3 }) },
  water: { name: 'Water', make: () => lump({}, { bond: 0, grain: 0, wet: 1 }) },
};
