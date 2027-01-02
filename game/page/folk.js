// Draws the people, what they hold, and the best things of each tribe around its home. It decides nothing.
import * as T from 'three';
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js';
import { Things, tint, parts } from './things.js';
import { now as pose } from './rites.js';
import { Clothes } from './clothes.js';

// People and what they make are drawn 1.7 times as large as they are, or a phone could not show them.
const LARGE = 1.7, CELL = 0.1 * LARGE, MOST = 60, LIES = 14, PARTS = 900, TRIBES = ['#d9583f', '#3f68c9', '#dba02c', '#8a55bd', '#5a9a3a', '#e0789f', '#2a9f9b', '#858b96'], SKINS = ['#8d5a3c', '#a9714b', '#6f4630', '#c08a5e'];
const BUILDS = [[1.1, 0.93, 1.1], [0.93, 1.1, 0.93], [1.02, 1.02, 1.02], [1, 0.97, 1]], HAIR = ['#3a2a20', '#5a3b24', '#241c18', '#7a5a38'];
const NONE = new T.Matrix4().makeScale(0, 0, 0), at = new T.Object3D(), c = new T.Color(), v = new T.Vector3(), q = new T.Quaternion();

export class Folk {
  constructor(scene, look) {
    this.look = look; this.all = []; this.places = new Map(); this.things = new Map(); this.kept = ''; this.chosen = null; this.flung = new Map(); this.time = 0; this.glows = []; this.fallen = [];
    const many = (g, most, shadow = true) => { const m = new T.InstancedMesh(g, new T.MeshStandardMaterial({ roughness: 0.95, flatShading: true }), most); m.count = 0; m.frustumCulled = false; m.castShadow = shadow; m.receiveShadow = true; m.setColorAt(0, c.set('#fff')); scene.add(m); return m; };
    this.skins = many(mergeGeometries([new T.SphereGeometry(0.17, 8, 6).translate(0, 1.5, 0), new T.CapsuleGeometry(0.055, 0.5, 2, 5).rotateZ(0.25).translate(-0.27, 0.98, 0), new T.CapsuleGeometry(0.055, 0.5, 2, 5).rotateZ(-0.25).translate(0.27, 0.98, 0), new T.CapsuleGeometry(0.075, 0.5, 2, 5).translate(-0.1, 0.3, 0), new T.CapsuleGeometry(0.075, 0.5, 2, 5).translate(0.1, 0.3, 0)]), MOST);
    this.raised = many(mergeGeometries([new T.SphereGeometry(0.17, 8, 6).translate(0, 1.5, 0), new T.CapsuleGeometry(0.055, 0.55, 2, 5).rotateZ(0.35).translate(-0.33, 1.6, 0), new T.CapsuleGeometry(0.055, 0.55, 2, 5).rotateZ(-0.35).translate(0.33, 1.6, 0), new T.CapsuleGeometry(0.075, 0.5, 2, 5).translate(-0.1, 0.3, 0), new T.CapsuleGeometry(0.075, 0.5, 2, 5).translate(0.1, 0.3, 0)]), MOST); this.rites = new Map();
    this.furs = many(new T.CylinderGeometry(0.15, 0.25, 0.75, 7).translate(0, 0.95, 0), MOST);
    this.clothes = new Clothes(scene); this.held = new Things(scene, PARTS, CELL); this.homes = new Things(scene, PARTS, CELL);
    // The two peoples are built and wear their hair differently, so nobody needs the colours. The band shows what each uses most.
    this.hair = [new T.SphereGeometry(0.21, 7, 5).scale(1, 0.72, 1.05).translate(0, 1.58, -0.03), mergeGeometries([new T.SphereGeometry(0.185, 7, 5).scale(1, 0.6, 1).translate(0, 1.59, -0.02), new T.ConeGeometry(0.1, 0.34, 6).rotateX(-0.35).translate(0, 1.8, -0.08)].map(g => g.toNonIndexed())),
      mergeGeometries([new T.SphereGeometry(0.19, 7, 5).scale(1, 0.7, 1).translate(0, 1.57, -0.03), new T.SphereGeometry(0.08, 6, 4).translate(-0.19, 1.62, 0), new T.SphereGeometry(0.08, 6, 4).translate(0.19, 1.62, 0)]), mergeGeometries([new T.SphereGeometry(0.185, 7, 5).scale(1, 0.6, 1).translate(0, 1.59, -0.02), new T.CapsuleGeometry(0.07, 0.4, 2, 5).rotateX(0.12).translate(0, 1.36, -0.2)])].map(g => many(g, MOST));
    this.bands = many(new T.CylinderGeometry(0.222, 0.235, 0.12, 9).translate(0, 0.84, 0), MOST); this.plumes = many(mergeGeometries([new T.ConeGeometry(0.1, 0.72, 5).scale(1, 1, 0.45).rotateZ(0.22).translate(-0.12, 2.04, -0.06), new T.ConeGeometry(0.1, 0.9, 5).scale(1, 1, 0.45).translate(0, 2.14, -0.06), new T.ConeGeometry(0.1, 0.72, 5).scale(1, 1, 0.45).rotateZ(-0.22).translate(0.12, 2.04, -0.06)]), 4); this.voices = new Set(); /* whom a people goes by wears three feathers */ this.uses = Array(4).fill('#cbb58a');
    // Whoever stands behind a tree or a hill shows through it as a faint shape, or nobody could be found in a wood.
    this.veil = new T.InstancedMesh(mergeGeometries([this.skins.geometry, this.furs.geometry].map(g => g.index ? g.toNonIndexed() : g)), new T.MeshBasicMaterial({ transparent: true, opacity: 0.38, depthWrite: false, depthFunc: T.GreaterDepth, polygonOffset: true, polygonOffsetFactor: 0, polygonOffsetUnits: -9000 }), MOST); this.veil.count = 0; this.veil.frustumCulled = false; this.veil.renderOrder = 1; this.veil.setColorAt(0, c.set('#fff')); scene.add(this.veil);
    // The chosen one shines through whatever stands in front.
    this.ghost = new T.Mesh(this.furs.geometry, new T.MeshBasicMaterial({ color: '#ffe6b0', transparent: true, opacity: 0.5, depthWrite: false, depthFunc: T.GreaterDepth, polygonOffset: true, polygonOffsetFactor: 0, polygonOffsetUnits: -9000 })); this.ghost.add(new T.Mesh(this.skins.geometry, this.ghost.material)); this.ghost.renderOrder = 1; this.ghost.matrixAutoUpdate = false; this.ghost.visible = false; scene.add(this.ghost);
    this.ring = new T.Mesh(new T.RingGeometry(0.75, 0.95, 36).rotateX(-Math.PI / 2), new T.MeshBasicMaterial({ color: '#ffd48a', transparent: true, opacity: 0.95, depthTest: false })); this.ring.renderOrder = 2; this.ring.visible = false; scene.add(this.ring);
  }

  /** Forget everybody: another world is shown from here on. */
  clear() { this.all = []; this.fallen = []; this.flung.clear(); this.rites.clear(); this.places.clear(); this.things.clear(); this.kept = ''; this.chosen = null; }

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
    const has = homes.flatMap(([x, z], t) => [0, 2, 3, 4, 7, 8, 9].map(d => ({ x, z, d, ...best(t, d) }))).filter(h => h.thing), key = has.map(h => `${h.x},${h.z},${h.d},${h.number}`).join(); if (key === this.kept) return; this.kept = key; this.homes.start();
    homes.forEach((_, t) => { const much = new Map(); for (const h of has) if (h.x === homes[t][0] && h.z === homes[t][1]) for (const p of parts(h.thing)) { const k = tint(p.kind).join(); much.set(k, (much.get(k) ?? 0) + p.w * p.h); } const top = [...much].sort((a, b) => b[1] - a[1])[0]; if (top) this.uses[t] = `rgb(${top[0]})`; });
    for (const { x, z, d, thing } of has) { const a = d / 10 * 6.283, r = 4.2, px = x + Math.cos(a) * r, pz = z + Math.sin(a) * r, y = this.look.height(px, pz); if (y > 0) this.homes.add(thing, px, y, pz, a + Math.PI / 2); }
    this.homes.finish();
  }

  /** Eases everybody to where they are. */
  draw(dt) {
    this.time += dt; let up = 0; this.clothes.begin(); const k = 1 - Math.exp(-dt * 9), { look } = this; let n = 0; const heads = [0, 0, 0, 0]; let plumed = 0; this.held.start(); this.ring.visible = this.ghost.visible = false; for (const g of this.glows) g.age += dt; this.glows = this.glows.filter(g => g.age < 1.6);
    for (const p of this.all) {
      if (n >= MOST) break; const s = this.places.get(p.id), dx = p.x - s.x, dz = p.z - s.z, far = Math.hypot(dx, dz);
      s.x += dx * k; s.z += dz * k; if (far > 0.03) s.turn += Math.atan2(Math.sin(Math.atan2(dx, dz) - s.turn), Math.cos(Math.atan2(dx, dz) - s.turn)) * k;
      const afloat = p.state === 8, walks = !afloat && (p.state === 1 || p.state > 2) && far > 0.03, busy = p.state === 2, d = p.doing === 30 ? 5 : p.doing % 20 /* 30 is eating what was put by */, beat = Math.sin(this.time * (busy ? 5 : 11) + p.id * 2);
      const size = LARGE * (p.carried ? 0.32 : Math.min(1, 0.45 + p.age * 0.055) * (p.build ?? 1)), lies = (s.size = size, busy && d === 1), y = Math.max(look.footing(s.x, s.z), -0.25) + (afloat ? 0.75 + Math.sin(this.time * 1.7 + p.id) * 0.1 : p.carried ? LARGE * 0.9 : walks ? Math.abs(beat) * (p.state === 3 ? 0.16 : 0.07) : 0);
      const side = p.carried ? 0.35 : 0; at.position.set(s.x + Math.cos(s.turn) * side, y + (lies ? 0.25 : 0), s.z - Math.sin(s.turn) * side); at.rotation.set(lies ? -Math.PI / 2 : busy ? 0.15 + beat * 0.12 : walks ? 0.08 : 0, s.turn, walks ? beat * 0.05 : 0, 'YXZ'); at.scale.set(...BUILDS[p.tribe % 4]).multiplyScalar(size);
      // Hunger and cold show on the body: thin and bent, and shaking. So does the fat they have put on.
      const thin = p.carried ? 0 : Math.max(0, 0.85 - p.strength) / 0.85; if (!p.carried) { const round = 0.9 + 0.11 * (p.fat ?? 1); at.scale.x *= round; at.scale.z *= round; } if (thin) { at.scale.x *= 1 - 0.4 * thin; at.scale.z *= 1 - 0.4 * thin; if (!lies) at.rotation.x += 0.5 * thin; } s.lean = lies ? 0 : Math.sin(0.5 * thin) * LARGE * 1.5; if (!p.carried && p.wants[2] > 0.85) at.position.x += Math.sin(this.time * 45 + p.id) * 0.035;
      at.updateMatrix(); const f = this.flung.get(p.id); if (f) this.hang(s, f, size);
      const rite = !f && this.rites.get(p.id), does = rite && pose(rite); if (does) { this.dance(s, does.move, size); at.updateMatrix(); }
      // Who trusts you hops towards your hand, who fears you ducks.
      const near = this.god && !does && !p.carried && !lies && !f ? Math.max(0, 1 - Math.hypot(this.god.x - s.x, this.god.z - s.z) / 9) : 0; if (near > 0 && Math.abs(p.trust) > 0.15) { if (p.trust > 0) at.position.y += Math.abs(Math.sin(this.time * 7 + p.id)) * 0.5 * near; else { at.scale.y *= 1 - 0.35 * Math.min(1, near * 2); at.rotation.x = 0.45 * near; at.position.x += Math.sin(this.time * 40 + p.id) * 0.03; } at.updateMatrix(); }
      if (!f) s.fly = s.spin = null; const weak = 1 - p.strength, lit = this.glows.find(g => g.id === p.id), glow = lit ? Math.sin(lit.age / 1.6 * Math.PI) : 0;
      this.clothes.put(p.id, at.matrix); if (this.voices.has(p.id) && plumed < 4) { this.plumes.setMatrixAt(plumed, at.matrix); this.plumes.setColorAt(plumed++, c.set('#fff3d6')); } this.top(p.tribe, heads, at.matrix, HAIR[(p.id * 3) % 4]); this.bands.setMatrixAt(n, at.matrix); this.bands.setColorAt(n, c.set(this.uses[p.tribe])); this.skins.setMatrixAt(n, does?.move === 0 ? NONE : at.matrix); if (does?.move === 0) { this.raised.setMatrixAt(up, at.matrix); this.raised.setColorAt(up++, c.set(SKINS[p.id % 4])); } this.furs.setMatrixAt(n, at.matrix); this.veil.setMatrixAt(n, at.matrix); this.veil.setColorAt(n, c.set(TRIBES[p.tribe])); this.skins.setColorAt(n, c.set(SKINS[p.id % 4]).lerp(v2('#b9b2a4'), weak * 0.7)); this.furs.setColorAt(n++, c.set(TRIBES[p.tribe]).lerp(v2('#8d877c'), weak * 0.6).lerp(v2(lit?.good ? '#fff0a8' : '#14203a'), glow * 0.85));
      if (p.id === this.chosen) { this.ring.visible = this.ghost.visible = true; this.ghost.matrix.copy(at.matrix); this.ghost.matrixWorldNeedsUpdate = true; this.ring.position.set(s.x, look.footing(s.x, s.z) + 0.1, s.z); }
      const thing = this.things.get(p.id); if (afloat && thing) this.held.add(thing, s.x, y - 0.75, s.z, s.turn, Math.sin(this.time * 1.3 + p.id) * 0.06, 9); else if (thing && !p.carried && !f) { const out = lies || d === 5 || d === 2 ? 0 : 0.75, low = lies || d === 5 || d === 2 ? 0 : busy ? 0.7 : 0.55; this.held.add(thing, s.x + Math.sin(s.turn) * out, y + low, s.z + Math.cos(s.turn) * out, s.turn - Math.PI / 2, busy && d === 3 ? beat * 0.8 : 0); }
    }
    this.clothes.end();
    // The dead lie where they died for a while, and then the ground takes them.
    this.fallen = this.fallen.filter(f => (f.age += dt) < LIES);
    for (const f of this.fallen) { if (n >= MOST) break; at.position.set(f.x, Math.max(0, look.footing(f.x, f.z)) + 0.25 - Math.max(0, f.age - LIES + 2) * 0.4, f.z); at.rotation.set(-Math.PI / 2, f.turn, 0, 'YXZ'); at.scale.setScalar(f.size); at.updateMatrix(); this.top(f.tribe, heads, at.matrix, HAIR[(f.id * 3) % 4]); for (const m of [this.skins, this.furs, this.bands]) m.setMatrixAt(n, at.matrix); this.bands.setColorAt(n, c.set(this.uses[f.tribe])); this.skins.setColorAt(n, c.set('#b9b2a4')); this.furs.setColorAt(n, c.set(TRIBES[f.tribe]).lerp(v2('#8d877c'), 0.55)); at.scale.setScalar(0); at.updateMatrix(); this.veil.setMatrixAt(n++, at.matrix); }
    this.plumes.count = plumed; if (plumed) this.plumes.instanceMatrix.needsUpdate = this.plumes.instanceColor.needsUpdate = true; this.raised.count = up; this.raised.instanceMatrix.needsUpdate = this.raised.instanceColor.needsUpdate = true; this.skins.count = this.furs.count = this.bands.count = this.veil.count = n; this.hair.forEach((m, t) => m.count = heads[t]); for (const m of [this.skins, this.furs, this.bands, this.veil, ...this.hair]) m.instanceMatrix.needsUpdate = m.instanceColor.needsUpdate = true; this.held.finish();
  }
  top(people, heads, matrix, colour) { const tribe = people % 4, m = this.hair[tribe]; m.setMatrixAt(heads[tribe], matrix); m.setColorAt(heads[tribe]++, c.set(colour)); }

  /** Puts somebody where the simulator says their body is, eased, with their feet on the ground they fall to. */
  hang(s, f, size) { s.fly ??= new T.Vector3(...f.at); s.fly.lerp(v.set(...f.at), 0.5); s.x = s.fly.x; s.z = s.fly.z; q.set(...f.turn); (s.spin ??= q.clone()).slerp(q, 0.4); at.quaternion.copy(s.spin); at.position.set(0, -0.85 * size, 0).applyQuaternion(s.spin).add(s.fly); at.updateMatrix(); }

  /** Turn two towards each other. */
  faces(a, b) { const p = this.places.get(a), q = this.places.get(b); if (!p || !q) return; p.turn = Math.atan2(q.x - p.x, q.z - p.z); q.turn = p.turn + Math.PI; }
  /** The moves of a rite, in the order of `rites.js`. Everybody in it keeps the same time. */
  dance(s, move, size) {
    const t = this.time * 5, beat = Math.abs(Math.sin(t)), y = at.position.y; at.rotation.set(0, s.turn, 0);
    if (move === 0) at.position.y = y + beat * 0.12 * size; else if (move === 1) at.rotation.x = 0.55 + 0.55 * Math.sin(t * 0.6); else if (move === 2) at.position.y = y + beat * 0.3 * size; else if (move === 3) at.rotation.y = s.turn + t; else if (move === 4) at.rotation.z = Math.sin(t * 0.7) * 0.32; else if (move === 5) at.scale.y *= 0.62 + 0.08 * Math.sin(t * 0.5); else { at.rotation.x = 0.95 + 0.25 * Math.sin(t); at.scale.y *= 0.85; }
  }

  /** The person nearest to a point on the screen, or null. */
  pick(x, y, near) {
    let best = null, least = near;
    for (const p of this.all) { if (p.carried) continue; const s = this.places.get(p.id); v.set(s.x, this.look.footing(s.x, s.z) + LARGE * 0.8, s.z).project(this.look.cam); const d = Math.hypot((v.x + 1) / 2 * innerWidth - x, (1 - v.y) / 2 * innerHeight - y); if (d < least && v.z < 1) { least = d; best = p.id; } }
    return best;
  }
  /** Lights somebody up for a moment, warm or dark. */
  touch(id, good) { this.glows = this.glows.filter(g => g.id !== id); this.glows.push({ id, good, age: 0 }); }
  /** The top of somebody's head. */
  head(id) { const s = this.places.get(id); if (!s) return null; const f = this.flung.get(id); return f ? [f.at[0], f.at[1] + 1.6, f.at[2]] : [s.x + Math.sin(s.turn) * (s.lean ?? 0), Math.max(0, this.look.footing(s.x, s.z)) + LARGE * 1.75 - (s.lean ?? 0) * 0.25, s.z + Math.cos(s.turn) * (s.lean ?? 0)]; }
}
const other = new T.Color(), v2 = colour => other.set(colour);
