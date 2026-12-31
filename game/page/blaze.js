// Draws the small fires: flames, glowing wood, smoke that leans with the wind, and the light they throw. It decides nothing.
import * as T from 'three';

const MOST = 40, TONGUES = 5, STICKS = 5, PUFFS = 150, LAMPS = 2;
const wild = (i, k) => { const s = Math.sin(i * 91.7 + k * 47.3) * 9301.77; return s - Math.floor(s); };

export class Blaze {
  constructor(scene, look) {
    this.look = look; this.all = []; this.smoke = []; this.time = 0; this.at = new T.Object3D(); this.c = new T.Color();
    const many = (g, m, n) => { const x = new T.InstancedMesh(g, m, n); x.count = 0; x.frustumCulled = false; x.setColorAt(0, this.c.set('#fff')); scene.add(x); return x; };
    this.flames = many(new T.ConeGeometry(0.2, 0.9, 5).translate(0, 0.4, 0), new T.MeshBasicMaterial({ transparent: true, opacity: 0.92, toneMapped: false }), MOST * TONGUES);
    this.sticks = many(new T.CylinderGeometry(0.06, 0.08, 0.9, 5).rotateZ(Math.PI / 2 - 0.35).translate(0.28, 0.15, 0), new T.MeshStandardMaterial({ roughness: 1, flatShading: true }), MOST * STICKS);
    this.puffs = many(new T.IcosahedronGeometry(1, 0), new T.MeshStandardMaterial({ color: '#c9c5be', transparent: true, opacity: 0.3, roughness: 1, flatShading: true, depthWrite: false }), PUFFS);
    this.flames.renderOrder = 3;
    // A soft pool of light on the ground for every fire, and real lamps for the two brightest. Always two: another count would build every material anew.
    const g = document.createElement('canvas'); g.width = g.height = 64; const x = g.getContext('2d'), r = x.createRadialGradient(32, 32, 0, 32, 32, 32); r.addColorStop(0, 'rgba(255,170,80,.9)'); r.addColorStop(0.4, 'rgba(255,120,40,.35)'); r.addColorStop(1, 'rgba(255,90,20,0)'); x.fillStyle = r; x.fillRect(0, 0, 64, 64);
    this.pools = many(new T.PlaneGeometry(1, 1).rotateX(-Math.PI / 2), new T.MeshBasicMaterial({ map: new T.CanvasTexture(g), transparent: true, blending: T.AdditiveBlending, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -4, polygonOffsetUnits: -4, fog: false }), MOST);
    this.lamps = Array.from({ length: LAMPS }, () => { const l = new T.PointLight('#ff9a4a', 0, 16, 1.4); scene.add(l); return l; });
  }

  clear() { this.all = []; this.smoke = []; }
  /** Fires: { id, x, z, power, heat, smoke, kg, held }. */
  show(fires) { this.all = fires.slice(0, MOST); }

  /** `light`: how light the day is, 0 to 1. `wind`: along x and z. */
  draw(dt, light, wind) {
    this.time += dt; const { at, c, look, time, flames, sticks, pools } = this; let f = 0, s = 0, p = 0;
    const put = (mesh, n) => { at.updateMatrix(); mesh.setMatrixAt(n, at.matrix); };
    for (const { id, x, z, power, heat, smoke, kg, held } of this.all) {
      const y = look.height(x, z) + (held ? 1.15 : 0), hot = T.MathUtils.clamp((heat - 380) / 400, 0, 1), big = Math.min(1.15, Math.sqrt(power) * 0.65) * (0.4 + 0.6 * hot), tongues = held ? 2 : TONGUES;
      for (let k = 0; k < tongues && big > 0.08; k++) {
        const flick = 0.75 + 0.3 * Math.sin(time * (9 + k * 2.3) + id * 3 + k * 1.9) + 0.12 * Math.sin(time * 23 + k), a = k * 2.4 + id, r = k ? 0.17 * big : 0;
        at.position.set(x + Math.cos(a) * r, y + 0.05, z + Math.sin(a) * r); at.rotation.set(wind[1] * 0.25, time * 0.7 + k, -wind[0] * 0.25); at.scale.set(big * (k ? 0.7 : 1.1), big * flick * (k ? 1 : 1.7), big * (k ? 0.7 : 1.1));
        put(flames, f); flames.setColorAt(f++, c.setHSL(k ? 0.03 + 0.02 * hot : 0.05 + 0.05 * hot, 1, k ? 0.42 : 0.5));
      }
      const wood = held ? 1 : Math.min(STICKS, 1 + Math.ceil(kg / 2));
      for (let k = 0; k < wood; k++) { at.position.set(x, y - (held ? 0.15 : 0), z); at.rotation.set(0, k * 1.26 + id, held ? 1 : 0); at.scale.setScalar(0.65 + 0.12 * Math.min(3, Math.cbrt(kg))); put(sticks, s); sticks.setColorAt(s++, c.setRGB(0.1 + 0.55 * hot * wild(id, k), 0.06 + 0.1 * hot * wild(id, k), 0.05)); }
      const wide = (1.8 + 1.6 * Math.sqrt(power)) * (0.95 + 0.05 * Math.sin(time * 13 + id)); at.position.set(x, look.height(x, z) + 0.12, z); at.rotation.set(0, 0, 0); at.scale.set(wide, 1, wide); put(pools, p); pools.setColorAt(p++, c.setScalar((0.12 + 0.33 * (1 - light)) * Math.min(1, 0.3 + power * 0.3)));
      if (this.smoke.length < PUFFS && Math.random() < dt * Math.min(6, 1.2 + smoke * 5)) this.smoke.push({ x, y: y + 0.5 + big, z, age: 0, size: 0.13 + Math.min(0.3, smoke * 0.12) + Math.random() * 0.1 });
    }
    this.smoke = this.smoke.filter(q => (q.age += dt) < 5);
    this.smoke.forEach((q, i) => { q.x += wind[0] * 1.3 * dt; q.z += wind[1] * 1.3 * dt; q.y += (1.5 - q.age * 0.18) * dt; at.position.set(q.x, q.y, q.z); at.rotation.set(0, i, 0); at.scale.setScalar(q.size * (0.7 + q.age * 0.8) * Math.min(1, (5 - q.age) / 2)); put(this.puffs, i); });
    flames.count = f; sticks.count = s; pools.count = p; this.puffs.count = this.smoke.length;
    for (const m of [flames, sticks, pools, this.puffs]) { m.instanceMatrix.needsUpdate = true; m.instanceColor.needsUpdate = true; }
    const bright = [...this.all].sort((a, b) => b.power - a.power);
    this.lamps.forEach((l, i) => { const b = bright[i]; l.intensity = b ? Math.min(3, Math.sqrt(b.power)) * (1 + 5 * (1 - light)) * (0.92 + 0.08 * Math.sin(time * 17 + i)) : 0; if (b) l.position.set(b.x, look.height(b.x, b.z) + 1.4, b.z); });
  }
}
