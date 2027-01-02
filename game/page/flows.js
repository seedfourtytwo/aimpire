// What goes from people to people, apart from how it is drawn in `ties.js`.

const LEAST = 0.8; // deeds lately from which it shows
export const LATELY = 8; // and from which it shows no stronger
const KINDS = [[1, '#e8f4ff', 0.13, false], [2, '#ffcf4d', 0.2, false], [3, '#d8342a', 0.22, true]]; // the deed in `lately`, its colour and size, and whether it goes to the one who did it

/** The flows between living peoples: { from, to, colour, size, many }, and where they fight: { a, b, much }. `between(a, b)` as world.js tells it. */
export function flows(peoples, between) {
  const lines = [], fights = [];
  for (const a of peoples) for (const b of peoples) if (a !== b) {
    const { lately } = between(a, b); for (const [deed, colour, size, back] of KINDS) if (lately[deed] >= LEAST && (deed > 1 || [lately, between(b, a).lately].every(l => l[2] < LEAST && l[3] < LEAST))) lines.push({ from: back ? b : a, to: back ? a : b, colour, size, many: Math.min(LATELY, Math.ceil(lately[deed])) });
    if (a < b) { const much = lately[4] + between(b, a).lately[4]; if (much >= LEAST) fights.push({ a, b, much }); }
  }
  return { lines, fights };
}
