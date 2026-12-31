// Pictures: one lump on the hearth, and the test island from above.
import { feel, clamp, dry, mass } from './matter.js';
import { paint } from './names.js';
import { rng } from './blocks.js';
import { N } from './land.js';
const css = (c, k = 1, a = 1) => `rgba(${c.map(v => Math.round(clamp(v * k, 0, 255))).join()},${a})`, glow = T => T < 480 ? null : [255, clamp((T - 520) / 900) * 215 + 30, clamp((T - 950) / 700) * 170];
const mingle = (a, b, k) => a.map((v, i) => v + (b[i] - v) * k);

/** Draw a lump: heap, paste, puddle, stone, glass, fibre or metal, whatever its properties say. size 0..1. */
export function drawLump(g, t, x, y, R, w, seed = 7) {
  if (mass(t) < 1e-3) return; const f = feel(t, w), r = rng(seed), hot = glow(t.T), heat = clamp((t.T - 480) / 500), base = hot ? mingle(paint(t), hot, heat * 0.9) : paint(t), loose = t.bond < 0.2 && t.weave < 0.3, D = dry(t);
  R *= 0.62 + 0.38 * Math.min(1.25, Math.cbrt(mass(t))); g.save(); g.translate(x, y); g.fillStyle = 'rgba(0,0,0,.28)'; g.beginPath(); g.ellipse(R * 0.08, 0, R * 1.18, R * 0.2, 0, 0, 7); g.fill();
  if (hot) { const G = g.createRadialGradient(0, -R * 0.4, R * 0.2, 0, -R * 0.4, R * 2.2); G.addColorStop(0, css(hot, 1, 0.5 * heat)); G.addColorStop(1, css(hot, 1, 0)); g.fillStyle = G; g.fillRect(-R * 2.4, -R * 2.8, R * 4.8, R * 4.8); }
  if (f.flows || f.wetness > 0.55 && loose) { const G = g.createLinearGradient(0, -R * 0.3, 0, R * 0.2); G.addColorStop(0, css(base, 1.2)); G.addColorStop(1, css(base, 0.75)); g.fillStyle = G; g.beginPath(); g.ellipse(0, -R * 0.06, R * 1.15, R * 0.24, 0, 0, 7); g.fill(); g.strokeStyle = css([255, 255, 255], 1, 0.35); g.lineWidth = 2; g.beginPath(); g.ellipse(-R * 0.25, -R * 0.11, R * 0.55, R * 0.08, 0, 3.3, 5.6); g.stroke(); }
  else if (loose && f.wetness < 0.12) { const n = 520, big = 1.2 + t.grain * 5; for (let i = 0; i < n; i++) { const h = 1 - Math.sqrt(i / n), px = (r() + r() - 1) * R * 1.15 * (1.02 - h * 0.92), py = -h * R * 0.72 - r() * 3 + 4; g.fillStyle = css(base, 0.72 + r() * 0.5 + (px < 0 ? 0.08 : -0.1)); g.beginPath(); g.arc(px, py, big * (0.6 + r() * 0.7), 0, 7); g.fill(); } }
  else if (t.weave > 0.45) { const n = 34; for (let i = 0; i < n; i++) { const k = (i / n - 0.5) * 2, h = Math.sqrt(1 - k * k * 0.9); g.strokeStyle = css(base, 0.7 + r() * 0.5); g.lineWidth = R * 0.075; g.lineCap = 'round'; g.beginPath(); const yy = -R * 0.42 + k * R * 0.36 * h; g.moveTo(-R * (1.05 + r() * 0.08), yy + R * 0.07); g.quadraticCurveTo(0, yy - R * 0.1, R * (1.05 + r() * 0.08), yy - R * 0.05); g.stroke(); } }
  else { const soft = f.hard < 1.6 || f.metal > 0.5 || f.shape > 0.4, m = 11, P = Array.from({ length: m }, (_, i) => { const a = i / m * 6.283, k = soft ? 0.95 + r() * 0.08 : 0.82 + r() * 0.26; return [Math.cos(a) * R * k * 1.02, -R * 0.55 + Math.sin(a) * R * k * 0.58]; });
    const path = () => { g.beginPath(); if (soft) { P.forEach((p, i) => { const q = P[(i + 1) % m]; const mx = (p[0] + q[0]) / 2, my = (p[1] + q[1]) / 2; i ? g.quadraticCurveTo(p[0], p[1], mx, my) : g.moveTo((P[m - 1][0] + p[0]) / 2, (P[m - 1][1] + p[1]) / 2) || g.quadraticCurveTo(p[0], p[1], mx, my); }); } else P.forEach((p, i) => i ? g.lineTo(...p) : g.moveTo(...p)); g.closePath(); };
    path(); g.save(); g.clip(); const a = 1 - f.clear * 0.55, G = g.createLinearGradient(-R, -R * 1.1, R * 0.7, 0); G.addColorStop(0, css(base, 1.22, a)); G.addColorStop(0.55, css(base, 0.95, a)); G.addColorStop(1, css(base, 0.6, a)); g.fillStyle = G; g.fillRect(-R * 1.4, -R * 1.5, R * 2.8, R * 1.7);
    if (!soft) for (let i = 0; i < m; i++) { const p = P[i], q = P[(i + 1) % m], c = [(i % 2 ? 0.14 : -0.18) * R, -R * (0.6 + (i % 3) * 0.05)]; g.fillStyle = css(base, 0.72 + (i * 37 % 10) / 14, a * 0.75); g.beginPath(); g.moveTo(...p); g.lineTo(...q); g.lineTo(...c); g.fill(); }
    const specks = Math.round(t.grain * 130 * f.earth); for (let i = 0; i < specks; i++) { g.fillStyle = css(base, r() < 0.5 ? 0.62 : 1.35, 0.6); g.fillRect((r() * 2 - 1) * R, -R * 1.1 * r(), 3 + t.grain * 3, 3 + t.grain * 2); }
    if (f.tough < 0.08 && t.bond < 0.65 && f.earth > 0.5 && f.wetness < 0.1) { g.strokeStyle = css(base, 0.35, 0.7); g.lineWidth = 1.6; for (let i = 0; i < 4; i++) { let px = (r() * 2 - 1) * R * 0.7, py = -R; g.beginPath(); g.moveTo(px, py); while (py < 0) { px += (r() - 0.5) * R * 0.3; py += R * 0.18; g.lineTo(px, py); } g.stroke(); } }
    if (f.shine > 0.2) { g.fillStyle = `rgba(255,255,255,${0.5 * f.shine})`; g.beginPath(); g.ellipse(-R * 0.35, -R * 0.85, R * 0.34, R * 0.09, -0.35, 0, 7); g.fill(); g.fillStyle = `rgba(255,255,255,${0.18 * f.shine})`; g.beginPath(); g.ellipse(-R * 0.1, -R * 0.62, R * 0.7, R * 0.08, -0.2, 0, 7); g.fill(); } g.restore(); }
  g.restore();
}
/** Flames around the lump. k 0..1 how fierce, n frame number. */
export function drawFire(g, x, y, R, k, n, back) { for (let i = 0; i < 9; i++) { const a = i - 4, s = Math.sin(n * 0.31 + i * 2.1), h = R * (0.7 + k * 1.3) * (1 - Math.abs(a) / 6) * (0.85 + 0.2 * s), px = x + a * R * 0.3, w = R * 0.24; g.fillStyle = back ? `rgba(255,${120 + k * 70 | 0},40,.5)` : `rgba(255,${190 + k * 50 | 0},${80 + k * 110 | 0},.5)`; const H = back ? h : h * 0.45; g.beginPath(); g.moveTo(px - w, y); g.quadraticCurveTo(px - w * 0.9, y - H * 0.55, px + s * w * 0.6, y - H); g.quadraticCurveTo(px + w * 0.9, y - H * 0.5, px + w, y); g.fill(); } }

/** The island, with sun from the upper left. S = pixels per side of the buffer. */
export function drawLand(ctx, L, S) {
  const im = ctx.createImageData(S, S), k = (N - 1) / S, at = (F, x, y) => { const X = x | 0, Y = y | 0, a = x - X, b = y - Y, i = Y * N + X, j = Math.min(X + 1, N - 1) - X, d = (Math.min(Y + 1, N - 1) - Y) * N; return (F[i] * (1 - a) + F[i + j] * a) * (1 - b) + (F[i + d] * (1 - a) + F[i + d + j] * a) * b; }, spring = clamp((L.T - 2) / 14);
  for (let v = 0; v < S; v++) for (let u = 0; u < S; u++) { const x = u * k, y = v * k, h = at(L.high, x, y), o = (v * S + u) * 4; let c;
    if (h <= 0) { const d = clamp(1 + h / 5); c = [22 + d * 46, 88 + d * 70, 104 + d * 56]; if (h > -0.35) c = mingle(c, [214, 232, 222], 0.55); }
    else { const p = at(L.plant, x, y), wet = clamp(at(L.damp, x, y) / Math.max(0.1, at(L.soil, x, y))), dead = clamp(at(L.dead, x, y) * 1.5), soil = clamp(at(L.soil, x, y) * 1.6); c = mingle([146, 140, 134], mingle([206, 180, 132], [134, 98, 66], wet), soil); if (h < 0.7) c = mingle([232, 214, 164], c, h / 0.7);
      c = mingle(c, mingle(mingle([190, 166, 74], [92, 152, 60], clamp(wet * 1.7) * (0.35 + 0.65 * spring)), [34, 96, 52], clamp(p * 1.3 - 0.4)), clamp(p * 1.7) * (1 - dead * 0.5)); c = mingle(c, [60, 54, 52], clamp(at(L.ash, x, y) * 1.1) * clamp(1 - p)); const pool = at(L.pool, x, y) + at(L.flow, x, y) * 1.5; if (pool > 0.12) c = mingle(c, [70, 142, 168], clamp((pool - 0.12) * 2.6)); const sn = at(L.snow, x, y); if (sn > 0.02) c = mingle(c, [246, 249, 252], clamp(sn * 5) * 0.95);
      const lava = at(L.lava, x, y), fi = at(L.fire, x, y); if (lava > 0.05) c = mingle(c, lava > 0.85 ? [255, 120, 30] : [50, 40, 42], clamp(lava * 1.5)); if (fi > 0.1) c = mingle(c, [255, 150, 40], clamp(fi * 1.4)); const s = clamp(0.98 + (h - at(L.high, Math.max(0, x - 0.7), Math.max(0, y - 0.7))) * 0.3, 0.55, 1.4); c = c.map(q => q * s); }
    im.data[o] = c[0]; im.data[o + 1] = c[1]; im.data[o + 2] = c[2]; im.data[o + 3] = 255; }
  ctx.putImageData(im, 0, 0);
}
