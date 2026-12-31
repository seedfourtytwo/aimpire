// Draws what people left standing: things to lie under, to climb on, to catch fish with. It decides nothing.
import * as T from 'three';

const MOST = 2600, STAKES = 6;

export class Works {
  constructor(scene, look) {
    this.look = look; this.key = ''; this.all = [];
    const m = this.mesh = new T.InstancedMesh(new T.BoxGeometry(1, 1, 1), new T.MeshStandardMaterial({ roughness: 0.95, flatShading: true }), MOST); m.count = 0; m.frustumCulled = false; m.castShadow = m.receiveShadow = true; m.setColorAt(0, new T.Color('#fff')); scene.add(m);
  }
  clear() { this.key = ''; this.all = []; this.mesh.count = 0; }

  /** Standing things: { id, x, z, doing, thing }. Built anew only when one came, went or lost a piece. */
  show(all, homes) {
    const key = all.map(s => `${s.id}:${s.thing?.cells.reduce((n, c, i) => c ? (n * 31 + i) % 9973 : n, 7)}`).join() + this.look.formed; if (key === this.key) return; this.key = key; this.all = all; let n = 0;
    for (const s of all) {
      if (!s.thing) continue; const y = this.look.height(s.x, s.z), near = homes.reduce((a, h) => Math.hypot(h[0] - s.x, h[1] - s.z) < Math.hypot(a[0] - s.x, a[1] - s.z) ? h : a, homes[0] ?? [0, 0]);
      // Its open side looks towards the home it belongs to.
      const turn = Math.atan2(near[0] - s.x, near[1] - s.z); n = this.look.folk.build(this.mesh, n, s.thing, s.x, Math.max(y, -0.3) - 0.03, s.z, turn, 0, s.doing === 1 ? STAKES : 2.2);
    }
    this.look.folk.finish(this.mesh, n);
  }
}
