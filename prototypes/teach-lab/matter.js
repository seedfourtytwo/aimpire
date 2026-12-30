// What things are made of, and what happens when one meets another. There is no recipe list: every outcome is computed from properties.
// Names are only labels for the player. The people and their brains see the numbers in PROPS, never a name. No drawing, no time, no chance except the given `luck`.
export const PROPS = ['hard', 'sharp', 'long', 'burns', 'bends', 'soft', 'food', 'heavy', 'hot', 'brittle', 'wet'];
const thing = (mat, form, p) => ({ ...Object.fromEntries(PROPS.map(k => [k, 0])), ...p, mat, form, key: `${mat} ${form}` });
// What the island offers. All values are 0 to 1.
export const NATURE = [
  thing('berry', 'raw', { food: 0.5, soft: 0.6, wet: 0.5 }), thing('shell', 'raw', { hard: 0.55, brittle: 0.8, food: 0.25 }),
  thing('wood', 'stick', { hard: 0.35, long: 0.8, burns: 0.8 }), thing('wood', 'tree', { hard: 0.35, long: 1, burns: 0.5, heavy: 1, wet: 0.3 }),
  thing('granite', 'lump', { hard: 0.8, heavy: 0.6, brittle: 0.15 }), thing('flint', 'lump', { hard: 0.9, heavy: 0.4, brittle: 0.8 }), thing('copper ore', 'lump', { hard: 0.6, heavy: 0.8, brittle: 0.4 }),
  thing('clay', 'lump', { soft: 0.9, heavy: 0.4, wet: 0.5 }), thing('reed', 'stalk', { long: 0.7, bends: 0.8, burns: 0.7 }), thing('water', 'pool', { wet: 1, soft: 1 })];
export const FIRE = thing('fire', 'flame', { hot: 0.6 });
const stiff = t => t.long > 0.5 && t.bends < 0.3, fixed = t => ['tree', 'pool', 'flame'].includes(t.form), copy = (t, form, p) => thing(t.mat, form, { ...t, form, ...p });
// store: what they hold now, by key. Returns { kind: good | some | none | bad, make?, how, uses?: keys used up, lights?, food? }
export function meet(a, b, store = {}, luck = 0.5) {
  const none = how => ({ kind: 'none', how: how || 'nothing happened' }), out = (kind, how, more = {}) => ({ kind, how, ...more }), two = f => f(a, b) ? [a, b] : f(b, a) ? [b, a] : null; let m;
  const cord = Object.values(store).find(s => s.n > 0 && s.t.form === 'cord')?.t, coal = Object.values(store).find(s => s.n > 0 && s.t.form === 'charcoal')?.t;
  // Heat: water kills a fire; food cooks; wet clay shapes harden; ore gives metal if the fire is hot enough; thick wood chars; the rest burns.
  if ((m = two((x, y) => x.hot > 0.5 && y.hot <= 0.5))) { const [, y] = m; if (y.form === 'pool') return out('bad', 'the fire went out', { quench: true }); if (y.food > 0.2) return out('good', 'it smelled good and fed them better', { food: 2 * y.food + 0.6, uses: [y.key] });
    if (y.soft > 0.5 && y.form !== 'lump' && y.wet > 0) return out('good', 'it turned hard as stone', { make: copy(y, 'pot', { hard: 0.6, soft: 0, wet: 0, brittle: 0.8 }), uses: [y.key] }); if (y.soft > 0.5) return out('some', 'the outside went hard');
    if (y.mat === 'copper ore' || y.mat === 'copper') { if (!coal) return out('some', 'the fire turned green'); return y.mat === 'copper' ? out('some', 'it glowed and went soft') : out('good', 'something bright ran out of the stone', { make: thing('copper', 'lump', { hard: 0.65, heavy: 0.7, bends: 0.35 }), uses: [y.key, coal.key] }); }
    if (y.form === 'log') return out('good', 'it burned down to black, light lumps', { make: copy(y, 'charcoal', { hard: 0.1, long: 0, burns: 1, heavy: 0.1, brittle: 0.7, wet: 0 }), uses: [y.key] }); if (y.form === 'tree') return out('bad', 'the forest caught fire', { blaze: true }); if (y.burns > 0.3) return out('good', 'the fire grew', { feeds: y.burns, uses: [y.key] }); return none('it got warm and cooled down'); }
  // Joining: with a cord at hand, a stiff long thing carries a sharp one. The result has the best of both. Without one, a pointed stick and an edge fall apart.
  if ((m = two((x, y) => stiff(x) && !fixed(x) && x.heavy < 0.5 && x.sharp < 0.5 && y.sharp > 0.4 && y.long < 0.5)) && (cord || m[0].sharp > 0.3)) { const [x, y] = m; return cord ? out('good', 'it held together', { make: thing(y.mat, 'on a stick', { ...y, long: 0.9, burns: 0.3 }), uses: [x.key, y.key, cord.key] }) : out('some', 'it fit well but fell off'); }
  // Cutting: an edge goes through anything clearly softer than itself. What comes off depends on the shape of what was cut.
  if ((m = two((x, y) => x.sharp > 0.4 && !fixed(x) && y.hard < x.hard - 0.1 && y.sharp < 0.3 && y.hard + y.bends > 0.2 && !y.food))) { const [x, y] = m; if (y.form === 'tree') return x.long > 0.5 || x.heavy > 0.3 ? out('good', 'it fell', { make: thing('wood', 'log', { hard: 0.35, long: 0.6, burns: 0.8, heavy: 0.8 }), count: 3 }) : out('some', 'it made a deep cut'); if (y.long > 0.5 && y.bends < 0.3 && y.form !== 'log') return out('good', 'it got a point', { make: copy(y, 'point', { sharp: 0.45 }), uses: [y.key] }); if (y.bends > 0.5 && y.form === 'stalk') return out('good', 'it came apart in threads', { make: copy(y, 'fibre', { bends: 1, long: 0.6 }), uses: [y.key] }); }
  // Digging and fishing: something long reaches, something sharp holds, something woven catches.
  if ((m = two((x, y) => y.form === 'pool' && !fixed(x) && x.long > 0.5 && (x.sharp > 0.3 || x.form === 'net')))) { const c = m[0].form === 'net' ? 0.9 : 0.35 + m[0].sharp * 0.5; return luck < c ? out('good', 'they caught a fish', { food: 2.4 }) : none('the fish got away'); }
  if ((m = two((x, y) => stiff(x) && !fixed(x) && y.mat === 'clay' && y.form === 'lump'))) return luck < 0.45 ? out('good', 'they dug up a root', { food: 1.2 }) : none('they found only dirt');
  if ((m = two((x, y) => x.food > 0.4 && y.mat === 'clay' && y.form === 'lump'))) return none('they covered it up');
  // Striking: the more brittle of two hard things breaks and leaves an edge as hard as itself. Metal does not break, it flattens to an edge.
  if (a.hard > 0.5 && b.hard > 0.5 && !a.sharp && !b.sharp) { const [x, y] = a.brittle >= b.brittle ? [a, b] : [b, a]; const metal = [a, b].find(t => t.mat === 'copper'), other = metal === a ? b : a; if (metal) return other.hard > 0.6 ? out('good', 'it flattened to a bright edge', { make: copy(metal, 'edge', { sharp: 0.9, hard: 0.85 }), uses: [metal.key] }) : none('it only rang'); if (x.brittle > 0.5 && y.hard >= x.hard - 0.05) return x.hard > 0.8 && luck > 0.5 ? out('some', 'sparks flew') : out('good', 'it split and left an edge', { make: copy(x, 'edge', { sharp: 0.35 + x.hard * 0.5, heavy: x.heavy * 0.6, food: 0 }), uses: [x.key] }); return none('they only got sore hands'); }
  // Rubbing dry, stiff, burnable things.
  if (stiff(a) && stiff(b) && !fixed(a) && !fixed(b) && Math.min(a.burns, b.burns) > 0.5 && !a.wet && !b.wet && Math.max(a.heavy, b.heavy) < 0.5) return luck < 0.3 ? out('good', 'they burned', { lights: true }) : out('some', luck < 0.65 ? 'there was smoke' : 'they got warm');
  // Bending things twist into cord, and cord knots into a net. Bent round something stiff they make a roof.
  if (a.bends > 0.6 && b.bends > 0.6) return a.form === 'cord' && b.form === 'cord' ? out('good', 'the knots held', { make: copy(a, 'net', { long: 0.8 }), uses: [a.key, b.key] }) : a.form === 'fibre' && b.form === 'fibre' ? out('good', 'it became one long cord', { make: copy(a, 'cord', { long: 1 }), uses: [a.key] }) : a.form === 'stalk' && b.form === 'stalk' ? out('some', 'it held for a moment and sprang open') : none();
  if ((m = two((x, y) => x.form === 'stalk' && stiff(y) && !fixed(y)))) return out('good', 'it kept the rain out', { make: thing('reed', 'mat', { long: 0.3, burns: 0.8, bends: 0.4 }), uses: [m[0].key, m[1].key] });
  if ((m = two((x, y) => x.form === 'mat' && stiff(y) && !fixed(y)))) return out('good', 'it held against the wind', { wall: 0.6, uses: [m[0].key] });
  if (a.form === 'log' && b.form === 'log') return out('good', 'the wall stood', { wall: 1, uses: [a.key, b.key] });
  // Soft wet stuff takes the shape you give it.
  if (a.soft > 0.7 && b.soft > 0.7 && (a.mat === 'clay' || b.mat === 'clay')) { if (a.form === 'pool' || b.form === 'pool') return none('it turned to mud'); return out('good', 'it kept the shape of their hands', { make: copy(a.mat === 'clay' ? a : b, 'bowl', { soft: 0.7, wet: 0.3 }), uses: [a.key] }); }
  if (a.food && b.food && a === b) return out('good', 'they ate', { food: 2 * a.food, uses: [] });
  if (a.form === 'pool' && b.form === 'pool') return luck < 0.3 ? out('good', 'they caught a fish by hand', { food: 1.8 }) : none('the fish slipped away');
  return none(); }
