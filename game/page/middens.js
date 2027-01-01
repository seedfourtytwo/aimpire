// What a people's meals leave behind, in heaps beside its home: one heap for each kind of food, as large as the part of their time that
// goes into it. Counted from what they did in the last days, so a people that fishes looks different from one that digs.
import * as T from 'three';
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js';

const MOST = 200, EACH = 34, FAR = 6.4, at = new T.Object3D(); // pieces of one kind on the land, pieces beside one home, metres from its middle
const flat = (...all) => mergeGeometries(all.map(([g, colour]) => { g = g.index ? g.toNonIndexed() : g; const c = new T.Color(colour), n = g.attributes.position.count; g.setAttribute('color', new T.BufferAttribute(new Float32Array(Array.from({ length: n }, () => [c.r, c.g, c.b]).flat()), 3)); return g; }));
/** Which ways to get food leave what: fishbones, bones, root tops, fruit, and husks of strange things. */
const KINDS = [
  { doings: [2, 6], g: () => flat([new T.BoxGeometry(0.62, 0.05, 0.05), '#f3f1ea'], ...[-0.18, -0.04, 0.1].map((x, i) => [new T.BoxGeometry(0.05, 0.04, 0.34 - i * 0.07).translate(x, 0, 0), '#f3f1ea']), [new T.ConeGeometry(0.13, 0.2, 4).rotateZ(Math.PI / 2).translate(-0.34, 0, 0), '#8fb3c9'], [new T.ConeGeometry(0.13, 0.14, 3).rotateZ(-Math.PI / 2).translate(0.32, 0, 0), '#8fb3c9']) },
  { doings: [3], g: () => flat([new T.CylinderGeometry(0.045, 0.045, 0.5, 5).rotateZ(Math.PI / 2), '#efe6d2'], ...[-1, 1].map(s => [new T.IcosahedronGeometry(0.1, 0).translate(s * 0.26, 0, 0), '#efe6d2'])) },
  { doings: [4], g: () => flat([new T.ConeGeometry(0.13, 0.42, 6).rotateZ(Math.PI / 2), '#c9773a'], [new T.ConeGeometry(0.14, 0.3, 5).rotateZ(-Math.PI / 2).translate(0.3, 0, 0), '#5e8f3c']) },
  { doings: [5], g: () => flat([new T.IcosahedronGeometry(0.17, 0), '#c8403a'], [new T.BoxGeometry(0.03, 0.14, 0.03).translate(0, 0.2, 0), '#5b4630']) },
  { doings: [7], g: () => flat([new T.SphereGeometry(0.19, 6, 4, 0, Math.PI * 2, 0, Math.PI / 2).scale(1, 0.7, 1), '#7c6a8e']) },
];
const noise = n => { const x = Math.sin(n * 127.1) * 43758.5453; return x - Math.floor(x); };

export class Middens {
  constructor(scene, look) {
    this.look = look; this.key = '';
    this.heaps = KINDS.map(k => { const m = new T.InstancedMesh(k.g(), new T.MeshStandardMaterial({ vertexColors: true, roughness: 0.9, flatShading: true }), MOST); m.count = 0; m.castShadow = true; m.frustumCulled = false; scene.add(m); return m; });
  }
  clear() { this.key = ''; for (const m of this.heaps) m.count = 0; }

  /** `homes` as [x, z] or null where nobody lives, `spent` how often each doing was done lately. */
  show(homes, spent) {
    const parts = homes.map((h, t) => { const s = h && spent(t); if (!s) return null; const many = KINDS.map(k => k.doings.reduce((n, d) => n + s[d], 0)), all = many.reduce((a, b) => a + b, 0); return all > 3 ? many.map(n => Math.round(n / all * EACH)) : null; });
    const key = homes.map((h, t) => `${h}|${parts[t]}`).join() + this.look.formed; if (key === this.key) return; this.key = key; const n = KINDS.map(() => 0);
    homes.forEach((home, t) => parts[t]?.forEach((many, k) => { const [x, z] = home;
      const way = 0.9 + k * 0.62, mx = x + Math.cos(way) * FAR, mz = z + Math.sin(way) * FAR, wide = 0.15 + Math.sqrt(many) * 0.21;
      for (let i = 0; i < many && n[k] < MOST; i++) {
        const a = i * 2.4, r = Math.sqrt((i + 0.5) / many) * wide, px = mx + Math.cos(a) * r, pz = mz + Math.sin(a) * r, ground = this.look.height(px, pz); if (ground <= 0) continue;
        at.position.set(px, ground + 0.12 + (1 - r / wide) * Math.sqrt(many) * 0.24, pz); at.rotation.set(noise(i + k) * 0.7 - 0.35, noise(i * 3 + t) * 6.28, noise(i * 7) * 0.7 - 0.35); at.scale.setScalar(1.9); at.updateMatrix(); this.heaps[k].setMatrixAt(n[k]++, at.matrix);
      }
    }));
    this.heaps.forEach((m, k) => { m.count = n[k]; m.instanceMatrix.needsUpdate = true; });
  }
}
