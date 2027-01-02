// What peoples do to each other, drawn on the land between their homes: dots that wander from whoever gives to whoever gets.
// Gold for a gift, red for what is taken, pale for what is shown where nothing more goes on, and crossed sticks where they drive each other off. The simulator counts it all.
import * as T from 'three';
import { LATELY, flows } from './flows.js';

const DOTS = 320, APART = 1.3, PAIRS = 12, HIGH = 2.2, SPEED = 3.2; // most dots, metres between two dots of a stream at its strongest, most crossed sticks, metres, metres a second
const at = new T.Object3D(), c = new T.Color();

export class Ties {
  constructor(scene, look) {
    this.look = look; this.time = 0; this.clear();
    this.dots = new T.InstancedMesh(new T.IcosahedronGeometry(1, 1), new T.MeshBasicMaterial({ toneMapped: false }), DOTS); this.dots.setColorAt(0, c.set('#fff'));
    this.sticks = new T.InstancedMesh(new T.CylinderGeometry(0.09, 0.13, 2.6, 6), new T.MeshStandardMaterial({ color: '#7a2c22', roughness: 0.8 }), PAIRS * 2);
    for (const m of [this.dots, this.sticks]) { m.count = 0; m.frustumCulled = false; scene.add(m); }
  }
  clear() { this.lines = []; this.fights = []; this.homes = []; this.spots = []; if (this.dots) this.dots.count = this.sticks.count = 0; }

  /** `homes` where each people lives, `peoples` those still alive. */
  show(homes, peoples, between) { Object.assign(this, flows(peoples, between)); this.homes = homes; }

  /** The two peoples whose dots or crossed sticks are under a finger at this place on the screen, or nothing. */
  at(x, y) {
    const near = this.spots.map(s => { const p = this.look.onScreen(...s.at); return p && { two: s.two, far: Math.hypot(p[0] - x, p[1] - y) }; }).filter(s => s && s.far < 28).sort((a, b) => a.far - b.far)[0]; return near?.two ?? null;
  }

  draw(dt) {
    this.time += dt; this.spots = []; let n = 0; const ground = (x, z) => Math.max(0, this.look.height(x, z)), big = Math.max(1, this.look.away / 34), side = { '#ffcf4d': 0.7, '#d8342a': -0.7, '#e8f4ff': 0 };
    for (const l of this.lines) {
      const [ax, az] = this.homes[l.from], [bx, bz] = this.homes[l.to], far = Math.hypot(bx - ax, bz - az); if (far < 3) continue; const many = Math.max(3, Math.round(far / APART * (0.35 + 0.65 * l.many / LATELY))), px = -(bz - az) / far, pz = (bx - ax) / far, off = side[l.colour] * (l.from < l.to ? 1 : -1);
      for (let i = 0; i < many && n < DOTS; i++) { const k = (this.time * SPEED / far + i / many) % 1, x = ax + (bx - ax) * k + px * off, z = az + (bz - az) * k + pz * off; at.position.set(x, ground(x, z) + 0.6 + Math.sin(k * Math.PI) * HIGH, z); at.rotation.set(0, 0, 0); at.scale.setScalar(l.size * big * Math.min(1, Math.sin(k * Math.PI) * 4)); at.updateMatrix(); this.dots.setMatrixAt(n, at.matrix); this.spots.push({ at: at.position.toArray(), two: [l.from, l.to] }); this.dots.setColorAt(n++, c.set(l.colour)); }
    }
    this.dots.count = n; this.dots.instanceMatrix.needsUpdate = true; if (this.dots.instanceColor) this.dots.instanceColor.needsUpdate = true;
    let s = 0; for (const f of this.fights.slice(0, PAIRS)) { const x = (this.homes[f.a][0] + this.homes[f.b][0]) / 2, z = (this.homes[f.a][1] + this.homes[f.b][1]) / 2; this.spots.push({ at: [x, ground(x, z) + 1, z], two: [f.a, f.b] }); for (const lean of [-0.7, 0.7]) { at.position.set(x, ground(x, z) + 1, z); at.rotation.set(0, 0.6, lean); at.scale.setScalar(big * Math.min(1.25, 0.75 + f.much * 0.06)); at.updateMatrix(); this.sticks.setMatrixAt(s++, at.matrix); } }
    this.sticks.count = s; this.sticks.instanceMatrix.needsUpdate = true;
  }
}
