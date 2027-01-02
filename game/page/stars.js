// Stars that fall, the pieces that lie there, those somebody carries, and the heap each people has at home. All of it is counted in the simulator.
import * as T from 'three';

const PIECES = 90, FALLS = 1.1, GLOWS = 9, LARGE = 1.7; // most that can be drawn; seconds from the sky to the ground, and until the pit has cooled
const at = new T.Object3D(), up = new T.Vector3(0, 1, 0), way = new T.Vector3(), c = new T.Color();

export class Stars {
  constructor(scene, look) {
    this.look = look; this.falls = []; this.lie = []; this.heaps = []; this.carried = []; this.time = 0; this.last = null;
    this.pieces = new T.InstancedMesh(new T.DodecahedronGeometry(0.34, 0), new T.MeshStandardMaterial({ color: '#c3cddd', roughness: 0.28, metalness: 0.55, flatShading: true, emissive: '#39455e', emissiveIntensity: 0.6 }), PIECES);
    this.pieces.count = 0; this.pieces.frustumCulled = false; this.pieces.castShadow = true; this.pieces.setColorAt(0, c.set('#fff')); scene.add(this.pieces);
    const light = (colour, opacity) => new T.MeshBasicMaterial({ color: colour, transparent: true, opacity, depthWrite: false });
    this.tail = new T.Mesh(new T.ConeGeometry(0.7, 1, 10, 1, true).translate(0, 0.5, 0), light('#ff9a3c', 0.6)); this.head = new T.Mesh(new T.SphereGeometry(0.9, 12, 8), light('#ffe9b8', 1)); this.glow = new T.Mesh(new T.CircleGeometry(2.3, 28).rotateX(-Math.PI / 2), light('#ff5a1e', 0.5));
    for (const m of [this.tail, this.head, this.glow]) { m.visible = false; m.renderOrder = 3; scene.add(m); }
  }
  clear() { this.falls = []; this.lie = []; this.heaps = []; this.carried = []; this.last = null; this.hot = null; }

  /** `lie` and `iron` as world.js tells them, `homes` where each people lives, `day` the land's own day. A star is seen to fall only if it fell just now. */
  show(lie, iron, homes, day) {
    const mine = lie.filter(s => s.day), newest = mine.reduce((a, s) => Math.max(a, s.day), 0);
    if (this.last !== null && newest > this.last && day - newest < 2) { const s = mine.find(s => s.day === newest); this.fall(s.x, s.z); }
    this.last = Math.max(this.last ?? 0, newest); this.lie = lie; this.carried = iron.carried; this.heaps = homes.map(([x, z], t) => ({ x: x + 2.6, z: z - 2.6, left: iron.has[t] ?? 0 })).filter(h => h.left);
  }
  fall(x, z) { this.falls = [{ x, z, age: 0 }]; }
  /** Where one is coming down or has just come down. */
  get spot() { return this.falls[0] ?? this.hot; }

  /** Words for a heap or a pit under a finger. */
  at(p, tribe) {
    const near = o => Math.hypot(o.x - p.x, o.z - p.z) < 2, many = n => `${n} ${n > 1 ? 'pieces' : 'piece'}`, s = this.lie.find(near), h = this.heaps.find(near);
    return s ? `${s.left > 1 ? 'Pieces' : 'A piece'} of a fallen star, hard and heavy iron. ${s.left > 1 ? `${s.left} are left` : 'It is the last one here'}. Whoever fetches ${s.left > 1 ? 'one' : 'it'} has it, and nobody else.` : h ? `${many(h.left)} of a fallen star, at the home of ${tribe(h)}. There is no more of it than what falls from the sky.` : null;
  }

  draw(dt) {
    const { look, pieces } = this; this.time += dt; let n = 0;
    const put = (x, y, z, k, size = 1) => { if (n >= PIECES) return; at.position.set(x, y, z); at.rotation.set(k * 1.7, k * 2.9, k); at.scale.setScalar(size); at.updateMatrix(); pieces.setMatrixAt(n, at.matrix); const shine = 0.8 + 0.5 * Math.max(0, Math.sin(this.time * 1.7 + k * 2.1)) ** 12; pieces.setColorAt(n++, c.setScalar(shine)); };
    const heap = (x, z, many, wide) => { for (let i = 0; i < Math.min(many, 14); i++) { const a = i * 2.4, r = wide * Math.sqrt(i / 9), px = x + Math.cos(a) * r, pz = z + Math.sin(a) * r; put(px, Math.max(0, look.height(px, pz)) + 0.22, pz, i + x, 0.85 + (i * 7 % 5) * 0.09); } };
    const f = this.falls[0], hidden = f && f.age < FALLS;
    for (const s of this.lie) if (!(hidden && s.x === f.x && s.z === f.z)) heap(s.x, s.z, s.left, 1.5);
    for (const h of this.heaps) heap(h.x, h.z, h.left, 0.85);
    for (const id of this.carried) { const s = look.folk.places.get(id); if (s) put(s.x + Math.sin(s.turn) * 0.55, Math.max(0, look.footing(s.x, s.z)) + LARGE * 0.95, s.z + Math.cos(s.turn) * 0.55, id, 1.05); }
    pieces.count = n; pieces.instanceMatrix.needsUpdate = true; if (pieces.instanceColor) pieces.instanceColor.needsUpdate = true;

    this.tail.visible = this.head.visible = false;
    if (f) {
      const was = f.age; f.age += dt; const y = Math.max(0, look.height(f.x, f.z));
      if (f.age < FALLS) { const k = 1 - f.age / FALLS; at.position.set(f.x + 34 * k, y + 52 * k, f.z - 26 * k); way.set(34, 52, -26).normalize(); this.head.position.copy(at.position); this.tail.position.copy(at.position); this.tail.quaternion.setFromUnitVectors(up, way); this.tail.scale.set(1, 16, 1); this.head.visible = this.tail.visible = true; }
      else if (was < FALLS) { look.country.flash = 0.9; look.puff(f.x, f.z, 1, 7); look.dusts(f.x, f.z, 1, 4, 30); look.upheaval.shakes = Math.max(look.upheaval.shakes, 0.7); this.hot = f; f.cools = 0; this.falls = []; }
    }
    if (this.hot) { this.hot.cools += dt; const left = 1 - this.hot.cools / GLOWS; this.glow.visible = left > 0; if (left > 0) { this.glow.position.set(this.hot.x, Math.max(0, look.height(this.hot.x, this.hot.z)) + 0.4, this.hot.z); this.glow.material.opacity = 0.8 * left; } else this.hot = null; } else this.glow.visible = false;
  }
}
