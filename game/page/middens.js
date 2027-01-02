// What meals left behind, in heaps beside every home and where homes once were. The simulator adds to them with each meal and lets them rot,
// so a people that fishes looks different from one that digs, and an old home can be read years later.
import * as T from 'three';
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js';

const MOST = 500, at = new T.Object3D(); // pieces of one kind on the land
/** Pieces drawn for what is left of so much food: a heap grows in every direction, so its look grows with the cube root. */
export const pieces = much => much < 3 ? 0 : Math.round(Math.cbrt(much) * 3.4);
const flat = (...all) => mergeGeometries(all.map(([g, colour]) => { g = g.index ? g.toNonIndexed() : g; const c = new T.Color(colour), n = g.attributes.position.count; g.setAttribute('color', new T.BufferAttribute(new Float32Array(Array.from({ length: n }, () => [c.r, c.g, c.b]).flat()), 3)); return g; }));
/** Which ways to get food leave what: fishbones, bones, root tops, eaten fruit, and husks of strange things. */
const KINDS = [
  { g: () => flat([new T.BoxGeometry(0.62, 0.05, 0.05), '#f3f1ea'], ...[-0.18, -0.04, 0.1].map((x, i) => [new T.BoxGeometry(0.05, 0.04, 0.34 - i * 0.07).translate(x, 0, 0), '#f3f1ea']), [new T.ConeGeometry(0.13, 0.2, 4).rotateZ(Math.PI / 2).translate(-0.34, 0, 0), '#8fb3c9'], [new T.ConeGeometry(0.13, 0.14, 3).rotateZ(-Math.PI / 2).translate(0.32, 0, 0), '#8fb3c9']) },
  { g: () => flat([new T.CylinderGeometry(0.045, 0.045, 0.5, 5).rotateZ(Math.PI / 2), '#efe6d2'], ...[-1, 1].map(s => [new T.IcosahedronGeometry(0.1, 0).translate(s * 0.26, 0, 0), '#efe6d2'])) },
  { g: () => flat([new T.CylinderGeometry(0.1, 0.07, 0.1, 6).rotateZ(Math.PI / 2), '#a98a66'], [new T.ConeGeometry(0.13, 0.42, 5).rotateZ(-Math.PI / 2).translate(0.24, 0, 0), '#8c8a52']) },
  { g: () => flat([new T.CylinderGeometry(0.05, 0.05, 0.2, 6), '#b9a077'], [new T.CylinderGeometry(0.05, 0.12, 0.07, 6).translate(0, -0.12, 0), '#8d5a45'], [new T.CylinderGeometry(0.12, 0.05, 0.07, 6).translate(0, 0.12, 0), '#8d5a45'], [new T.BoxGeometry(0.025, 0.1, 0.025).translate(0, 0.2, 0), '#5b4630']) },
  { g: () => flat([new T.SphereGeometry(0.19, 6, 4, 0, Math.PI * 2, 0, Math.PI / 2).scale(1, 0.7, 1), '#7c6a8e']) },
];
const noise = n => { const x = Math.sin(n * 127.1) * 43758.5453; return x - Math.floor(x); };

export class Middens {
  constructor(scene, look) {
    this.look = look; this.key = '';
    this.heaps = KINDS.map(k => { const m = new T.InstancedMesh(k.g(), new T.MeshStandardMaterial({ vertexColors: true, roughness: 0.9, flatShading: true }), MOST); m.count = 0; m.castShadow = true; m.frustumCulled = false; scene.add(m); return m; });
  }
  clear() { this.key = ''; for (const m of this.heaps) m.count = 0; }

  /** `heaps` as `heaps` in world.js tells them: { x, z, kind, much }. Old homes keep theirs. */
  show(heaps) {
    const all = heaps.map(h => ({ ...h, many: pieces(h.much) })).filter(h => h.many), key = all.map(h => `${h.x.toFixed(1)},${h.z.toFixed(1)},${h.kind},${h.many}`).join('|') + this.look.formed; if (key === this.key) return; this.key = key; const n = KINDS.map(() => 0);
    all.sort((a, b) => b.many - a.many).forEach(({ x: mx, z: mz, kind: k, many }) => {
      const wide = 0.15 + Math.sqrt(many) * 0.21, own = Math.round(mx * 7 + mz * 13); // every heap lies its own way
      for (let i = 0; i < many && n[k] < MOST; i++) {
        const a = i * 2.4, r = Math.sqrt((i + 0.5) / many) * wide, px = mx + Math.cos(a) * r, pz = mz + Math.sin(a) * r, ground = this.look.height(px, pz); if (ground <= 0) continue;
        at.position.set(px, ground + 0.12 + (1 - r / wide) * Math.sqrt(many) * 0.24, pz); at.rotation.set(noise(i + k) * 0.7 - 0.35, noise(i * 3 + own) * 6.28, noise(i * 7) * 0.7 - 0.35); at.scale.setScalar(1.9); at.updateMatrix(); this.heaps[k].setMatrixAt(n[k]++, at.matrix);
      }
    });
    this.heaps.forEach((m, k) => { m.count = n[k]; m.instanceMatrix.needsUpdate = true; });
  }
}
