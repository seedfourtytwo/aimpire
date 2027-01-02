// Draws what people wear, laid around their shoulders cell by cell. It decides nothing.
import * as T from 'three';
import { colour } from './words.js';

const MOST = 1600, SIDE = 11, CELL = 0.105, TOP = 1.36, ROUND = 0.42; // metres on a body, and how far round it one cell reaches
const at = new T.Object3D(), whole = new T.Matrix4(), c = new T.Color();

export class Clothes {
  constructor(scene) {
    this.all = new Map(); this.n = 0;
    const m = this.mesh = new T.InstancedMesh(new T.CylinderGeometry(0.5, 0.42, 1, 6), new T.MeshStandardMaterial({ roughness: 0.95, flatShading: true }), MOST); m.count = 0; m.frustumCulled = false; m.castShadow = m.receiveShadow = true; m.setColorAt(0, c.set('#fff')); scene.add(m);
  }

  /** Look at all of it anew. */
  clear() { this.all = new Map(); }

  /** Who wears what: { who, look }. `wears` gives the thing itself, asked for only when it looks different. */
  show(dressed, wears) {
    const now = new Map(); for (const { who, look } of dressed) { const had = this.all.get(who); now.set(who, had?.look === look ? had : { look, cells: this.cut(wears(who)) }); }
    this.all = now;
  }

  /** Each cell's place on a body: the top row on the shoulders, the middle column down the back. */
  cut(thing) {
    if (!thing) return []; const full = thing.cells.flatMap((s, i) => s ? [[i % SIDE, Math.floor(i / SIDE), thing.kinds[s - 1]]] : []), xs = full.map(f => f[0]), top = Math.max(...full.map(f => f[1])), mid = (Math.min(...xs) + Math.max(...xs)) / 2;
    return full.map(([x, y, kind]) => {
      const high = TOP - (top - y + 0.5) * CELL, wide = 0.2 + (TOP - high) * 0.15, a = (x - mid) * ROUND;
      at.position.set(Math.sin(a) * wide, high, -Math.cos(a) * wide); at.rotation.set(-0.28, -a, 0, 'YXZ'); at.scale.set(CELL * (1.15 + (TOP - high) * 0.5), CELL * 1.45, 0.045); at.updateMatrix();
      return { matrix: at.matrix.clone(), colour: new T.Color().setRGB(...colour(kind).map(q => q / 255), T.SRGBColorSpace) };
    });
  }

  /** Between `begin` and `end`, one call for each body, with where it is. */
  begin() { this.n = 0; }
  put(who, body) { for (const { matrix, colour } of this.all.get(who)?.cells ?? []) { if (this.n >= MOST) return; this.mesh.setMatrixAt(this.n, whole.multiplyMatrices(body, matrix)); this.mesh.setColorAt(this.n++, colour); } }
  end() { this.mesh.count = this.n; this.mesh.instanceMatrix.needsUpdate = this.mesh.instanceColor.needsUpdate = true; }
}
