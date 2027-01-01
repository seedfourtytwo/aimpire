// Ice on pools, along the shore and out on the sea, as floes that grow together while the frost lasts. It decides nothing.
import * as T from 'three';

const EACH = 4, MOST = 6000; // floes for each cell, and for the whole land
const SHUT = 0.1; // metres from which nobody gets through to the fish; the same as `ICE` in people/ground.rs
const at = new T.Object3D(), c = new T.Color(), THIN = new T.Color('#bfe0e6'), THICK = new T.Color('#f3f9fb');
const chance = (i, n) => { const v = Math.sin(i * 127.1 + n * 311.7) * 43758.5453; return v - Math.floor(v); };

export class Ice {
  constructor(scene) {
    this.floes = new T.InstancedMesh(new T.CylinderGeometry(1, 1.05, 1, 6), new T.MeshStandardMaterial({ roughness: 0.55, flatShading: true }), MOST);
    this.floes.count = 0; this.floes.frustumCulled = false; this.floes.receiveShadow = true; this.floes.setColorAt(0, c.set('#fff')); scene.add(this.floes); this.key = '';
  }

  /** `ice` in metres for each cell, `level(x, z)` how high the water stands and `height(x, z)` the ground. */
  show(ice, { side, half, gap }, height, level) {
    const key = ice.reduce((s, v, i) => v > 0.005 ? s + Math.round(v * 200) * (i + 1) : s, 0); if (key === this.key) return; this.key = key; let n = 0;
    for (let i = 0; i < ice.length && n < MOST - EACH; i++) {
      const cx = i % side, cz = i / side | 0, x = cx * gap - half, z = cz * gap - half; let thick = ice[i];
      // A shore is counted as land, so the sea beside it takes its ice from there, thinner further out.
      if (!thick && height(x, z) < 0) for (let b = -2; b <= 2; b++) for (let a = -2; a <= 2; a++) { const ax = cx + a, bz = cz + b; if (ax >= 0 && bz >= 0 && ax < side && bz < side) thick = Math.max(thick, ice[bz * side + ax] * (1.15 - 0.4 * Math.hypot(a, b))); }
      if (thick <= 0.005) continue; const much = Math.min(1, thick / SHUT);
      for (let k = 0; k < EACH; k++) {
        const a = (k + chance(i, k)) / EACH * 6.283, r = gap * (0.25 + 0.4 * chance(i, k + 9)), px = x + Math.cos(a) * r, pz = z + Math.sin(a) * r, ground = height(px, pz), top = ground < 0 ? 0 : level(px, pz);
        if (top - ground < 0.02) continue; const size = gap * (0.2 + 0.28 * much) * (0.7 + 0.6 * chance(i, k + 20)), deep = 0.05 + 0.13 * much;
        at.position.set(px, top + deep * 0.25, pz); at.rotation.set((chance(i, k + 3) - 0.5) * 0.06, chance(i, k + 5) * 6.283, (chance(i, k + 7) - 0.5) * 0.06); at.scale.set(size, deep, size * (0.75 + 0.4 * chance(i, k + 30))); at.updateMatrix();
        this.floes.setMatrixAt(n, at.matrix); this.floes.setColorAt(n++, c.copy(THIN).lerp(THICK, much * (0.7 + 0.3 * chance(i, k + 40))));
      }
    }
    this.floes.count = n; this.floes.instanceMatrix.needsUpdate = this.floes.instanceColor.needsUpdate = true;
  }
}
