// What was named and drawn for things nobody foresaw: a name, a picture, a colour and a shape. Only how they look and what we call them, never what they do.
// Everything that comes from a model passes through `checkStuff` and `checkThing`. What doesn't fit is left out, and the land looks as it always did.
const SIDE = 11, FORMS = { rod: 'stick', lump: 'lump', sheet: 'skin' };
const SAME = 0.16, KIN = 0.6; // how close two mixes are to be one stuff, and two made of the very same things; 2 would be nothing in common

export const far = (a, b) => { let n = 0; for (let i = 0; i < 12; i++) n += Math.abs(a[i] - b[i]); return n; };
export const baked = k => k.cooked > 0.5;
/** Whether two are one stuff, as far as anybody would say. */
export const same = (a, b) => baked(a) === baked(b) && far(a.of, b.of) < (a.from === b.from ? KIN : SAME);

/** The same number for things that look the same, whoever holds them. */
export const print = thing => { let n = 7; const add = v => { n = Math.imul(n, 31) + v | 0; }; thing.cells.forEach(add); for (const k of thing.kinds) { add(k.from); add(Math.round(k.cooked * 4)); } return n; };

let stuffs = [], things = new Map(), version = 0;
export const all = () => ({ stuffs, things: [...things.values()] });
/** Begins with what was kept for this land. */
export function load(kept) { stuffs = kept?.stuffs ?? []; things = new Map((kept?.things ?? []).map(t => [t.print, t])); version++; }
export function keepStuff(s) { stuffs = [...stuffs.filter(o => o.key !== s.key), s]; version++; }
export function keepThing(t) { for (const [p, o] of things) if (o.key === t.key) things.delete(p); things.set(t.print, t); version++; }
export const changes = () => version;

/** What was decided for this stuff, or nothing. Looked up once for each and again after a change. */
export function stuffOf(kind) { if (kind.seen !== version) { kind.seen = version; kind.own = stuffs.find(s => same(s, kind)) ?? null; } return kind.own; }
export function thingOf(thing) { if (!things.size) return null; if (thing.seen !== version) { thing.seen = version; thing.own = things.get(thing.print ??= print(thing)) ?? null; } return thing.own; }
/** The picture that stands for a thing: its own, or that of the newest stuff in it. */
export const iconOf = thing => thing && (thingOf(thing)?.icon ?? thing.kinds.map(stuffOf).find(s => s?.icon)?.icon);

// Checks.
const near = (v, low, high, or) => typeof v === 'number' && Number.isFinite(v) ? Math.min(high, Math.max(low, v)) : or;
/** A few plain words, or nothing. */
export const name = s => { const t = typeof s === 'string' ? s.trim().replace(/\s+/g, ' ').toLowerCase() : ''; return /^\p{L}[\p{L}’' -]{1,27}$/u.test(t) ? t : null; };
/** One line of plain text, cut at a word. */
export const line = (s, most = 160) => { const t = typeof s === 'string' ? s.replace(/[\p{C}<>]/gu, ' ').replace(/\s+/g, ' ').trim() : ''; return t.length > most ? `${t.slice(0, most).replace(/\s\S*$/, '')}…` : t; };

const TAKES = { M: 2, L: 2, H: 1, V: 1, C: 6, S: 4, Q: 4, T: 2, A: 7, Z: 0 };
/** One stroke of a picture, on a square of 24: only commands with fixed places, only numbers, nothing far outside. Null if it is anything else. */
export function stroke(d) {
  if (typeof d !== 'string' || d.length > 500 || !/^\s*M/.test(d) || /[^MLHVCSQTAZ\d\s.,-]/.test(d)) return null;
  const out = []; for (const [, c, rest] of d.matchAll(/([A-Z])([^A-Z]*)/g)) { const n = (rest.match(/-?\d*\.?\d+/g) ?? []).map(Number), k = TAKES[c]; if (k ? !n.length || n.length % k : n.length) return null; if (c !== 'A' && n.some(v => v < -2 || v > 26)) return null; if (c === 'A') for (let i = 0; i < n.length; i += 7) if (n[i] < 0 || n[i + 1] < 0 || n[i] > 30 || n[i + 1] > 30 || ![0, 1].includes(n[i + 3]) || ![0, 1].includes(n[i + 4]) || [n[i + 5], n[i + 6]].some(v => v < -2 || v > 26)) return null; out.push(c + n.map(v => Math.round(v * 100) / 100).join(' ')); }
  return out.join('');
}
/** A picture in one pen, like all others in the game. Needs strokes that fill a good part of the square. */
export function icon(strokes) {
  const ok = (Array.isArray(strokes) ? strokes : []).slice(0, 8).map(s => stroke(s?.d ?? s)).filter(Boolean); if (!ok.length) return null;
  const at = ok.flatMap(d => [...d.matchAll(/[MLCSQT]([^A-Z]*)/g)].flatMap(m => m[1].trim().split(/\s+/).map(Number))), wide = i => { const v = at.filter((_, n) => n % 2 === i); return Math.max(...v) - Math.min(...v); };
  if (Math.max(wide(0), wide(1)) < 9 && !ok.some(d => d.includes('A'))) return null;
  return svg(ok.map(d => `<path d="${d}"/>`).join(''));
}
export const svg = inner => `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${inner}</svg>`;

export const GRAINS = ['smooth', 'specks', 'streaks', 'cracks', 'shine'];
const MAY = 55; // how far a colour may be from what the stuff really has, in each of red, green and blue
/** A colour close to the real one, or nothing. */
export function colour(hex, real) { const m = /^#?([\da-f]{6})$/i.exec(hex ?? ''); return m ? real.map((v, i) => Math.round(Math.min(255, Math.max(0, near(parseInt(m[1].slice(i * 2, i * 2 + 2), 16), v - MAY, v + MAY, v))))) : null; }
/** What a model said about a stuff, as far as it holds. `real` is its colour. */
export function checkStuff(o, real) { return { name: name(o?.name), rgb: colour(o?.colour, real), grain: GRAINS.includes(o?.grain) ? o.grain : null, icon: icon(o?.icon), missing: line(o?.missing) }; }

/** The corners of the square a free part fills, and whether a spot lies in it. */
const inside = (p, x, y) => { const a = p.a, dx = x - p.x, dy = y - p.y, u = dx * Math.cos(a) + dy * Math.sin(a), v = dy * Math.cos(a) - dx * Math.sin(a); return Math.abs(u) <= p.w / 2 + 0.15 && Math.abs(v) <= p.h / 2 + 0.15; };
/** Parts that may replace those worked out from the cells. They must cover what is there, of the stuff that is there, and little else: a drawing may be prettier than the thing, not another thing. */
export function shape(parts, thing) {
  const list = (Array.isArray(parts) ? parts : []).slice(0, 18).map(p => { const kind = thing.kinds[p?.stuff - 1]; if (!kind || !FORMS[p.form]) return null; return { free: true, kind, n: p.stuff, shape: FORMS[p.form], x: near(p.x, 0, SIDE, 0), y: near(p.y, 0, SIDE, 0), w: near(p.long, 0.5, SIDE * 1.5, 1), h: near(p.thick, 0.5, SIDE, 1), a: near(p.turn, -360, 360, 0) * Math.PI / 180, z: near(p.deep, -1.5, 1.5, 0) }; }).filter(Boolean);
  let full = 0, held = 0, right = 0, spill = 0; thing.cells.forEach((c, i) => { const x = i % SIDE + 0.5, y = Math.floor(i / SIDE) + 0.5, on = list.filter(p => inside(p, x, y)); if (c) { full++; if (on.length) held++; if (on.some(p => p.n === c)) right++; } else if (on.length) spill++; });
  return full && held >= full * 0.8 && right >= full * 0.6 && spill <= Math.max(4, full * 0.35) ? list : null;
}
export function checkThing(o, thing) { const parts = shape(o?.parts, thing); return { name: name(o?.name), icon: icon(o?.icon), parts: parts && parts.map(({ kind, ...p }) => p), missing: line(o?.missing) }; }
