// Flowers where the ground is good: thick where old heaps rotted, and for some days where you let it rain. They decide nothing.
import * as T from 'three';
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js';

const EACH = 7, MOST = 3000, at = new T.Object3D(), c = new T.Color(), { clamp } = T.MathUtils;
const OLD = ['#f2b632', '#e2607a', '#fff3d6', '#c86bd0'].map(v => new T.Color(v)), RAIN = ['#8fc7ff', '#ffffff', '#b9a5ff'].map(v => new T.Color(v));

export class Blooms {
  constructor(scene) {
    const petals = [0, 1, 2, 3].map(k => new T.SphereGeometry(0.08, 5, 3).scale(1, 0.5, 1).translate(Math.cos(k * 1.571) * 0.085, 0.3, Math.sin(k * 1.571) * 0.085)), g = mergeGeometries(petals);
    this.mesh = new T.InstancedMesh(g, new T.MeshStandardMaterial({ roughness: 0.9 }), MOST); this.mesh.count = 0; this.mesh.frustumCulled = false; this.mesh.setColorAt(0, c.set('#fff')); scene.add(this.mesh);
  }

  /** `chance(i, k)` is the same number for the same place every time. */
  show({ rich, fresh, plant, snow, pool, fire }, look, heat, chance) {
    const { side, gap, half } = look, warm = clamp((heat - 4) / 6, 0, 1); let n = 0;
    for (let i = 0; i < rich.length && warm > 0; i++) {
      const old = clamp(rich[i] * 1.3, 0, 1), rain = clamp(fresh[i] * 1.2, 0, 1), much = Math.max(old, rain) * clamp(plant[i] * 4, 0.3, 1) * warm; if (much < 0.12 || look.heights[i] < 0.3 || snow[i] > 0.03 || pool[i] > 0.12 || fire[i] > 0.05) continue;
      for (let k = 0; k < EACH && n < MOST; k++) {
        const up = clamp((much - chance(i, k + 50)) * 4, 0, 1); if (up < 0.1) continue;
        const x = (i % side) * gap - half + (chance(i, k + 60) - 0.5) * gap, z = Math.floor(i / side) * gap - half + (chance(i, k + 70) - 0.5) * gap, list = rain > old ? RAIN : OLD, s = up * (0.9 + chance(i, k + 80) * 0.7);
        at.position.set(x, look.height(x, z), z); at.rotation.set(0, chance(i, k + 90) * 6.3, 0); at.scale.set(s, s, s); at.updateMatrix(); this.mesh.setMatrixAt(n, at.matrix); this.mesh.setColorAt(n++, list[Math.floor(chance(Math.floor(i / 3), k % 3 + 100) * list.length)]);
      }
    }
    this.mesh.count = n; this.mesh.instanceMatrix.needsUpdate = this.mesh.instanceColor.needsUpdate = true;
  }
}
