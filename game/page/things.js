// Draws what people make: the cells of a thing joined into sticks, stones and skins, so it looks made and not stacked. It decides nothing.
import * as T from 'three';
import { colour } from './words.js';

const SIDE = 11, WOOD = 1 << 10 | 1 << 15, REED = 1 << 11, SOFT = 1 << 18; // bits of `from`, as STUFFS in words.js counts them
const at = new T.Object3D(), c = new T.Color(), turnY = new T.Quaternion(), turnZ = new T.Quaternion(), Y = new T.Vector3(0, 1, 0), Z = new T.Vector3(0, 0, 1);

/** What a stuff looks like when it is part of something: stick, reed, skin or lump. */
const shape = ({ from, of }) => of[10] <= 0.3 * (of[7] + of[8] + of[9]) && !(from & (WOOD | REED | SOFT)) ? 'lump' : from & SOFT ? 'skin' : from & REED && !(from & WOOD) ? 'reed' : 'stick';

/** The parts of a thing: { x, y, w, h, kind, shape } in cells, largest first. Neighbours of the same kind are one part; sticks are one cell thick. */
export function parts(thing) {
  if (thing.parts) return thing.parts; const { cells } = thing, used = new Set(), out = [], same = (x, y, s) => x < SIDE && y < SIDE && cells[y * SIDE + x] === s && !used.has(y * SIDE + x);
  const most = (x, y, s, thin) => { let best = [1, 1], w = SIDE; for (let h = 1; same(x, y + h - 1, s); h++) { let k = 0; while (k < w && same(x + k, y + h - 1, s)) k++; w = k; for (const [a, b] of thin ? [[h === 1 ? w : 1, h]] : [[w, h]]) if (a * b > best[0] * best[1]) best = [a, b]; } return best; };
  for (;;) {
    let top = null;
    for (let i = 0; i < cells.length; i++) { const s = cells[i]; if (!s || used.has(i)) continue; const x = i % SIDE, y = Math.floor(i / SIDE), kind = thing.kinds[s - 1], form = kind.shape ??= shape(kind), [w, h] = most(x, y, s, form === 'stick' || form === 'reed'); if (!top || w * h > top.w * top.h) top = { x, y, w, h, kind, shape: form }; }
    if (!top) break; for (let j = 0; j < top.h; j++) for (let i = 0; i < top.w; i++) used.add((top.y + j) * SIDE + top.x + i); out.push(top);
  }
  return thing.parts = out;
}

export const tint = kind => kind.rgb ??= colour(kind);

export class Things {
  /** `most` parts of each shape can be shown at once. `cell` is how large a cell is drawn, in metres. */
  constructor(scene, most, cell) {
    this.cell = cell; this.most = most;
    const many = g => { const m = new T.InstancedMesh(g, new T.MeshStandardMaterial({ roughness: 0.95, flatShading: true }), most); m.count = 0; m.frustumCulled = false; m.castShadow = m.receiveShadow = true; m.setColorAt(0, c.set('#fff')); scene.add(m); return m; };
    const lump = new T.IcosahedronGeometry(0.62, 1), p = lump.attributes.position; for (let i = 0; i < p.count; i++) { const [x, y, z] = [p.getX(i), p.getY(i), p.getZ(i)], k = 1 + 0.09 * Math.sin(x * 9 + y * 13 + z * 7); p.setXYZ(i, ...[x, y, z].map(v => Math.max(-0.52, Math.min(0.52, v * k)))); }
    this.rods = many(new T.CylinderGeometry(0.5, 0.46, 1, 7)); this.lumps = many(lump); this.skins = many(new T.BoxGeometry(1, 1, 1)); this.start();
  }
  start() { for (const m of [this.rods, this.lumps, this.skins]) m.n = 0; }
  finish() { for (const m of [this.rods, this.lumps, this.skins]) { m.count = m.n; m.instanceMatrix.needsUpdate = m.instanceColor.needsUpdate = true; } }

  /** Puts one thing down. `lean` turns it around its left end. A thing `deep` cells deep is made of sticks that lie side by side. */
  add(thing, x, y, z, turn, lean = 0, deep = 1.4) {
    const all = parts(thing); if (!all.length) return; const { cell } = this, sl = Math.sin(lean), cl = Math.cos(lean), sin = Math.sin(turn), cos = Math.cos(turn), low = Math.min(...all.map(p => p.y)), mid = (Math.min(...all.map(p => p.x)) + Math.max(...all.map(p => p.x + p.w - 1))) / 2, long = deep > 3;
    turnY.setFromAxisAngle(Y, turn);
    const put = (mesh, px, py, sx, sy, sz, spin, axis, rgb, shade) => {
      if (mesh.n >= this.most) return; const a = px * cell, b = py * cell, u = a * cl - b * sl, w = a * sl + b * cl;
      at.position.set(x + u * cos, y + w, z - u * sin); at.quaternion.copy(turnY).multiply(turnZ.setFromAxisAngle(Z, lean)); if (spin) at.quaternion.multiply(turnZ.setFromAxisAngle(axis, spin)); at.scale.set(sx * cell, sy * cell, sz * cell); at.updateMatrix();
      mesh.setMatrixAt(mesh.n, at.matrix); mesh.setColorAt(mesh.n++, c.setRGB(...rgb.map(q => q / 255 * shade), T.SRGBColorSpace));
    };
    all.forEach((p, i) => {
      const rgb = tint(p.kind), px = p.x + (p.w - 1) / 2 - mid, py = p.y + p.h / 2 - low, shade = 0.9 + (i * 7 % 5) * 0.05;
      if (p.shape === 'lump') put(this.lumps, px, py, p.w * 1.12, p.h * 1.12, long ? deep : Math.max(1.3, Math.min(p.w, p.h) * 1.1), 0, Z, rgb, shade);
      else if (p.shape === 'skin') put(this.skins, px, py, p.w + 0.1, p.h + 0.1, long ? deep : 0.5, 0, Z, rgb, shade);
      // Of something to lie under, every cell is the end of a long stick.
      else if (long) { for (let j = 0; j < p.w * p.h; j++) put(this.rods, p.x + j % p.w - mid, p.y + Math.floor(j / p.w) + 0.5 - low, 1.08, deep * (0.94 + (i + j) % 3 * 0.05), 1.08, Math.PI / 2, X, rgb, 0.86 + (i + j) % 4 * 0.06); }
      else { const thick = p.shape === 'reed' ? 0.8 : 1.05, wide = p.w > p.h; put(this.rods, px, py, thick, Math.max(p.w, p.h) + 0.25, thick * 1.2, wide ? Math.PI / 2 : 0, Z, rgb, shade); }
    });
  }
}
const X = new T.Vector3(1, 0, 0);

/** A flat picture of a thing, as large as fits. On stone, if a colour is given. */
export function picture(canvas, thing, stone) {
  const g = canvas.getContext('2d'), n = canvas.width; g.clearRect(0, 0, n, n); if (stone) { g.fillStyle = stone; g.beginPath(); g.roundRect(0, 0, n, n, n / 6); g.fill(); } if (!thing) return; const all = parts(thing); if (!all.length) return;
  const left = Math.min(...all.map(p => p.x)), low = Math.min(...all.map(p => p.y)), right = Math.max(...all.map(p => p.x + p.w)), top = Math.max(...all.map(p => p.y + p.h));
  // Small things are drawn larger, and a dark edge keeps pale stuffs from fading into the paper.
  const wide = Math.max(right - left, top - low, 4) + 1, cell = n / wide, dx = (wide - left - right) / 2, dy = (wide - low - top) / 2, edge = Math.max(2, n / 45);
  const each = (grow, fill) => all.forEach((p, i) => { const x = (p.x + dx) * cell - grow, y = n - (p.y + p.h + dy) * cell - grow, w = p.w * cell + 2 * grow, h = p.h * cell + 2 * grow, r = p.shape === 'lump' ? Math.min(w, h) * 0.38 : p.shape === 'skin' ? cell * 0.15 : cell * 0.4; g.beginPath(); g.roundRect(x, y, w, h, r); fill(p, x, y, w, h, i); });
  g.fillStyle = '#3b2f26'; each(edge, () => g.fill());
  each(0, (p, x, y, w, h) => {
    g.fillStyle = `rgb(${tint(p.kind)})`; g.fill(); g.save(); g.clip(); g.fillStyle = '#ffffff38'; if (w >= h) g.fillRect(x, y, w, Math.min(h, cell) * 0.28); else g.fillRect(x, y, w * 0.28, h);
    g.fillStyle = '#00000026'; if (w >= h) g.fillRect(x, y + h - Math.min(h, cell) * 0.2, w, cell); else g.fillRect(x + w * 0.8, y, w, h); g.restore();
  });
}
