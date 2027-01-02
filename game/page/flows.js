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

/** What the dots and sticks between two peoples stand for, in words. `a` and `b` are how each stands to the other, as `between` tells it. */
export function told({ lines, fights }, [s, t], words, a, b) {
  const own = lines.filter(l => l.from === s && l.to === t || l.from === t && l.to === s), cap = w => w[0].toUpperCase() + w.slice(1), x = a.feels ?? 0, y = b.feels ?? 0, both = (x + y) / 2;
  const WAYS = { '#e8f4ff': l => `${words.tribe(l.from)} showed ${words.tribe(l.to)} things`, '#ffcf4d': l => `${words.tribe(l.from)} gave something to ${words.tribe(l.to)}`, '#d8342a': l => `${words.tribe(l.to)} took something from ${words.tribe(l.from)}` };
  const all = own.map(l => WAYS[l.colour](l)); if (fights.some(f => [f.a, f.b].includes(s) && [f.a, f.b].includes(t))) all.push('there were fights');
  return `${all.length ? `Lately ${words.list(all)}. ` : ''}${Math.abs(x - y) > 0.5 && Math.max(x, y) > 0.1 ? `${cap(words.tribe(x > y ? s : t))} like ${words.tribe(x > y ? t : s)} more than they are liked.` : both > 0.4 ? 'They are friends.' : both < -0.4 ? 'They are enemies.' : both > 0.1 ? 'They get along.' : both < -0.1 ? 'They don’t trust each other.' : 'They hardly care about each other.'}`;
}
