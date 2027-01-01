// Draws what a god's hand sends down: a shower, a stroke of lightning, a grove that springs up. The simulator decides what comes of it.
import * as T from 'three';

const DROPS = 320, SPARKS = 90, WET = 4.5, DARK = new T.Color('#3d4656');

export class Heaven {
  constructor(scene, look) {
    this.look = look; this.showers = []; this.bolts = []; this.sparks = []; this.at = new T.Object3D();
    const g = new T.BufferGeometry(); g.setAttribute('position', new T.BufferAttribute(new Float32Array(DROPS * 6), 3)); g.setDrawRange(0, 0);
    this.drops = Array.from({ length: DROPS }, () => { const a = Math.random() * 6.283, r = Math.sqrt(Math.random()); return [Math.cos(a) * r, Math.random(), Math.sin(a) * r]; });
    this.rain = new T.LineSegments(g, new T.LineBasicMaterial({ color: '#dff1ff', transparent: true, opacity: 0.65 })); this.rain.frustumCulled = false; scene.add(this.rain);
    const many = (geometry, material, most) => { const m = new T.InstancedMesh(geometry, material, most); m.count = 0; m.frustumCulled = false; scene.add(m); return m; };
    this.cloud = many(new T.IcosahedronGeometry(1, 2), new T.MeshStandardMaterial({ color: '#b4c0cf', transparent: true, opacity: 0.85, roughness: 1, depthWrite: false }), 14);
    this.seeds = many(new T.OctahedronGeometry(0.24, 0), new T.MeshBasicMaterial({ color: '#d8ff9a', transparent: true, opacity: 0.9, toneMapped: false }), SPARKS);
    this.stroke = many(new T.CylinderGeometry(0.15, 0.15, 1, 4).translate(0, 0.5, 0), new T.MeshBasicMaterial({ color: '#f4f0ff', toneMapped: false, fog: false }), 40);
    this.rain.renderOrder = 2; this.cloud.renderOrder = 3; // after the sea, which would else be painted over them
  }

  clear() { this.showers = []; this.bolts = []; this.sparks = []; }
  shower(x, z) { this.showers = [...this.showers, { x, z, age: 0 }].slice(-2); }
  /** A storm that follows your hand, darker the longer you hold it. It drifts away once you let go. */
  lead(x, z) { const s = this.showers.at(-1); if (s?.led) { s.to = [x, z]; s.age = Math.min(s.age, 1.2); s.dark = Math.min(1, s.dark + 0.07); } else this.showers = [{ x, z, age: 0, led: true, to: [x, z], dark: 0 }]; }
  grove(x, z) { for (let i = 0; i < 45 && this.sparks.length < SPARKS; i++) { const a = Math.random() * 6.283, r = Math.sqrt(Math.random()) * 5.5; this.sparks.push({ x: x + Math.cos(a) * r, z: z + Math.sin(a) * r, age: -Math.random() * 0.5, up: 1 + Math.random() * 1.6 }); } }
  /** Zigzag down to the spot, with a branch or two. */
  bolt(x, z) {
    const y = this.look.height(x, z), parts = [], run = (from, to, n, wide, thick) => { let a = from; for (let i = 1; i <= n; i++) { const t = i / n, b = from.clone().lerp(to, t); if (i < n) b.add(new T.Vector3((Math.random() - 0.5) * wide, 0, (Math.random() - 0.5) * wide)); parts.push([a, b, thick]); a = b; if (thick === 1 && i > 2 && i < n - 2 && Math.random() < 0.3 && parts.length < 30) run(a, a.clone().add(new T.Vector3((Math.random() - 0.5) * 9, -5, (Math.random() - 0.5) * 9)), 3, 1.5, 0.5); } };
    run(new T.Vector3(x + 3, y + 30, z - 3), new T.Vector3(x, y, z), 12, 2.6, 1); this.bolts = [{ parts: parts.slice(0, 40), age: 0 }]; this.look.country.flash = 0.6;
  }

  draw(dt) {
    const { at, look } = this, up = new T.Vector3(0, 1, 0), way = new T.Vector3(); let n = 0, k = 0;
    this.showers = this.showers.filter(s => (s.age += dt) < WET); this.bolts = this.bolts.filter(b => (b.age += dt) < 0.38);
    for (const s of this.showers) if (s.led) { const k = 1 - Math.exp(-dt * 6); s.x += (s.to[0] - s.x) * k; s.z += (s.to[1] - s.z) * k; }
    const p = this.rain.geometry.attributes.position, here = this.showers.at(-1); this.cloud.material.color.set('#b4c0cf').lerp(DARK, here?.dark ?? 0);
    for (const s of this.showers) { const full = Math.min(1, s.age * 2.5, (WET - s.age) * 1.5), y = look.height(s.x, s.z) + 13; for (let i = 0; i < 7; i++) { const a = i * 0.9; at.position.set(s.x + Math.cos(a) * (i ? 3.4 : 0), y + (i % 2) * 0.9, s.z + Math.sin(a) * (i ? 3.4 : 0)); at.rotation.set(0, i, 0); at.scale.set(3.4 * full, 1.7 * full, 3 * full); at.updateMatrix(); this.cloud.setMatrixAt(k++, at.matrix); } }
    if (here && here.age > 0.35 && here.age < WET - 0.4) for (; n < DROPS; n++) { const [a, b, c] = this.drops[n], x = here.x + a * 7, z = here.z + c * 7, y0 = look.height(x, z), y = y0 + 13 * (1 - ((b + here.age * 1.9) % 1)); p.setXYZ(n * 2, x, y, z); p.setXYZ(n * 2 + 1, x, y + 0.75, z); }
    this.rain.geometry.setDrawRange(0, n * 2); p.needsUpdate = n > 0; this.cloud.count = k; this.cloud.instanceMatrix.needsUpdate = true;
    n = 0; for (const b of this.bolts) if (b.age < 0.12 || b.age > 0.18) for (const [from, to, thick] of b.parts) { way.copy(to).sub(from); const long = way.length(); at.position.copy(from); at.quaternion.setFromUnitVectors(up, way.normalize()); at.scale.set(thick * (b.age < 0.12 ? 1.6 : 0.8), long, thick * (b.age < 0.12 ? 1.6 : 0.8)); at.updateMatrix(); this.stroke.setMatrixAt(n++, at.matrix); }
    this.stroke.count = n; this.stroke.instanceMatrix.needsUpdate = true;
    this.sparks = this.sparks.filter(s => (s.age += dt) < 1.6); n = 0; for (const s of this.sparks) { if (s.age < 0) continue; at.position.set(s.x, look.height(s.x, s.z) + 0.2 + s.age * s.up, s.z); at.rotation.set(s.age * 3, s.x, 0); at.scale.setScalar(Math.sin(s.age / 1.6 * Math.PI)); at.updateMatrix(); this.seeds.setMatrixAt(n++, at.matrix); }
    this.seeds.count = n; this.seeds.instanceMatrix.needsUpdate = true;
  }
}
