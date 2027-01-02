// Draws a world. It reads places and shapes and never decides anything.
import * as T from 'three';
import { ConvexGeometry } from 'three/addons/geometries/ConvexGeometry.js';
import { Country } from './country.js';
import { Standards } from './standards.js';
import { Animals } from './animals.js';
import { Folk } from './folk.js';
import { Marks } from './marks.js';
import { Blaze } from './blaze.js';
import { Heaven } from './heaven.js';
import { Gifts } from './gifts.js';
import { Stars } from './stars.js';
import { Ties } from './ties.js';
import { Works } from './works.js';
import { Upheaval } from './upheaval.js';
import { Middens } from './middens.js';
import { Cairns } from './cairns.js';
import { Pantry } from './pantry.js';
import { Easy } from './easy.js';

const SKY = '#bfe6ee', FAR = '#c9eaef', DUST = 220;

export class Look {
  constructor(canvas) {
    this.r = new T.WebGLRenderer({ canvas, antialias: true });
    this.r.shadowMap.enabled = true;
    this.r.toneMapping = T.ACESFilmicToneMapping;
    this.r.toneMappingExposure = 1.12;
    this.scene = new T.Scene();
    this.scene.fog = new T.Fog(FAR, 110, 330);
    this.cam = new T.PerspectiveCamera(38, 1, 0.5, 900);
    this.turn = 0.35; this.tilt = innerWidth < innerHeight ? 0.98 : 0.8; this.away = 40; this.focus = new T.Vector3(0, 2, 0);
    this.stones = []; this.now = this.before = new Float32Array(0); this.fall = []; this.puffs = [];
    this.light(); this.sky(); this.dusty(); this.country = new Country(this.scene, this); this.animals = new Animals(this.scene, this); this.folk = new Folk(this.scene, this); this.marks = new Marks(this.scene, this); this.middens = new Middens(this.scene, this); this.cairns = new Cairns(this.scene, this); this.standards = new Standards(this.scene, this); this.ties = new Ties(this.scene, this); this.pantry = new Pantry(this.scene, this); this.blaze = new Blaze(this.scene, this); this.heaven = new Heaven(this.scene, this); this.works = new Works(this.scene, this); this.gifts = new Gifts(this.scene, this); this.stars = new Stars(this.scene, this); this.upheaval = new Upheaval(this.scene, this); this.day = this.goal = { hour: 0.2, light: 1 }; this.aim = this.focus.clone();
  }

  light() {
    this.scene.add(this.glow = new T.HemisphereLight('#e8f5ff', '#8a7a50', 1.5));
    const sun = this.sun = new T.DirectionalLight('#fff0d0', 3);
    sun.position.set(-50, 66, 30); sun.castShadow = true; sun.shadow.mapSize.set(2048, 2048); this.easy = new Easy(this.r, sun);
    Object.assign(sun.shadow.camera, { left: -48, right: 48, top: 48, bottom: -48, near: 1, far: 170 });
    sun.shadow.normalBias = 0.12;
    this.scene.add(sun);
  }

  /** A clear day over the sea. */
  sky() {
    const dome = this.dome = new T.Mesh(new T.SphereGeometry(600, 32, 16), new T.ShaderMaterial({
      side: T.BackSide, depthWrite: false, fog: false,
      uniforms: { low: { value: new T.Color(FAR) }, mid: { value: new T.Color(SKY) }, high: { value: new T.Color('#6fbfe6') }, up: { value: 1 }, sun: { value: new T.Vector3(-50, 66, 30).normalize() } },
      vertexShader: 'varying vec3 d; void main(){ d = normalize(position); gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.); }',
      fragmentShader: 'uniform vec3 low, mid, high, sun; uniform float up; varying vec3 d; void main(){ float h = d.y; vec3 c = mix(low, mid, smoothstep(-.06, .12, h)); c = mix(c, high, smoothstep(.12, .75, h)); float s = max(dot(normalize(d), sun), 0.); c += mix(vec3(.25, .3, .4), vec3(1., .8, .5), up) * (smoothstep(.9985, .9992, s) * .8 + pow(s, 60.) * .35); gl_FragColor = vec4(c, 1.); #include <colorspace_fragment>\n }'.replace(' #include', '\n#include'),
    }));
    this.scene.add(dome);
  }

  dusty() {
    this.ring = new T.Mesh(new T.RingGeometry(0.8, 0.95, 40).rotateX(-Math.PI / 2), new T.MeshBasicMaterial({ color: '#fff6dc', transparent: true, opacity: 0.85, depthTest: false }));
    this.ring.visible = false; this.ring.renderOrder = 2; this.scene.add(this.ring);
    this.dust = new T.InstancedMesh(new T.IcosahedronGeometry(1, 0), new T.MeshStandardMaterial({ color: '#e6d3a5', transparent: true, opacity: 0.5, flatShading: true }), DUST);
    this.dust.count = 0; this.dust.frustumCulled = false; this.scene.add(this.dust); this.at = new T.Object3D();
  }

  /** Draw another world from here on. */
  show(land, cover, sky) {
    for (const s of this.stones) { this.scene.remove(s); s.geometry.dispose(); s.material.dispose(); }
    this.stones = []; this.now = this.before = new Float32Array(0); this.fall = []; this.puffs = [];
    this.folk.clear(); this.animals.clear(); this.marks.clear(); this.blaze.clear(); this.heaven.clear(); this.works.clear(); this.gifts.clear(); this.stars.clear(); this.ties.clear(); this.upheaval.clear(); this.middens.clear(); this.cairns.clear(); this.pantry.clear(); this.standards.clear(); this.heights = null; this.shape(land); this.country.show(cover, sky, true);
  }

  /** The ground itself: first of all, and again when weather, lava or a slide moved it. */
  shape({ side, gap, heights }, quiet = false) { const old = this.heights; Object.assign(this, { side, gap, heights, half: (side - 1) / 2 * gap }); this.country.shape(); if (old && !quiet) this.upheaval.slide(old, this); this.formed = (this.formed ?? 0) + 1; }

  height(x, z) {
    const { side, gap, half, heights } = this, k = v => T.MathUtils.clamp((v + half) / gap, 0, side - 1.001), gx = k(x), gz = k(z), i = gx | 0, j = gz | 0, u = gx - i, v = gz - j, h = (a, b) => heights[b * side + a];
    return (h(i, j) * (1 - u) + h(i + 1, j) * u) * (1 - v) + (h(i, j + 1) * (1 - u) + h(i + 1, j + 1) * u) * v;
  }

  /** Where somebody stands: the ground, or the ice where the frozen sea carries. 0.12 is `CARRIES` in weather/seldom.rs. */
  footing(x, z) { const y = this.height(x, z), { side, gap, half } = this, k = v => T.MathUtils.clamp(Math.round((v + half) / gap), 0, side - 1); return y < 0.1 && (this.country.goal?.ice?.[k(z) * side + k(x)] ?? 0) > 0.12 ? 0.1 : y; }

  addStone({ shade, corners }) {
    const points = []; for (let i = 0; i < corners.length; i += 3) points.push(new T.Vector3(corners[i], corners[i + 1], corners[i + 2]));
    const m = new T.Mesh(new ConvexGeometry(points), new T.MeshStandardMaterial({ color: new T.Color().setHSL(0.08 + shade * 0.04, 0.05 + shade * 0.04, 0.46 + shade * 0.16), roughness: 0.9, flatShading: true }));
    m.castShadow = m.receiveShadow = true; m.userData.thing = this.stones.length; m.geometry.computeBoundingSphere(); this.stones.push(m); this.scene.add(m);
  }

  /** New places after a step. A sudden stop raises dust. */
  move(poses) {
    this.before = this.now.length === poses.length ? this.now : poses; this.now = poses;
    for (let i = 0; i < this.stones.length; i++) {
      const down = (poses[i * 7 + 1] - this.before[i * 7 + 1]) * 60, was = this.fall[i] ?? 0; this.fall[i] = down;
      if (was < -4 && down - was > 3) this.puff(poses[i * 7], poses[i * 7 + 2], Math.min(1, -was / 14), this.stones[i].geometry.boundingSphere.radius);
    }
  }

  /** Something hit the ground. `force` from 0 to 1. */
  thud(x, z, force) { if (this.height(x, z) < 0) this.heard?.('splash', force); else this.heard?.('thud', force); this.shake = Math.max(this.shake ?? 0, force * Math.min(1, 14 / Math.hypot(this.cam.position.x - x, this.cam.position.z - z))); }

  /** The ground moves under your hand: a shiver, some dust and a low sound. */
  rumble(x, z) { this.shake = Math.max(this.shake ?? 0, 0.12); if (this.height(x, z) > 0) this.dusts(x, z, 0.25, 3.5, 4); this.heard?.('rumble', 1); }

  puff(x, z, force, wide) {
    this.thud(x, z, force); this.dusts(x, z, force, wide, Math.round(6 + force * 14));
  }
  dusts(x, z, force, wide, n) {
    for (let i = 0; i < n && this.puffs.length < DUST; i++) { const a = i / n * 6.283 + Math.random(), v = (1 + Math.random() * 2) * (0.5 + force); this.puffs.push({ x: x + Math.cos(a) * wide * 0.7, y: this.height(x, z) + 0.15, z: z + Math.sin(a) * wide * 0.7, vx: Math.cos(a) * v, vy: 0.6 + Math.random() * 1.6 * force, vz: Math.sin(a) * v, age: 0, size: 0.1 + Math.random() * 0.2 * (0.6 + force) }); }
  }

  /** What is under the pointer: a stone, or null. `near` widens it for fingers, in pixels. */
  pick(x, y, near) {
    const hit = this.ray(x, y).intersectObjects([this.country.top, ...this.stones], false)[0];
    if (hit?.object.userData.thing !== undefined) return hit.object.userData.thing;
    let best = null, least = near; const v = new T.Vector3();
    for (const s of this.stones) { v.copy(s.position).project(this.cam); const d = Math.hypot((v.x + 1) / 2 * innerWidth - x, (1 - v.y) / 2 * innerHeight - y); if (d < least && v.z < 1) { least = d; best = s.userData.thing; } }
    return best;
  }

  ray(x, y) { const r = this.caster ??= new T.Raycaster(); r.setFromCamera(new T.Vector2(x / innerWidth * 2 - 1, 1 - y / innerHeight * 2), this.cam); return r; }

  /** The spot under the pointer at a given height, or null when looking at the sky. */
  spot(x, y, height) { return this.ray(x, y).ray.intersectPlane(new T.Plane(new T.Vector3(0, 1, 0), -height), new T.Vector3()); }

  /** The small fires and the time of day, from now on. */
  burn(fires, day) { this.blaze.show(fires); this.goal = day; }

  /** Sun and moon go round. While days fly by the light holds still, or it would flicker. */
  pass(dt) {
    const { day, goal, sun } = this, ease = 1 - Math.exp(-dt * 1.5), turn = this.still ? 0.2 - day.hour : ((goal.hour - day.hour + 1.5) % 1) - 0.5;
    this.day = { hour: (day.hour + turn * ease + 1) % 1, light: 0 }; this.bright = (this.bright ?? 1) + ((this.still ? 1 : goal.light) - (this.bright ?? 1)) * ease; this.shade = (this.shade ?? 0) + ((this.dark ?? 0) - (this.shade ?? 0)) * ease; this.day.light = this.bright * (1 - 0.96 * this.shade);
    // The sun is up for two thirds of the round, the moon for the rest. Neither sinks so low that shadows run across the land.
    const { hour, light } = this.day, up = (hour + 0.09) % 1, way = up < 0.66 ? up / 0.66 : (up - 0.66) / 0.34, a = Math.PI * (0.12 + 0.76 * way);
    sun.position.set(-Math.cos(a) * 72, 26 + Math.sin(a) * 40, -40); this.dome.material.uniforms.sun.value.copy(sun.position).setY(sun.position.y - 18).normalize(); this.dome.material.uniforms.up.value = light;
    // Shadows reach over the home land. Over the far shore they go along, in big steps so that they don't crawl.
    const k = Math.max(Math.abs(this.aim.x), Math.abs(this.aim.z)) > 34 ? 16 : Infinity, [x, z] = [this.aim.x, this.aim.z].map(v => k === Infinity ? 0 : Math.round(v / k) * k); sun.target.position.set(x, 0, z); sun.position.x += x; sun.position.z += z; sun.target.updateMatrixWorld();
  }

  /** `part`: how far we are between the last two steps, 0 to 1. */
  draw(part, dt, held) {
    const { now, before } = this, a = new T.Quaternion(), b = new T.Quaternion();
    this.stones.forEach((s, i) => {
      const o = i * 7; if (now.length < o + 7) return;
      s.position.set(...[0, 1, 2].map(k => before[o + k] + (now[o + k] - before[o + k]) * part));
      a.fromArray(before, o + 3); b.fromArray(now, o + 3); s.quaternion.slerpQuaternions(a, b, part);
      s.material.emissive.setHex(i === held ? 0x3a2c10 : 0);
    });
    this.ring.visible = held !== null && !!this.stones[held];
    if (this.ring.visible) { const p = this.stones[held].position; this.ring.position.set(p.x, this.height(p.x, p.z) + 0.08, p.z); this.ring.scale.setScalar(this.stones[held].geometry.boundingSphere.radius); }
    this.puffs = this.puffs.filter(p => (p.age += dt) < 1.1);
    this.puffs.forEach((p, i) => { p.x += p.vx * dt; p.y += p.vy * dt; p.z += p.vz * dt; const slow = 1 - 2.4 * dt; p.vx *= slow; p.vy *= slow; p.vz *= slow; this.at.position.set(p.x, p.y, p.z); this.at.scale.setScalar(p.size * (1 + p.age * 1.5) * (1 - p.age / 1.1)); this.at.updateMatrix(); this.dust.setMatrixAt(i, this.at.matrix); });
    this.dust.count = this.puffs.length; this.dust.instanceMatrix.needsUpdate = true;
    this.pass(dt); this.country.draw(dt); this.heaven.draw(dt); this.blaze.draw(dt, this.day.light, [this.country.air?.windX ?? 0, this.country.air?.windZ ?? 0]); this.animals.draw(dt); this.folk.draw(dt); this.marks.draw(); this.upheaval.draw(dt); this.stars.draw(dt); this.ties.draw(dt);
    // Look at the one you chose, or at the whole land.
    const one = this.folk.places.get(this.folk.chosen), ease = 1 - Math.exp(-dt * 4); this.aim.lerp(one ? this.focus.set(one.x, this.height(one.x, one.z) + 1, one.z) : this.focus, ease);
    if (this.over) { this.tilt += (this.over - this.tilt) * ease; if (Math.abs(this.over - this.tilt) < 0.01) this.over = null; }
    if (this.closer) { this.away += (this.closer - this.away) * ease; if (Math.abs(this.closer - this.away) < 0.3) this.closer = null; }
    const w = innerWidth, h = innerHeight; if (this.w !== w || this.h !== h) { this.r.setSize(this.w = w, this.h = h, false); this.cam.aspect = w / h; this.cam.updateProjectionMatrix(); }
    const away = this.away * (w < h ? 1.6 : 1), flat = Math.cos(this.tilt) * away;
    this.cam.position.set(this.aim.x + Math.sin(this.turn) * flat, this.aim.y - 1.5 + Math.sin(this.tilt) * away, this.aim.z + Math.cos(this.turn) * flat); this.cam.position.y = Math.max(this.cam.position.y, this.height(this.cam.position.x, this.cam.position.z) + 2.5); this.cam.lookAt(this.aim);
    // On a tall screen the card covers the lower half, so what you look at moves up.
    const up = w < h ? (this.folk.chosen === null ? 0.06 : 0.2) : this.folk.chosen === null ? 0 : 0.1; this.raised = (this.raised ?? up) + (up - (this.raised ?? up)) * ease; this.cam.setViewOffset(w, h, 0, this.raised * h, w, h);
    if (this.shake > 0.02) { this.shake *= Math.exp(-dt * 7); this.cam.position.y += Math.sin(performance.now() * 0.06) * this.shake * 0.5; } else this.shake = 0;
    this.country.eye.value.set(this.aim.x, this.aim.z, T.MathUtils.clamp(26 - this.away * 0.35, 0.01, 18));
    this.easy.pass(dt); this.r.render(this.scene, this.cam);
  }

  /** Where something the news tells of is to be seen now: [x, z], or null if it is everywhere or over. */
  place(what) {
    const { country, side, gap, half } = this, list = { flood: 'pool', wildfire: 'fire', lava: 'lava' }[what]; if (what === 'slide') return this.upheaval.slid; if (what === 'star') { const s = this.stars.spot; return s ? [s.x, s.z] : null; } if (!list || !country.goal) return null;
    let best = -1, most = 0.05; country.goal[list].forEach((v, i) => { if (this.heights[i] > 0 && v > most) { most = v; best = i; } });
    return best < 0 ? null : [best % side * gap - half, Math.floor(best / side) * gap - half];
  }
  /** Fly to a spot. */
  goTo(x, z, away = Math.min(this.away, 34)) { this.focus.set(x, Math.max(0, this.height(x, z)) + 1, z); this.closer = away; }
  /** Drag the land along with one finger or the mouse, in pixels. */
  pan(dx, dy) { const k = this.away * (innerWidth < innerHeight ? 1.6 : 1) * 0.69 / innerHeight, c = Math.cos(this.turn), s = Math.sin(this.turn), a = -dx * k, b = -dy * k / Math.sin(this.tilt), r = this.half * 0.85; this.focus.x += a * c + b * s; this.focus.z += b * c - a * s; this.focus.x = T.MathUtils.clamp(this.focus.x, -r, r); this.focus.z = T.MathUtils.clamp(this.focus.z, -r, r); this.focus.y += (Math.max(0, this.height(this.focus.x, this.focus.z)) + 1 - this.focus.y) * 0.2; this.aim.copy(this.focus); }
  /** Where a place in the world is on the screen, in pixels, or null behind the eye. */
  onScreen(x, y, z) { const v = this.v ??= new T.Vector3(); v.set(x, y, z).project(this.cam); return v.z > 1 ? null : [(v.x + 1) / 2 * innerWidth, (1 - v.y) / 2 * innerHeight]; }
  /** The ground under a point on the screen, or null. */
  ground(x, y) { const hit = this.ray(x, y).intersectObject(this.country.top, false)[0]; if (hit && hit.point.y > 0) return hit.point; return this.spot(x, y, 0) ?? null; }
  swing(dx, dy) { this.over = null; this.turn -= dx * 0.006; this.tilt = T.MathUtils.clamp(this.tilt + dy * 0.005, 0.22, 1.35); }
  zoom(by) { this.closer = null; this.away = T.MathUtils.clamp(this.away * by, 12, 95); }
}
