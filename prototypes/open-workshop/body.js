// Seven things a body can do with whatever it is holding, and what happens to the body. These are movements, not uses of an invention: any thing can be tried with any movement.
// Outcome: [water, food, warmth] gained. Bare hands give a little of most. The same formulas judge every thing, so nothing is marked as a good idea.
import { S, N, at, HARD, DENS, LEAK, mass, cells, held, stand, keeps, floats, leftmost, drop } from './physics.js';
export const MOVES = ['dip it in water and carry it home', 'lie under it', 'sit on it on the water', 'swing it at something hard', 'push it at something alive', 'climb it', 'pull it through the shallows'];
const end = o => { for (let x = S - 1; x >= 0; x--) { const l = []; for (let y = 0; y < S; y++) if (o.m[at(x, y)]) l.push(at(x, y)); if (l.length) return { x, l }; } return null; };
const BARE = [[0.35, 0, 0], [0, 0, 0], [0, 0, 0], [0, 0.1, 0], [0, 0.15, 0], [0, 0.25, 0], [0, 0.12, 0]];
// Where a tribe lives: which materials lie around (more often = more common), how much each movement gives there, and how fast thirst, hunger and cold grow.
export const PLACES = {
  plain: { mats: [1, 2, 3, 4, 5, 6], gives: [1, 1, 1, 1, 1, 1, 1], need: [0.06, 0.09, 0.09] },
  shore: { mats: [4, 4, 5, 3, 3, 6, 6, 6, 1], gives: [1, 1, 1.3, 0.8, 0.7, 0.4, 1.4], need: [0.06, 0.09, 0.08] },
  forest: { mats: [1, 1, 1, 1, 5, 5, 5, 4, 3], gives: [1, 1, 0.3, 0.9, 1.1, 1.5, 0.5], need: [0.05, 0.09, 0.08] },
  mountain: { mats: [2, 2, 2, 2, 6, 6, 4, 1], gives: [1, 1, 0, 1.4, 1.2, 0.8, 0.4], need: [0.05, 0.1, 0.13] },
  steppe: { mats: [4, 4, 4, 5, 6, 6, 3], gives: [0.8, 1, 0, 1, 1.5, 0.3, 0.3], need: [0.08, 0.09, 0.09] } };
// Every cell somebody hauls costs a little food, so clutter is not free.
export const EFFORT = 0.012;
export function act(o, move, place = PLACES.plain) { const r = use(o, move), k = place.gives[move]; return { left: r.left, out: r.out.map((v, i) => (v > 0 ? v * k : v) - (i === 1 ? EFFORT * cells(o) : 0)) }; }
function use(o, move) { if (!cells(o)) return { out: BARE[move], left: o }; const M = mass(o), g = leftmost(o); let left = o, out = [0, 0, 0];
  if (move === 0) { left = held(o, g, 0.4 + keeps(o).n * 0.12 + M * 0.05); const n = keeps(left).n; const soak = left.m.reduce((a, k) => a + (k === 4 ? 0.02 : 0), 0); out = [Math.max(0.05, n * 0.3 + soak - mass(left) * 0.03), 0, 0]; } // loose grass soaks up a little
  if (move === 1) { left = stand(o); let best = 0; for (let x = 0; x < S - 1; x++) { let free = true, more = 0; for (let y = 0; y < 3; y++) if (left.m[at(x, y)] || left.m[at(x + 1, y)]) free = false; if (!free) continue; let roof = 0, side = 0; for (const q of [x, x + 1]) for (let y = 3; y < S; y++) if (left.m[at(q, y)] && !LEAK[left.m[at(q, y)]]) { roof += 0.5; break; } for (let y = 0; y < 3; y++) { for (let q = 0; q < x; q++) if (left.m[at(q, y)]) { side += LEAK[left.m[at(q, y)]] ? 0.5 : 1; break; } for (let q = x + 2; q < S; q++) if (left.m[at(q, y)]) { side += LEAK[left.m[at(q, y)]] ? 0.5 : 1; break; } } for (let q = x + 2; roof === 1 && q < S; q++) { let open = true, dry = false; for (let y = 0; y < 3; y++) if (left.m[at(q, y)]) open = false; for (let y = 3; y < S; y++) if (left.m[at(q, y)]) { dry = !LEAK[left.m[at(q, y)]]; break; } if (!open || !dry) break; more++; } best = Math.max(best, roof * 1.1 + side * 0.2 + more * 0.3); } out = [0, 0, best]; }
  if (move === 2) { left = held(o, g, 0.9); const f = floats(left, 4); out = f.deep < 0 ? [0, 0, -0.3] : [0, f.wide < 3 ? 0.1 : 0.8 + 0.22 * Math.min(8, f.wide) - 0.12 * f.deep, f.dry > 0 ? 0 : -0.15]; }
  if (move === 3 || move === 4) { const reach = left => { const e = end(left); return e ? e.x - g % S : 0; }, swing = l => { let s = 0; for (let i = 0; i < N; i++) if (l.m[i]) s += DENS[l.m[i]] * (i % S - g % S + 0.5); return s; }; const tired = Math.min(1, 9 / Math.max(1, M));
    left = held(o, g, move === 3 ? 0.5 + swing(o) * tired * 0.045 : 0.6 + reach(o) * 0.12); const e = end(left), hard = Math.min(...e.l.map(i => HARD[left.m[i]])); if (move === 3) { const p = swing(left) * tired * hard / 8 / Math.sqrt(e.l.length); out = [0, 0.1 + 2.7 * p / (p + 14), 0]; } else out = [0, 0.15 + 2.4 * Math.min(1, reach(left) / 9) * Math.min(1, hard / 5) / e.l.length * tired, 0]; }
  if (move === 5) { left = stand(o); const top = Array.from({ length: S }, (_, x) => { for (let y = S - 1; y >= 0; y--) if (left.m[at(x, y)]) return y + 1; return 0; }); let best = 0; for (const l of [top, [...top].reverse()]) { let h = 0; for (const t of l) { if (t > h + 2) break; h = t; best = Math.max(best, h); } } out = [0, 0.25 + 0.2 * best, 0]; }
  if (move === 6) { left = held(o, g, 0.7 + M * 0.06); const k = keeps(left, true); out = [0, k.n && k.open ? 0.12 + 0.3 * Math.min(k.n, k.open) - mass(left) * 0.02 : 0.05, 0]; }
  return { out, left }; }
