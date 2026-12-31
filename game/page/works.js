// Draws what people left standing: things to lie under, to climb on, to catch fish with. It decides nothing.
import { Things } from './things.js';

const MOST = 1600, STAKES = 6, CELL = 0.17; // as large as the people in folk.js

export class Works {
  constructor(scene, look) { this.look = look; this.key = ''; this.all = []; this.things = new Things(scene, MOST, CELL); }
  clear() { this.key = ''; this.all = []; this.things.start(); this.things.finish(); }

  /** Standing things: { id, x, z, doing, thing }. Built anew only when one came, went or lost a piece. */
  show(all, homes) {
    const key = all.map(s => `${s.id}:${s.thing?.cells.reduce((n, c, i) => c ? (n * 31 + i) % 9973 : n, 7)}`).join() + this.look.formed; if (key === this.key) return; this.key = key; this.all = all; this.things.start();
    for (const s of all) {
      if (!s.thing) continue; const y = this.look.height(s.x, s.z), near = homes.reduce((a, h) => Math.hypot(h[0] - s.x, h[1] - s.z) < Math.hypot(a[0] - s.x, a[1] - s.z) ? h : a, homes[0] ?? [0, 0]);
      // Its open side looks towards the home it belongs to.
      this.things.add(s.thing, s.x, Math.max(y, -0.3) - 0.03, s.z, Math.atan2(near[0] - s.x, near[1] - s.z), 0, s.doing === 1 ? STAKES : 1.4);
    }
    this.things.finish();
  }
}
