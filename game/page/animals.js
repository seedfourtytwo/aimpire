// Draws the animals and what is left of the dead. They glide between the places the simulator gives them; nothing is decided here.
import * as T from 'three';
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js';

const turned = new T.Quaternion(), up = new T.Vector3(0, 1, 0);
const MOST = 240, DEAD = 160;
// Metres as drawn, a little larger than life so they can be seen: body [long, high, wide], leg length, head, neck, and what is on the head.
const KINDS = [
  { names: ['hare', 'hares'], colour: '#a5835c', pale: '#e8dcc6', body: [0.52, 0.32, 0.3], leg: 0.16, head: 0.23, neck: 0.12, ears: 0.34, hop: 0.28 },
  { names: ['deer', 'deer'], colour: '#a9673a', pale: '#ecd9b8', body: [1.15, 0.5, 0.42], leg: 0.62, head: 0.3, neck: 0.5, ears: 0.2, hop: 0.16 },
  { names: ['ox', 'oxen'], colour: '#5b4334', pale: '#8a6b52', body: [1.8, 1.0, 0.85], leg: 0.55, head: 0.52, neck: 0.12, horns: 0.42, hop: 0.05 },
  { names: ['wolf', 'wolves'], colour: '#5d6167', pale: '#a8a9a6', body: [1.0, 0.42, 0.36], leg: 0.42, head: 0.32, neck: 0.18, ears: 0.17, tail: 0.6, hop: 0.12 },
];

function shape({ colour, pale, body: [long, high, wide], leg, head, neck, ears, horns, tail }) {
  const parts = [], put = (g, c, x, y, z, tilt = 0) => { g = g.toNonIndexed(); g.rotateZ(tilt).translate(x, y, z); const t = new T.Color(c), a = new Float32Array(g.attributes.position.count * 3); for (let i = 0; i < a.length; i += 3) t.toArray(a, i); g.setAttribute('color', new T.BufferAttribute(a, 3)); g.deleteAttribute('uv'); parts.push(g); };
  const top = leg + high, hx = long / 2 + head * 0.35, hy = top + neck;
  put(new T.BoxGeometry(long, high, wide), colour, 0, leg + high / 2, 0); put(new T.BoxGeometry(long * 0.8, high * 0.25, wide * 0.8), pale, 0, leg, 0);
  for (const x of [-1, 1]) for (const z of [-1, 1]) put(new T.BoxGeometry(0.1 + wide * 0.12, leg + 0.1, 0.1 + wide * 0.12), colour, x * long * 0.4, leg / 2, z * wide * 0.33);
  if (neck > 0.15) put(new T.BoxGeometry(head * 0.6, neck + head * 0.8, head * 0.6), colour, long / 2 - 0.04, top + neck * 0.35, 0, -0.35);
  put(new T.BoxGeometry(head * 1.25, head * 0.85, head * 0.85), colour, hx, hy, 0); put(new T.BoxGeometry(head * 0.55, head * 0.45, head * 0.5), pale, hx + head * 0.7, hy - head * 0.14, 0);
  for (const z of [-1, 1]) { if (ears) put(new T.ConeGeometry(0.075, ears, 4), colour, hx - head * 0.35, hy + head * 0.4 + ears / 2, z * head * 0.28, 0.2); if (horns) put(new T.ConeGeometry(0.09, horns, 5), '#e9dfc8', hx, hy + head * 0.4 + horns * 0.35, z * head * 0.55); }
  put(new T.BoxGeometry(tail ?? 0.14, 0.12, 0.12), tail ? colour : pale, -long / 2 - (tail ?? 0.1) * 0.4, top - 0.1, 0, tail ? 0.5 : 0);
  return mergeGeometries(parts);
}

export class Animals {
  constructor(scene, look) {
    this.look = look; this.all = new Map(); this.dead = []; this.at = new T.Object3D(); this.time = 0; this.pace = 1;
    const many = (g, m, n) => { const k = new T.InstancedMesh(g, m, n); k.count = 0; k.frustumCulled = false; k.castShadow = true; scene.add(k); return k; };
    this.herds = KINDS.map(k => many(shape(k), new T.MeshStandardMaterial({ vertexColors: true, roughness: 1, flatShading: true }), MOST));
    this.flesh = many(new T.SphereGeometry(0.5, 7, 4).scale(1, 0.4, 0.7), new T.MeshStandardMaterial({ color: '#8c4a3a', roughness: 1, flatShading: true }), DEAD);
    const rib = i => new T.TorusGeometry(0.2, 0.035, 4, 7, Math.PI).rotateY(Math.PI / 2).translate(i * 0.16, 0, 0);
    this.bones = many(mergeGeometries([-1.5, -0.5, 0.5, 1.5].map(rib).concat(new T.CylinderGeometry(0.04, 0.04, 0.8, 5).rotateZ(Math.PI / 2).translate(0, 0.2, 0))), new T.MeshStandardMaterial({ color: '#efe6d0', roughness: 0.9, flatShading: true }), DEAD);
  }

  /** Who hangs in the air or tumbles. */
  air(flung) { this.flung = new Map(flung.filter(f => !f.person).map(f => [f.id, f])); }

  /** The animal nearest to a point on the screen, or null. */
  pick(x, y, near) { let best = null, least = near; for (const [id, a] of this.all) { const p = this.look.onScreen(a.x, this.look.footing(a.x, a.z) + 0.6, a.z), d = p ? Math.hypot(p[0] - x, p[1] - y) : 1e9; if (d < least) { least = d; best = id; } } return best; }

  clear() { this.all.clear(); this.dead = []; }

  /** Where they are now. `pace`: how many times faster than life the days pass. */
  show(beasts, remains, pace) {
    this.pace = pace; const here = new Set();
    for (const b of beasts) { here.add(b.id); const a = this.all.get(b.id); if (a) a.to = b; else this.all.set(b.id, { to: b, x: b.x, z: b.z, way: b.way, step: 0 }); }
    for (const id of this.all.keys()) if (!here.has(id)) this.all.delete(id);
    this.dead = remains;
  }

  /** "12 hares, 3 deer, " for the line at the top. */
  tell() { const n = KINDS.map(() => 0); for (const a of this.all.values()) n[a.to.kind]++; return KINDS.map((k, i) => n[i] ? `${n[i]} ${k.names[n[i] > 1 ? 1 : 0]}, ` : '').join(''); }

  draw(dt) {
    const { at, look, herds } = this, n = herds.map(() => 0), k = 1 - Math.exp(-dt * (this.pace > 4 ? 7 : 1.8)); this.time += dt;
    for (const [id, a] of this.all) {
      const { to } = a, f = this.flung?.get(id), kind = KINDS[to.kind], dx = (to.x - a.x) * k, dz = (to.z - a.z) * k, moved = Math.hypot(dx, dz); a.x += dx; a.z += dz;
      const turn = Math.atan2(Math.sin(to.way - a.way), Math.cos(to.way - a.way)); a.way += turn * (1 - Math.exp(-dt * 5)); a.step += moved * 3.2;
      const going = Math.min(1, moved / Math.max(dt, 1e-3)), size = 0.45 + 0.55 * to.size;
      at.position.set(a.x, look.footing(a.x, a.z) - 0.03 + Math.abs(Math.sin(a.step)) * kind.hop * going, a.z); at.rotation.set(0, -a.way, Math.sin(a.step * 2) * 0.07 * going); at.scale.setScalar(size * 1.15); if (f) { a.x = f.at[0]; a.z = f.at[2]; at.quaternion.set(...f.turn).multiply(turned.setFromAxisAngle(up, -a.way)); at.position.set(...f.at); at.position.y -= 0.6 * size; } at.updateMatrix(); herds[to.kind].setMatrixAt(n[to.kind]++, at.matrix);
    }
    herds.forEach((h, i) => { h.count = n[i]; h.instanceMatrix.needsUpdate = true; });
    let f = 0, b = 0;
    for (const r of this.dead) {
      const y = look.footing(r.x, r.z), turn = r.x * 7 + r.z * 3; at.rotation.set(0, turn, 0);
      if (r.flesh > 0.3 && f < DEAD) { at.position.set(r.x, y + 0.08, r.z); at.scale.setScalar(0.32 * Math.cbrt(r.flesh)); at.updateMatrix(); this.flesh.setMatrixAt(f++, at.matrix); }
      if (r.bone > 0.05 && b < DEAD) { at.position.set(r.x, y + 0.02, r.z); at.scale.setScalar(0.5 * Math.cbrt(r.bone)); at.updateMatrix(); this.bones.setMatrixAt(b++, at.matrix); }
    }
    this.flesh.count = f; this.bones.count = b; this.flesh.instanceMatrix.needsUpdate = this.bones.instanceMatrix.needsUpdate = true;
  }
}
