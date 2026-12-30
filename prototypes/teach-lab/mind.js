// One person's mind: a small neural network that starts blank and learns while it lives.
// What it notices -> hidden layer -> how much it wants to do each activity, plus a guess of how life feels from here (v).
export function rng(seed) { // mulberry32: same seed, same history
  let a = seed >>> 0;
  return () => { a = (a + 0x6D2B79F5) >>> 0; let t = a; t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61); return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
}
export class Mind {
  constructor(nIn, nOut, rand, nHid = 16) {
    Object.assign(this, { nIn, nOut, nHid });
    const small = n => Float64Array.from({ length: n }, () => (rand() - 0.5) * 0.6);
    this.W = small(nHid * (nIn + 1)); this.P = small(nOut * (nHid + 1)).map(x => x * 0.2); this.V = new Float64Array(nHid + 1);
  }
  get size() { return this.W.length + this.P.length + this.V.length; }
  think(x) {
    const { nIn, nOut, nHid, W, P, V } = this, h = new Float64Array(nHid), p = new Float64Array(nOut);
    for (let j = 0; j < nHid; j++) { const o = j * (nIn + 1); let s = W[o + nIn]; for (let i = 0; i < nIn; i++) s += W[o + i] * x[i]; h[j] = Math.tanh(s); }
    let v = V[nHid], m = -1e9; for (let j = 0; j < nHid; j++) v += V[j] * h[j];
    for (let k = 0; k < nOut; k++) { const o = k * (nHid + 1); let s = P[o + nHid]; for (let j = 0; j < nHid; j++) s += P[o + j] * h[j]; p[k] = s; m = Math.max(m, s); }
    let z = 0; for (let k = 0; k < nOut; k++) z += (p[k] = Math.exp(p[k] - m)); for (let k = 0; k < nOut; k++) p[k] /= z;
    return { x, h, p, v };
  }
  // push > 0: "do this more in moments like this one"; push < 0: less. dv corrects the guess of how life feels.
  learn(t, act, push, dv = 0) {
    const { nIn, nOut, nHid, W, P, V } = this, back = new Float64Array(nHid);
    for (let k = 0; k < nOut; k++) { const g = push * ((k === act ? 1 : 0) - t.p[k]), o = k * (nHid + 1);
      for (let j = 0; j < nHid; j++) { back[j] += g * P[o + j]; P[o + j] += g * t.h[j]; } P[o + nHid] += g; }
    for (let j = 0; j < nHid; j++) { back[j] += dv * V[j]; V[j] += dv * t.h[j]; } V[nHid] += dv;
    for (let j = 0; j < nHid; j++) { const g = back[j] * (1 - t.h[j] * t.h[j]), o = j * (nIn + 1); for (let i = 0; i < nIn; i++) W[o + i] += g * t.x[i]; W[o + nIn] += g; }
  }
}
