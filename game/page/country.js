// Draws the living land: ground, sea, streams, woods, snow, fire, clouds and rain. It eases from one day to the next and decides nothing.
import * as T from 'three';
import { Ice } from './ice.js';
import { Waters } from './waters.js';
import { chart } from './trails.js';
import { Blooms } from './blooms.js';
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js';

const FINE = 2, TREES = 3, FLAMES = 240, SMOKE = 260, DROPS = 900, CLOUDS = 26, { clamp, lerp, smoothstep } = T.MathUtils;
const C = Object.fromEntries(Object.entries({ grass: '#8fbf55', pale: '#b9ab80', lush: '#6fae48', garden: '#4f9433', fed: '#84d650', brick: '#b4623c', dry: '#d6c070', soil: '#b08c5c', sand: '#ecdcae', bed: '#79c4bd', snow: '#f4f6f4', ash: '#3a3633', mud: '#6b5a3d', leaf: '#5fae48', pine: '#2f8a4a', gold: '#e2a63e', bare: '#7a6248', bush: '#7f9a3f', orchard: '#a3c940', ripe: '#e2562f', blossom: '#ffd3e2' }).map(([k, v]) => [k, new T.Color(v)]));
C.snow.setRGB(1.1, 1.18, 1.28); // brighter and bluer than paint, or the sun turns it to sand
const MOON = new T.Color('#9dbbff'), NIGHT = new T.Color('#8fb0e8');
const BEDS = ['#a3a19a', '#dcd8c8', '#8aa48a', '#b07352'].map(c => new T.Color(c)); // granite, chalk, green ore, rust
const EASED = ['pool', 'damp', 'snow', 'plant', 'dead', 'ash', 'fire', 'lava', 'flow', 'worn', 'rich', 'baked', 'fresh', 'tall', 'bush', 'needle', 'leaf', 'fruit'];
const SORTS = ['bush', 'needle', 'leaf', 'fruit'];
/** The same number for the same place every time, 0 to 1. */
const chance = (i, k) => { const s = Math.sin(i * 127.1 + k * 311.7) * 43758.5453; return s - Math.floor(s); };

export class Country {
  constructor(scene, look) {
    this.scene = scene; this.look = look; this.time = 0; this.idle = true; this.at = new T.Object3D(); this.c = new T.Color(); this.c2 = new T.Color(); this.smoke = []; this.flash = 0;
    this.waters = new Waters(); this.ice = new Ice(scene); this.blooms = new Blooms(scene); this.sea = new T.Mesh(new T.CircleGeometry(560, 64).rotateX(-Math.PI / 2), this.waters.sea());
    const deep = new T.Mesh(new T.CircleGeometry(560, 48).rotateX(-Math.PI / 2), new T.MeshBasicMaterial({ color: '#2f8ea6' })); deep.position.y = -7; scene.add(this.sea, deep);
    const paint = (g, colour) => { const c = new T.Color(colour), a = new Float32Array(g.attributes.position.count * 3); for (let i = 0; i < a.length; i += 3) c.toArray(a, i); g.setAttribute('color', new T.BufferAttribute(a, 3)); return g.index ? g.toNonIndexed() : g; };
    const tree = mergeGeometries([paint(new T.CylinderGeometry(0.09, 0.13, 0.7, 5).translate(0, 0.35, 0), '#8a7a66'), paint(new T.ConeGeometry(0.72, 1.3, 6).translate(0, 1.2, 0), '#e8e8e8'), paint(new T.ConeGeometry(0.5, 1.1, 6).translate(0, 1.95, 0), '#ffffff')]);
    const round = mergeGeometries([paint(new T.CylinderGeometry(0.1, 0.15, 1, 5).translate(0, 0.5, 0), '#8a6a4a'), paint(new T.IcosahedronGeometry(0.85, 1).scale(1, 0.92, 1).translate(0, 1.65, 0), '#ffffff')]);
    this.rounds = this.many(round, new T.MeshStandardMaterial({ vertexColors: true, roughness: 1, flatShading: true }), 48 * 48 * TREES); this.rounds.castShadow = true;
    this.trees = this.many(tree, new T.MeshStandardMaterial({ vertexColors: true, roughness: 1, flatShading: true }), 48 * 48 * TREES); this.trees.castShadow = true;
    const lump = (r, x, y, z) => paint(new T.IcosahedronGeometry(r, 0).translate(x, y, z), '#ffffff'), solid = () => new T.MeshStandardMaterial({ vertexColors: true, roughness: 1, flatShading: true });
    this.bushes = this.many(mergeGeometries([lump(0.42, 0, 0.26, 0), lump(0.32, 0.42, 0.18, 0.12), lump(0.3, -0.3, 0.17, 0.3)]), solid(), 48 * 48 * TREES); this.bushes.castShadow = true;
    this.fruits = this.many(mergeGeometries([[0.62, 1.5, 0.5], [-0.66, 1.75, 0.38], [0.1, 1.3, -0.8], [0.3, 2.3, 0.35], [-0.35, 2.15, -0.5], [0.75, 1.9, -0.25], [-0.2, 1.45, 0.83]].map(([x, y, z]) => lump(0.2, x, y, z))), solid(), 48 * 48 * TREES);
    for (const m of [this.trees, this.rounds, this.bushes, this.fruits]) this.low(m);
    this.flames = this.many(new T.ConeGeometry(0.45, 1.6, 5).translate(0, 0.7, 0), new T.MeshBasicMaterial({ color: '#ff9a3c', transparent: true, opacity: 0.9, toneMapped: false }), FLAMES);
    this.puffs = this.many(new T.IcosahedronGeometry(1, 0), new T.MeshStandardMaterial({ color: '#4c4743', transparent: true, opacity: 0.42, roughness: 1, flatShading: true, depthWrite: false }), SMOKE);
    this.clouds = this.many(new T.IcosahedronGeometry(1, 2), new T.MeshStandardMaterial({ color: '#ffffff', emissive: '#8f979c', transparent: true, opacity: 0.72, roughness: 1, depthWrite: false }), CLOUDS * 3);
    const g = new T.BufferGeometry(); g.setAttribute('position', new T.BufferAttribute(new Float32Array(DROPS * 6), 3)); this.drops = Array.from({ length: DROPS }, () => [Math.random() * 84 - 42, Math.random() * 30, Math.random() * 84 - 42]);
    this.rain = new T.LineSegments(g, new T.LineBasicMaterial({ color: '#e2efee', transparent: true, opacity: 0.45 })); this.rain.frustumCulled = false; scene.add(this.rain);
  }

  /** Trees near what you look at are drawn low, so nobody is lost behind them. */
  low(m) {
    const eye = this.eye ??= { value: new T.Vector3(0, 0, 14) }, bend = s => { s.uniforms.eye = eye; s.vertexShader = s.vertexShader.replace('#include <common>', '#include <common>\nuniform vec3 eye;').replace('#include <begin_vertex>', '#include <begin_vertex>\ntransformed *= mix(.5, 1., smoothstep(eye.z * .45, eye.z, distance(instanceMatrix[3].xz, eye.xy)));'); };
    m.material.onBeforeCompile = bend; m.customDepthMaterial = new T.MeshDepthMaterial({ depthPacking: T.RGBADepthPacking }); m.customDepthMaterial.onBeforeCompile = bend;
  }

  many(geometry, material, most) { const m = new T.InstancedMesh(geometry, material, most); m.count = 0; m.frustumCulled = false; m.setColorAt(0, new T.Color('#fff')); this.scene.add(m); return m; }

  /** Build the ground and the water on it anew. */
  shape() {
    const { side, half, look } = { side: this.look.side, half: this.look.half, look: this.look }, n = (side - 1) * FINE;
    if (!this.top) {
      const g = new T.PlaneGeometry(half * 2, half * 2, n, n).rotateX(-Math.PI / 2), w = g.clone();
      g.setAttribute('color', new T.BufferAttribute(new Float32Array(g.attributes.position.count * 3), 3));
      this.top = new T.Mesh(g, this.waters.ground()); this.top.receiveShadow = this.top.castShadow = true;
      this.water = new T.Mesh(w, this.waters.pool()); this.water.receiveShadow = true; this.water.frustumCulled = false;
      this.scene.add(this.top, this.water);
    }
    const p = this.top.geometry.attributes.position; for (let i = 0; i < p.count; i++) p.setY(i, look.height(p.getX(i), p.getZ(i)));
    p.needsUpdate = true; this.top.geometry.computeVertexNormals(); this.top.geometry.computeBoundingSphere(); this.idle = false;
  }

  /** What lies on the land and hangs over it from now on. */
  show(cover, sky, atOnce = false) {
    this.goal = cover; if (atOnce || !this.now) { this.now = Object.fromEntries(EASED.map(k => [k, cover[k].slice()])); this.smoke = []; this.air = { ...sky }; }
    if (sky.bolt >= 0 && !atOnce) this.flash = 1; if (sky.shake > 0 && !atOnce) this.look.upheaval.quake(sky.shake);
    this.sky = sky; this.idle = false;
  }

  cell(x, z) { const { side, gap, half } = this.look, k = v => clamp(Math.round((v + half) / gap), 0, side - 1); return k(z) * side + k(x); }
  /** A value between cells. */
  between(list, x, z) { const { side, gap, half } = this.look, k = v => clamp((v + half) / gap, 0, side - 1.001), gx = k(x), gz = k(z), i = gx | 0, j = gz | 0, u = gx - i, v = gz - j, o = j * side + i; return (list[o] * (1 - u) + list[o + 1] * u) * (1 - v) + (list[o + side] * (1 - u) + list[o + side + 1] * u) * v; }

  paint() {
    const { now, look, c, top, water } = this, p = top.geometry.attributes.position, n = top.geometry.attributes.normal, colour = top.geometry.attributes.color, wp = water.geometry.attributes.position; this.waters.chart(look, now); chart(this.waters.shared.feet, this.goal.trails);
    const at = (k, x, z) => this.between(now[k] ?? this.goal[k], x, z);
    // The mean of four places around, so that an edge runs softly over the land instead of along the cells.
    const soft = (k, x, z) => (at(k, x - 0.9, z - 0.9) + at(k, x + 0.9, z - 0.9) + at(k, x - 0.9, z + 0.9) + at(k, x + 0.9, z + 0.9)) / 4;
    const cold = clamp((12 - this.air.heat) / 9, 0, 1); // the grass fades before the snow comes and after it has gone
    for (let i = 0; i < p.count; i++) {
      const x = p.getX(i), y = p.getY(i), z = p.getZ(i), steep = 1 - n.getY(i), plant = at('plant', x, z), damp = at('damp', x, z), grain = chance(i, 1) - 0.5;
      if (y < 0.25) c.copy(C.sand).lerp(C.bed, clamp(-y / 3, 0, 1));
      else {
        c.copy(C.soil).lerp(BEDS[this.goal.bed[this.cell(x, z)]], clamp(steep * 2.6 + (y - 5.5) * 0.25, 0, 1));
        c.lerp(this.c2.copy(C.dry).lerp(C.grass, clamp(damp * 2.4 - at('sandy', x, z) * 0.7, 0, 1)).lerp(C.lush, clamp(plant - 0.4, 0, 0.6)), clamp(plant * 2.4, 0, 1)).lerp(C.sand, clamp(1 - y / 0.7, 0, 1));
        c.lerp(C.garden, clamp(at('rich', x, z) * 0.9, 0, 0.75) * clamp(plant * 3, 0.25, 1)).lerp(C.fed, clamp(at('fresh', x, z) * 1.0, 0, 0.85)).lerp(C.brick, clamp(at('baked', x, z) * 1.1, 0, 0.85));
        c.lerp(C.pale, cold * 0.75 * clamp(plant * 3, 0, 1));
        c.lerp(C.ash, clamp(soft('ash', x + Math.sin(z * 1.7) * 0.5, z + Math.sin(x * 1.9) * 0.5) * 0.75, 0, 0.8));
      }
      c.offsetHSL(0, 0, grain * 0.045);
      const lava = at('lava', x, z); if (lava > 0.03) { c.lerp(this.c2.setRGB(1.0, 0.25 * lava, 0.03), clamp(lava * 1.6, 0, 1)); if (lava > 0.5) c.multiplyScalar(1 + lava * 2); }
      colour.setXYZ(i, c.r, c.g, c.b);
      wp.setY(i, this.between(this.waters.level, x, z) + 0.03);
    }
    colour.needsUpdate = wp.needsUpdate = true; this.plant();
    this.blooms.show(now, look, this.air.heat, chance);
    this.ice.show(this.goal.ice, look, (x, z) => look.height(x, z), (x, z) => this.between(this.waters.level, x, z));
  }

  /** Trees and bushes stand where plants are thick, of the sorts the ground has there. Each has its own spot and comes up at its own time. */
  plant() {
    const { now, look, at, trees, rounds, bushes, fruits, c } = this, { side, gap, half } = look, spring = this.air.spring, count = new Map([trees, rounds, bushes, fruits].map(m => [m, 0])), put = (m, colour) => { const n = count.get(m); m.setMatrixAt(n, at.matrix); m.setColorAt(n, colour); count.set(m, n + 1); }; this.burning = [];
    for (let i = 0; i < side * side; i++) {
      const high = look.heights[i], x0 = (i % side) * gap - half, z0 = Math.floor(i / side) * gap - half; if (high < 0.35) continue;
      if (now.fire[i] > 0.05) this.burning.push([x0, high, z0, now.fire[i]]);
      for (let t = 0; t < TREES; t++) {
        const need = 0.3 + chance(i, t + 3) * 0.6, grown = clamp((now.plant[i] - need) * 3.2, 0, 1); if (grown < 0.06) continue;
        const x = x0 + (chance(i, t + 7) - 0.5) * gap, z = z0 + (chance(i, t + 11) - 0.5) * gap, y = look.height(x, z); if (y < 0.3) continue;
        let left = chance(i, t + 53), n = 0; while (n < 3 && left >= now[SORTS[n]][i]) left -= now[SORTS[n++]][i];
        const sort = SORTS[n], s = grown * (0.75 + chance(i, t + 17) * 0.6) * (sort === 'bush' ? 1 : 0.4 + 0.7 * now.tall[i]); at.position.set(x, y - 0.05, z); at.rotation.set(0, chance(i, t + 19) * 6.3, 0); at.scale.set(s, s * (0.85 + chance(i, t + 23) * 0.4), s); at.updateMatrix();
        const cold = clamp((12 - this.air.heat) / 9, 0, 1), dry = clamp(1 - now.damp[i] * 3, 0, 1);
        c.copy({ bush: C.bush, needle: C.pine, leaf: C.leaf, fruit: C.orchard }[sort]).lerp(C.blossom, sort === 'fruit' && spring ? 0.55 : 0).lerp(C.gold, clamp(dry * 0.7 + cold * chance(i, t + 29) * 0.9, 0, 0.9) * (sort === 'needle' ? 0.25 : 1)).offsetHSL((chance(i, t + 31) - 0.5) * 0.04, 0, (chance(i, t + 37) - 0.5) * 0.08).lerp(C.snow, clamp(now.snow[i] * 7, 0, 0.8)).lerp(C.ash, clamp(now.fire[i], 0, 0.8));
        put(sort === 'needle' ? trees : sort === 'bush' ? bushes : rounds, c); if (sort === 'fruit' && (spring || cold < 0.5)) put(fruits, spring ? C.blossom : C.ripe);
      }
    }
    for (const [m, n] of count) { m.count = n; m.instanceMatrix.needsUpdate = m.instanceColor.needsUpdate = true; }
  }

  ease(dt) {
    let far = 0;
    // Water rises and falls slowly enough to be seen doing it.
    for (const key of EASED) { const k = 1 - Math.exp(-dt * (key === 'pool' ? 1 : 3.5)); const a = this.now[key], b = this.goal[key]; for (let i = 0; i < a.length; i++) { const d = b[i] - a[i]; if (d) { a[i] = Math.abs(d) < 0.002 ? b[i] : a[i] + d * k; far = Math.max(far, Math.abs(d)); } } }
    return far;
  }

  draw(dt) {
    if (!this.now) return; this.time += dt; this.waters.shared.time.value = this.time; this.since = (this.since ?? 1) + dt;
    for (const k of ['heat', 'cloud', 'rain', 'windX', 'windZ']) this.air[k] = lerp(this.air[k], this.sky[k], 1 - Math.exp(-dt * 2.5));
    if (!this.idle && this.since > 0.05) { this.idle = this.ease(this.since) < 0.002; this.since = 0; this.paint(); }
    this.weather(dt); this.fires(dt);
  }

  weather(dt) {
    const { air, look, at, clouds, time } = this, grey = clamp((air.cloud - 0.25) * 1.3, 0, 1); this.flash = Math.max(0, this.flash - dt * 2.2);
    // By night a moon: blue and dim, but light enough to see everybody.
    const day = look.day.light, dusk = 4 * day * (1 - day);
    look.sun.color.copy(MOON).lerp(this.c.set('#fff0d0'), day).lerp(this.c.set('#ff9a5c'), dusk * 0.5); look.sun.intensity = lerp(1.6 - grey * 0.6, 3 - grey * 1.7, day); look.glow.color.copy(NIGHT).lerp(this.c.set('#e8f5ff'), day); look.glow.intensity = lerp(1.35, 1.5 + grey * 0.25, day) + this.flash * 5;
    const u = look.dome.material.uniforms; u.mid.value.set('#bfe6ee').lerp(this.c.set('#c3ccd0'), grey * 0.85); u.low.value.set('#c9eaef'); u.high.value.set('#6fbfe6').lerp(this.c.set('#93a5ad'), grey * 0.8);
    u.mid.value.lerp(this.c.set('#f0a878'), dusk * 0.5); for (const [k, dark] of [['low', '#3b5c7c'], ['mid', '#2b476b'], ['high', '#142644']]) u[k].value.lerp(this.c.set(dark), 1 - day); look.scene.fog.color.copy(u.low.value);
    this.drift = [(this.drift?.[0] ?? 0) + (0.3 + air.windX * 1.6) * dt, (this.drift?.[1] ?? 0) + air.windZ * 1.6 * dt];
    const wrap = (v, r) => ((v + r) % (2 * r) + 2 * r) % (2 * r) - r; let n = 0; clouds.material.color.set('#ffffff').lerp(this.c.set('#a3adb2'), grey * 0.8).lerp(this.c.set('#5d6f8c'), 1 - day); clouds.material.emissive.set('#8f979c').multiplyScalar(0.15 + 0.85 * day);
    for (let i = 0; i < CLOUDS; i++) { const s = clamp((air.cloud * 1.25 - i / CLOUDS) * 4, 0, 1); if (s <= 0.02) continue; const x = wrap(chance(i, 41) * 130 + this.drift[0], 65), z = wrap(chance(i, 43) * 130 + this.drift[1], 65), y = 27 + chance(i, 47) * 6, edge = s * clamp((65 - Math.max(Math.abs(x), Math.abs(z))) / 12, 0, 1) * this.clear(x, z);
      for (let b = 0; b < 3; b++) { const r = (1.8 + chance(i, b + 51) * 2.4) * edge; at.position.set(x + (b - 1) * 2.6, y + chance(i, b + 57) * 0.9, z + (chance(i, b + 61) - 0.5) * 3); at.rotation.set(0, i + b, 0); at.scale.set(r * 1.4, r * 0.62, r); at.updateMatrix(); clouds.setMatrixAt(n++, at.matrix); } }
    clouds.count = n; clouds.instanceMatrix.needsUpdate = true;
    const count = Math.round(clamp(air.rain * 6, 0, 1) * DROPS), snow = air.heat < 1, p = this.rain.geometry.attributes.position, down = snow ? 4 : 30, long = snow ? 0.16 : 0.9;
    for (let i = 0; i < count; i++) { const d = this.drops[i]; d[1] -= down * dt; if (d[1] < 0) d[1] += 28; const sway = snow ? Math.sin(time * 2 + i) * 0.4 : 0, tx = air.windX * (snow ? 0.1 : 0.12), tz = air.windZ * (snow ? 0.1 : 0.12); p.setXYZ(i * 2, d[0] + sway, d[1], d[2]); p.setXYZ(i * 2 + 1, d[0] + sway - tx + (snow ? 0.1 : 0), d[1] + long, d[2] - tz); }
    this.rain.geometry.setDrawRange(0, count * 2); this.rain.visible = count > 0; this.rain.material.opacity = snow ? 0.85 : 0.42; p.needsUpdate = true;
    this.sea.position.y = Math.sin(time * 0.7) * 0.05;
  }

  /** 0 for a cloud that would hang between your eye and what you look at, 1 far from there. */
  clear(x, z) { const { cam, aim } = this.look, ax = aim.x - cam.position.x, az = aim.z - cam.position.z, t = clamp(((x - cam.position.x) * ax + (z - cam.position.z) * az) / (ax * ax + az * az + 0.01), 0, 1); return clamp((Math.hypot(cam.position.x + ax * t - x, cam.position.z + az * t - z) - 13) / 10, 0, 1); }

  fires(dt) {
    const { at, flames, puffs, time, air } = this; let n = 0;
    for (const [x, y, z, hot] of this.burning ?? []) for (let b = 0; b < 3 && n < FLAMES; b++) { const s = hot * (0.7 + 0.35 * Math.sin(time * 11 + x * 3 + b * 2.1)) * 1.2; at.position.set(x + (chance(x * 31 + z, b) - 0.5) * 1.6, y, z + (chance(z * 17 + x, b + 5) - 0.5) * 1.6); at.rotation.set(air.windZ * 0.15, time + b, -air.windX * 0.15); at.scale.set(s, s * (1 + 0.3 * Math.sin(time * 17 + b + z)), s); at.updateMatrix(); flames.setMatrixAt(n++, at.matrix); }
    flames.count = n; flames.instanceMatrix.needsUpdate = true;
    for (const [x, y, z] of this.burning ?? []) if (this.smoke.length < SMOKE && Math.random() < dt * 2.5) this.smoke.push({ x, y: y + 1.4, z, age: 0, size: 0.5 + Math.random() * 0.6 });
    this.smoke = this.smoke.filter(s => (s.age += dt) < 4);
    this.smoke.forEach((s, i) => { s.x += air.windX * 1.5 * dt; s.z += air.windZ * 1.5 * dt; s.y += 2.2 * dt; at.position.set(s.x, s.y, s.z); at.rotation.set(0, i, 0); at.scale.setScalar(s.size * (0.6 + s.age * 0.7) * clamp((4 - s.age) / 1.5, 0, 1)); at.updateMatrix(); puffs.setMatrixAt(i, at.matrix); });
    puffs.count = this.smoke.length; puffs.instanceMatrix.needsUpdate = true;
  }
}
