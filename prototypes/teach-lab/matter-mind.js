// A brain that never sees names. It looks at the properties of two things and at its own situation, and scores how much it wants to try one on the other.
// Because it judges properties, a lesson about flint also says something about shell. Learning is the same rule as in mind.js: nudge towards or away from the choice made.
import { PROPS } from './matter.js';
const P = PROPS.length, STATE = 6; export const NIN = STATE + 3 * P;
export function look(state, a, b) { const x = new Float64Array(NIN); state.forEach((v, i) => { x[i] = v; }); PROPS.forEach((k, i) => { x[STATE + i] = (a[k] + b[k]) / 2; x[STATE + P + i] = Math.abs(a[k] - b[k]); x[STATE + 2 * P + i] = a[k] * b[k]; }); return x; }
export class MatterMind {
  constructor(rand, nHid = 12) { this.H = nHid; this.W = Float64Array.from({ length: nHid * (NIN + 1) }, () => (rand() - 0.5) * 0.9); this.O = new Float64Array(nHid); }
  hid(x) { const h = new Float64Array(this.H); for (let j = 0; j < this.H; j++) { let s = this.W[j * (NIN + 1) + NIN]; for (let i = 0; i < NIN; i++) s += this.W[j * (NIN + 1) + i] * x[i]; h[j] = Math.tanh(s); } return h; }
  think(xs) { const hs = xs.map(x => this.hid(x)), s = hs.map(h => h.reduce((t, v, j) => t + v * this.O[j], 0)), m = Math.max(...s), e = s.map(v => Math.exp(v - m)), z = e.reduce((t, v) => t + v, 0); return { xs, hs, p: e.map(v => v / z) }; }
  // push > 0: want choice c more. Everything else is wanted a little less.
  learn(t, c, push, rate = 2.2) { const { xs, hs, p } = t, dO = new Float64Array(this.H), old = this.O.slice(), dW = new Float64Array(this.W.length); for (let i = 0; i < p.length; i++) { const g = (i === c ? 1 : 0) - p[i]; if (Math.abs(g) < 1e-4) continue; for (let j = 0; j < this.H; j++) { const h = hs[i][j]; dO[j] += g * h; const q = g * old[j] * (1 - h * h), r = j * (NIN + 1); if (q) { for (let k = 0; k < NIN; k++) dW[r + k] += q * xs[i][k]; dW[r + NIN] += q; } } }
    for (let j = 0; j < this.H; j++) this.O[j] = Math.max(-6, Math.min(6, this.O[j] + rate * push * dO[j])); for (let k = 0; k < dW.length; k++) this.W[k] += 0.15 * rate * push * Math.max(-1, Math.min(1, dW[k])); }
}
// For comparison: a brain with one separate number for every pair, so nothing carries over.
export class TableMind { constructor() { this.T = {}; } think(_, keys) { const s = keys.map(k => this.T[k] || 0), m = Math.max(...s), e = s.map(v => Math.exp(v - m)), z = e.reduce((t, v) => t + v, 0); return { keys, p: e.map(v => v / z) }; } learn(t, c, push, rate = 5) { this.T[t.keys[c]] = Math.max(-6, Math.min(6, (this.T[t.keys[c]] || 0) + rate * push * (1 - t.p[c]))); } }
