// Draws the people, what they hold, and the best things of each tribe around its home. It decides nothing.
import * as T from 'three';
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js';
import { colour } from './words.js';
import { Clothes } from './clothes.js';

// People and what they make are drawn 1.7 times as large as they are, or a phone could not show them.
const LARGE = 1.7, CELL = 0.1 * LARGE, SIDE = 11, MOST = 40, LIES = 14, HELD = 2400, KEPT = 2400, TRIBES = ['#d9583f', '#3f68c9'], SKINS = ['#8d5a3c', '#a9714b', '#6f4630', '#c08a5e'];
const at = new T.Object3D(), c = new T.Color(), v = new T.Vector3(), q = new T.Quaternion();

export class Folk {
  constructor(scene, look) {
    this.look = look; this.all = []; this.places = new Map(); this.things = new Map(); this.kept = ''; this.chosen = null; this.flung = new Map(); this.time = 0; this.glows = []; this.fallen = [];
    const many = (g, most, shadow = true) => { const m = new T.InstancedMesh(g, new T.MeshStandardMaterial({ roughness: 0.95, flatShading: true }), most); m.count = 0; m.frustumCulled = false; m.castShadow = shadow; m.receiveShadow = true; m.setColorAt(0, c.set('#fff')); scene.add(m); return m; };
    this.skins = many(mergeGeometries([new T.SphereGeometry(0.17, 8, 6).translate(0, 1.5, 0), new T.CapsuleGeometry(0.055, 0.5, 2, 5).rotateZ(0.25).translate(-0.27, 0.98, 0), new T.CapsuleGeometry(0.055, 0.5, 2, 5).rotateZ(-0.25).translate(0.27, 0.98, 0), new T.CapsuleGeometry(0.075, 0.5, 2, 5).translate(-0.1, 0.3, 0), new T.CapsuleGeometry(0.075, 0.5, 2, 5).translate(0.1, 0.3, 0)]), MOST);
    this.furs = many(new T.CylinderGeometry(0.15, 0.25, 0.75, 7).translate(0, 0.95, 0), MOST);
    this.clothes = new Clothes(scene); const cube = new T.BoxGeometry(1, 1, 1); this.held = many(cube, HELD); this.homes = many(cube, KEPT);
    // Whoever stands behind a tree or a hill shows through it as a faint shape, or nobody could be found in a wood.
    this.veil = new T.InstancedMesh(mergeGeometries([this.skins.geometry, this.furs.geometry].map(g => g.index ? g.toNonIndexed() : g)), new T.MeshBasicMaterial({ transparent: true, opacity: 0.38, depthWrite: false, depthFunc: T.GreaterDepth, polygonOffset: true, polygonOffsetFactor: 0, polygonOffsetUnits: -9000 }), MOST); this.veil.count = 0; this.veil.frustumCulled = false; this.veil.renderOrder = 1; this.veil.setColorAt(0, c.set('#fff')); scene.add(this.veil);
    // The chosen one shines through whatever stands in front.
    this.ghost = new T.Mesh(this.furs.geometry, new T.MeshBasicMaterial({ color: '#ffe6b0', transparent: true, opacity: 0.4, depthTest: false })); this.ghost.add(new T.Mesh(this.skins.geometry, this.ghost.material)); this.ghost.renderOrder = 1; this.ghost.matrixAutoUpdate = false; this.ghost.visible = false; scene.add(this.ghost);
    this.ring = new T.Mesh(new T.RingGeometry(0.75, 0.95, 36).rotateX(-Math.PI / 2), new T.MeshBasicMaterial({ color: '#ffd48a', transparent: true, opacity: 0.95, depthTest: false })); this.ring.renderOrder = 2; this.ring.visible = false; scene.add(this.ring);
  }

  /** Forget everybody: another world is shown from here on. */
  clear() { this.all = []; this.fallen = []; this.flung.clear(); this.places.clear(); this.things.clear(); this.kept = ''; this.chosen = null; }

  /** Who is off their feet: hanging from the hand, flying or tumbling. */
  air(flung) {
    // Whoever was in the air and is not any more has just landed.
    for (const [id, f] of this.flung) if (!f.held && !flung.some(o => o.person && o.id === id)) this.look.puff(f.at[0], f.at[2], 0.15, 0.4);
    this.flung = new Map(flung.filter(f => f.person).map(f => [f.id, f]));
  }

  /** Who is where now. `holds` gives what somebody has in hand. */
  show(all, holds) {
    this.all = all; const here = new Set(all.map(p => p.id));
    for (const id of this.places.keys()) if (!here.has(id)) { const s = this.places.get(id); this.fallen.push({ x: s.x, z: s.z, turn: s.turn, id, tribe: s.p.tribe, size: s.size ?? LARGE, age: 0 }); this.places.delete(id); this.things.delete(id); }
    for (const p of all) {
      const s = this.places.get(p.id) ?? { x: p.x, z: p.z, turn: p.id, far: 0 }; this.places.set(p.id, s); s.p = p;
      const key = `${p.state}|${p.doing}`; if (s.key !== key) { s.key = key; this.things.set(p.id, p.carried ? null : holds(p.id)); }
    }
  }

  /** The best things a tribe has lie around its home, one place for each doing. What is used where it stands is in works.js. `best` gives a thing and its number. */
  keep(homes, best) {
    const has = homes.flatMap(([x, z], t) => [0, 2, 3, 4, 7, 8, 9].map(d => ({ x, z, d, ...best(t, d) }))).filter(h => h.thing), key = has.map(h => `${h.x},${h.z},${h.d},${h.number}`).join(); if (key === this.kept) return; this.kept = key; let n = 0;
    for (const { x, z, d, thing } of has) { const a = d / 10 * 6.283, r = 4.2, px = x + Math.cos(a) * r, pz = z + Math.sin(a) * r, y = this.look.height(px, pz); if (y > 0) n = this.build(this.homes, n, thing, px, y, pz, a + Math.PI / 2, 0); }
    this.finish(this.homes, n);
  }

  /** Puts one thing down, cell by cell. `lean` turns it around its left end, `deep` is how many cells it reaches away from you. */
  build(mesh, n, thing, x, y, z, turn, lean, deep = 2.2) {
    const cells = thing.cells, sin = Math.sin(turn), cos = Math.cos(turn), sl = Math.sin(lean), cl = Math.cos(lean); let low = SIDE, left = SIDE, right = 0;
    cells.forEach((s, i) => { if (s) { low = Math.min(low, Math.floor(i / SIDE)); left = Math.min(left, i % SIDE); right = Math.max(right, i % SIDE); } });
    const mid = (left + right) / 2;
    for (let i = 0; i < cells.length && n < mesh.instanceMatrix.count; i++) {
      if (!cells[i]) continue; const a = (i % SIDE - mid) * CELL, b = (Math.floor(i / SIDE) - low + 0.5) * CELL, u = a * cl - b * sl, w = a * sl + b * cl;
      at.position.set(x + u * cos, y + w, z - u * sin); at.rotation.set(0, turn, lean); at.scale.set(CELL, CELL, CELL * deep); at.updateMatrix(); mesh.setMatrixAt(n, at.matrix);
      const k = thing.kinds[cells[i] - 1]; mesh.setColorAt(n++, c.setRGB(...(k.rgb ??= colour(k)).map(q => q / 255), T.SRGBColorSpace));
    }
    return n;
  }
  finish(mesh, n) { mesh.count = n; mesh.instanceMatrix.needsUpdate = mesh.instanceColor.needsUpdate = true; }

  /** Eases everybody to where they are. */
  draw(dt) {
    this.time += dt; this.clothes.begin(); const k = 1 - Math.exp(-dt * 9), { look } = this; let n = 0, cells = 0; this.ring.visible = this.ghost.visible = false; for (const g of this.glows) g.age += dt; this.glows = this.glows.filter(g => g.age < 1.6);
    for (const p of this.all) {
      if (n >= MOST) break; const s = this.places.get(p.id), dx = p.x - s.x, dz = p.z - s.z, far = Math.hypot(dx, dz);
      s.x += dx * k; s.z += dz * k; if (far > 0.03) s.turn += Math.atan2(Math.sin(Math.atan2(dx, dz) - s.turn), Math.cos(Math.atan2(dx, dz) - s.turn)) * k;
      const walks = (p.state === 1 || p.state === 3) && far > 0.03, busy = p.state === 2, d = p.doing % 20, beat = Math.sin(this.time * (busy ? 5 : 11) + p.id * 2);
      const size = LARGE * (p.carried ? 0.32 : Math.min(1, 0.45 + p.age * 0.055)), lies = (s.size = size, busy && d === 1), y = Math.max(look.height(s.x, s.z), -0.25) + (p.carried ? LARGE * 0.9 : walks ? Math.abs(beat) * (p.state === 3 ? 0.16 : 0.07) : 0);
      const side = p.carried ? 0.35 : 0; at.position.set(s.x + Math.cos(s.turn) * side, y + (lies ? 0.25 : 0), s.z - Math.sin(s.turn) * side); at.rotation.set(lies ? -Math.PI / 2 : busy ? 0.15 + beat * 0.12 : walks ? 0.08 : 0, s.turn, walks ? beat * 0.05 : 0, 'YXZ'); at.scale.setScalar(size); at.updateMatrix(); const f = this.flung.get(p.id); if (f) this.hang(s, f, size);
      // Who trusts you hops towards your hand, who fears you ducks.
      const near = this.god && !p.carried && !lies && !f ? Math.max(0, 1 - Math.hypot(this.god.x - s.x, this.god.z - s.z) / 9) : 0; if (near > 0 && Math.abs(p.trust) > 0.15) { if (p.trust > 0) at.position.y += Math.abs(Math.sin(this.time * 7 + p.id)) * 0.5 * near; else { at.scale.y *= 1 - 0.35 * Math.min(1, near * 2); at.rotation.x = 0.45 * near; at.position.x += Math.sin(this.time * 40 + p.id) * 0.03; } at.updateMatrix(); }
      if (!f) s.fly = s.spin = null; const weak = 1 - p.strength, lit = this.glows.find(g => g.id === p.id), glow = lit ? Math.sin(lit.age / 1.6 * Math.PI) : 0;
      this.clothes.put(p.id, at.matrix); this.skins.setMatrixAt(n, at.matrix); this.furs.setMatrixAt(n, at.matrix); this.veil.setMatrixAt(n, at.matrix); this.veil.setColorAt(n, c.set(TRIBES[p.tribe])); this.skins.setColorAt(n, c.set(SKINS[p.id % 4]).lerp(v2('#b9b2a4'), weak * 0.7)); this.furs.setColorAt(n++, c.set(TRIBES[p.tribe]).lerp(v2('#8d877c'), weak * 0.6).lerp(v2(lit?.good ? '#fff0a8' : '#14203a'), glow * 0.85));
      if (p.id === this.chosen) { this.ring.visible = this.ghost.visible = true; this.ghost.matrix.copy(at.matrix); this.ghost.matrixWorldNeedsUpdate = true; this.ring.position.set(s.x, look.height(s.x, s.z) + 0.1, s.z); }
      const thing = this.things.get(p.id); if (thing && !p.carried && !f) { const out = lies || d === 5 || d === 2 ? 0 : 0.75, low = lies || d === 5 || d === 2 ? 0 : busy ? 0.7 : 0.55; cells = this.build(this.held, cells, thing, s.x + Math.sin(s.turn) * out, y + low, s.z + Math.cos(s.turn) * out, s.turn - Math.PI / 2, busy && d === 3 ? beat * 0.8 : 0); }
    }
    this.clothes.end();
    // The dead lie where they died for a while, and then the ground takes them.
    this.fallen = this.fallen.filter(f => (f.age += dt) < LIES);
    for (const f of this.fallen) { if (n >= MOST) break; at.position.set(f.x, Math.max(0, look.height(f.x, f.z)) + 0.25 - Math.max(0, f.age - LIES + 2) * 0.4, f.z); at.rotation.set(-Math.PI / 2, f.turn, 0, 'YXZ'); at.scale.setScalar(f.size); at.updateMatrix(); for (const m of [this.skins, this.furs]) m.setMatrixAt(n, at.matrix); this.skins.setColorAt(n, c.set('#b9b2a4')); this.furs.setColorAt(n, c.set(TRIBES[f.tribe]).lerp(v2('#8d877c'), 0.55)); at.scale.setScalar(0); at.updateMatrix(); this.veil.setMatrixAt(n++, at.matrix); }
    this.skins.count = this.furs.count = this.veil.count = n; for (const m of [this.skins, this.furs, this.veil]) m.instanceMatrix.needsUpdate = m.instanceColor.needsUpdate = true; this.finish(this.held, cells);
  }

  /** Puts somebody where the simulator says their body is, eased, with their feet on the ground they fall to. */
  hang(s, f, size) { s.fly ??= new T.Vector3(...f.at); s.fly.lerp(v.set(...f.at), 0.5); s.x = s.fly.x; s.z = s.fly.z; q.set(...f.turn); (s.spin ??= q.clone()).slerp(q, 0.4); at.quaternion.copy(s.spin); at.position.set(0, -0.85 * size, 0).applyQuaternion(s.spin).add(s.fly); at.updateMatrix(); }

  /** The person nearest to a point on the screen, or null. */
  pick(x, y, near) {
    let best = null, least = near;
    for (const p of this.all) { if (p.carried) continue; const s = this.places.get(p.id); v.set(s.x, this.look.height(s.x, s.z) + LARGE * 0.8, s.z).project(this.look.cam); const d = Math.hypot((v.x + 1) / 2 * innerWidth - x, (1 - v.y) / 2 * innerHeight - y); if (d < least && v.z < 1) { least = d; best = p.id; } }
    return best;
  }
  /** Lights somebody up for a moment, warm or dark. */
  touch(id, good) { this.glows = this.glows.filter(g => g.id !== id); this.glows.push({ id, good, age: 0 }); }
  /** The top of somebody's head. */
  head(id) { const s = this.places.get(id); if (!s) return null; const f = this.flung.get(id); return f ? [f.at[0], f.at[1] + 1.6, f.at[2]] : [s.x, Math.max(0, this.look.height(s.x, s.z)) + LARGE * 1.75, s.z]; }
}
const other = new T.Color(), v2 = colour => other.set(colour);

/** A flat picture of a thing, as large as fits. On stone, if a colour is given. */
export function picture(canvas, thing, stone) {
  const g = canvas.getContext('2d'), n = canvas.width; g.clearRect(0, 0, n, n); if (stone) { g.fillStyle = stone; g.beginPath(); g.roundRect(0, 0, n, n, n / 6); g.fill(); } if (!thing) return; let low = SIDE, top = 0, left = SIDE, right = 0;
  thing.cells.forEach((s, i) => { if (s) { const x = i % SIDE, y = Math.floor(i / SIDE); low = Math.min(low, y); top = Math.max(top, y); left = Math.min(left, x); right = Math.max(right, x); } });
  // Small things are drawn larger, and a dark edge keeps pale stuffs from fading into the paper.
  const wide = Math.max(right - left + 1, top - low + 1, 4) + 1, cell = n / wide, dx = (wide - left - right - 1) / 2, dy = (wide - low - top - 1) / 2, edge = Math.max(2, n / 40);
  const each = work => thing.cells.forEach((s, i) => { if (s) work(s, (i % SIDE + dx) * cell, n - (Math.floor(i / SIDE) + dy + 1) * cell); });
  g.fillStyle = '#3b2f26'; each((s, x, y) => g.fillRect(x - edge, y - edge, cell + 2 * edge, cell + 2 * edge));
  each((s, x, y) => { g.fillStyle = `rgb(${colour(thing.kinds[s - 1])})`; g.fillRect(x, y, cell + 0.5, cell + 0.5); g.fillStyle = '#ffffff30'; g.fillRect(x, y, cell, cell * 0.18); });
}
