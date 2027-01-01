// What the land does all at once: the ground shakes, a slope comes down. Only the looks of it; the land itself has changed already.
import * as T from 'three';

const CLODS = 260, DROP = 0.15, { clamp } = T.MathUtils;

export class Upheaval {
  constructor(scene, look) {
    this.look = look; this.all = []; this.shakes = 0; this.slid = null; this.at = new T.Object3D(); this.c = new T.Color();
    this.mesh = new T.InstancedMesh(new T.IcosahedronGeometry(1, 0), new T.MeshStandardMaterial({ roughness: 1, flatShading: true }), CLODS);
    this.mesh.count = 0; this.mesh.frustumCulled = false; this.mesh.castShadow = true; this.mesh.setColorAt(0, this.c); scene.add(this.mesh);
  }
  clear() { this.all = []; this.shakes = 0; this.slid = null; }

  /** Where the ground is much lower than before, earth and stones tumble down from there. */
  slide(old, { side, half, gap, heights }) {
    let most = DROP;
    for (let i = 0; i < old.length; i++) {
      const drop = old[i] - heights[i]; if (drop < DROP || old[i] < 0.1) continue;
      const x = (i % side) * gap - half, z = Math.floor(i / side) * gap - half; if (drop > most) { most = drop; this.slid = [x, z]; }
      for (let k = 0; k < 26 && this.all.length < CLODS; k++) this.all.push({ x: x + (Math.random() - 0.5) * gap, z: z + (Math.random() - 0.5) * gap, vx: 0, vz: 0, hop: 0, size: 0.1 + Math.random() ** 3 * 0.45, wait: Math.random() * 1.6, age: 0, spin: Math.random() * 6, grey: Math.random() < 0.3 });
    }
    if (this.slid && this.all.length) this.look.thud(...this.slid, 0.9);
  }

  quake(force) { this.shakes = Math.max(this.shakes, 1.4 + clamp(force, 0, 1) * 2); this.look.heard?.('thud', 1); }

  draw(dt) {
    const { look, at, mesh, c } = this, shift = look.scene.position;
    if (this.shakes > 0) {
      this.shakes -= dt; const wild = Math.min(1, this.shakes) * 0.22, t = performance.now() / 1000; shift.set(Math.sin(t * 47) * wild, Math.sin(t * 61) * wild * 0.5, Math.sin(t * 39 + 2) * wild);
      // Dust jumps up wherever the ground is steep.
      for (let k = 0; k < 5; k++) { const x = (Math.random() * 2 - 1) * look.half * 0.9, z = (Math.random() * 2 - 1) * look.half * 0.9, y = look.height(x, z); if (y > 0.3 && Math.abs(look.height(x + 1, z) - y) + Math.abs(look.height(x, z + 1) - y) > 0.5) look.dusts(x, z, 0.5, 0.8, 4); }
      if (this.shakes <= 0) shift.set(0, 0, 0);
    }
    this.all = this.all.filter(s => s.age < 4.5);
    this.all.forEach((s, i) => {
      if (s.wait > 0) s.wait -= dt; else {
        s.age += dt; const y = look.height(s.x, s.z), slow = Math.exp(-dt * 1.3);
        s.vx = (s.vx + (y - look.height(s.x + 0.5, s.z)) * 26 * dt) * slow; s.vz = (s.vz + (y - look.height(s.x, s.z + 0.5)) * 26 * dt) * slow;
        s.x += s.vx * dt; s.z += s.vz * dt; const fast = Math.hypot(s.vx, s.vz); s.spin += fast * dt * 2; s.hop = Math.abs(Math.sin(s.age * 7 + s.spin)) * Math.min(0.5, fast * 0.08);
        if (fast > 1.5 && Math.random() < dt * 0.9) look.dusts(s.x, s.z, 0.35, 0.4, 2);
      }
      const big = s.size * clamp((4.5 - s.age) / 0.8, 0, 1);
      at.position.set(s.x, look.height(s.x, s.z) + big * 0.5 + s.hop, s.z); at.rotation.set(s.spin, s.spin * 0.7, 0); at.scale.setScalar(big); at.updateMatrix(); mesh.setMatrixAt(i, at.matrix); mesh.setColorAt(i, c.set(s.grey ? '#9a958a' : '#7d6242'));
    });
    mesh.count = this.all.length; mesh.instanceMatrix.needsUpdate = mesh.instanceColor.needsUpdate = true;
  }
}
