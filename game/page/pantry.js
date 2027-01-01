// Food that people put by: the thing that is to keep it, and as much food on top as there is. It browns as it gets old. It decides nothing.
import * as T from 'three';
import { Things } from './things.js';

const MOST = 400, SHOWN = 40, CELL = 0.17, OLD = 20; // bits of food, spots drawn at once (the fullest), metres of one cell, days until it looks as old as it gets
const at = new T.Object3D(), c = new T.Color(), FRESH = new T.Color('#d9803f'), STALE = new T.Color('#6b5138');

export class Pantry {
  constructor(scene, look) {
    this.look = look; this.key = ''; this.all = []; this.things = new Things(scene, MOST, CELL);
    this.food = new T.InstancedMesh(new T.IcosahedronGeometry(0.2, 0), new T.MeshStandardMaterial({ roughness: 0.9, flatShading: true }), MOST); this.food.count = 0; this.food.frustumCulled = false; this.food.castShadow = true; this.food.setColorAt(0, c.set('#fff')); scene.add(this.food);
  }
  clear() { this.key = ''; this.all = []; this.food.count = 0; this.things.start(); this.things.finish(); }

  /** Stores as the simulator lists them: { id, x, z, food, age, work, maker }. `keeps` gives the thing. Built anew only when something changed. */
  show(stores, keeps) {
    // One pile for each spot, with the fullest store's thing and maker, and the age of the oldest.
    const spots = new Map(); for (const s of stores.filter(s => s.food > 0.3).sort((a, b) => b.food - a.food)) { const k = `${s.x}|${s.z}`, had = spots.get(k); if (had) { had.food += s.food; had.many++; had.age = Math.max(had.age, s.age); } else spots.set(k, { ...s, many: 1 }); }
    this.all = [...spots.values()].sort((a, b) => b.food - a.food).slice(0, SHOWN);
    const key = this.all.map(s => `${s.id}|${Math.ceil(s.food)}|${Math.floor(s.age / 2)}`).join() + this.look.formed; if (key === this.key) return; this.key = key; this.things.start(); let n = 0;
    for (const s of this.all) {
      const y = Math.max(0, this.look.height(s.x, s.z)), turn = s.id * 2.4, thing = keeps(s.id); if (thing) this.things.add(thing, s.x, y, s.z, turn, 0, 2.4); c.copy(FRESH).lerp(STALE, Math.min(1, s.age / OLD));
      for (let i = 0; i < Math.min(16, Math.ceil(s.food)) && n < MOST; i++) { const a = i * 2.4 + turn, r = 0.16 * Math.sqrt(i); at.position.set(s.x + Math.cos(a) * r + Math.sin(turn) * 0.55, y + 0.16 + (i < 4 ? 0.12 : 0), s.z + Math.sin(a) * r + Math.cos(turn) * 0.55); at.rotation.set(i, i * 2, 0); at.updateMatrix(); this.food.setMatrixAt(n, at.matrix); this.food.setColorAt(n++, c); }
    }
    this.things.finish(); this.food.count = n; this.food.instanceMatrix.needsUpdate = this.food.instanceColor.needsUpdate = true;
  }
  /** The store nearest to a place on the land, if one is there. */
  near(p) { const far = s => Math.hypot(s.x - p.x, s.z - p.z); return this.all.filter(s => far(s) < 1.1).sort((a, b) => far(a) - far(b))[0]; }
}
