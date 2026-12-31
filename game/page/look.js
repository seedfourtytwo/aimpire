// Draws a world. It reads places and shapes and never decides anything.
import * as T from 'three';
import { ConvexGeometry } from 'three/addons/geometries/ConvexGeometry.js';

const SKY = '#f2c58f', FAR = '#7fa7a0', MOST = 300, DUST = 220;
const hill = [new T.Color('#5f7a45'), new T.Color('#a48a4c'), new T.Color('#c9a765')];

export class Look {
  constructor(canvas) {
    this.r = new T.WebGLRenderer({ canvas, antialias: true });
    this.r.setPixelRatio(Math.min(devicePixelRatio, 2));
    this.r.shadowMap.enabled = true;
    this.r.toneMapping = T.ACESFilmicToneMapping;
    this.r.toneMappingExposure = 1.05;
    this.scene = new T.Scene();
    this.scene.fog = new T.Fog(FAR, 70, 190);
    this.cam = new T.PerspectiveCamera(38, 1, 0.5, 400);
    this.turn = 0.6; this.tilt = 0.62; this.away = 50;
    this.stones = []; this.now = this.before = new Float32Array(0); this.fall = []; this.puffs = [];
    this.light(); this.sky(); this.mist(); this.marks();
  }

  light() {
    this.scene.add(new T.HemisphereLight('#ffe9c9', '#4d6a62', 1.5));
    const sun = new T.DirectionalLight('#ffd9a0', 3.4);
    sun.position.set(-30, 26, -18); sun.castShadow = true; sun.shadow.mapSize.set(2048, 2048);
    Object.assign(sun.shadow.camera, { left: -36, right: 36, top: 36, bottom: -36, near: 1, far: 100 });
    sun.shadow.normalBias = 0.05;
    this.scene.add(sun);
  }

  /** A low sun in a warm sky that sinks into mist. */
  sky() {
    const dome = new T.Mesh(new T.SphereGeometry(200, 32, 16), new T.ShaderMaterial({
      side: T.BackSide, depthWrite: false, fog: false,
      uniforms: { low: { value: new T.Color(FAR) }, mid: { value: new T.Color(SKY) }, high: { value: new T.Color('#5b8f9c') }, sun: { value: new T.Vector3(-30, 9, -18).normalize() } },
      vertexShader: 'varying vec3 d; void main(){ d = normalize(position); gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.); }',
      fragmentShader: 'uniform vec3 low, mid, high, sun; varying vec3 d; void main(){ float h = d.y; vec3 c = mix(low, mid, smoothstep(-.06, .12, h)); c = mix(c, high, smoothstep(.12, .75, h)); float s = max(dot(normalize(d), sun), 0.); c += vec3(1., .8, .5) * (smoothstep(.9985, .9992, s) * .8 + pow(s, 60.) * .35); gl_FragColor = vec4(c, 1.); #include <colorspace_fragment>\n }'.replace(' #include', '\n#include'),
    }));
    this.scene.add(dome);
  }

  /** The land stands in a sea of mist. */
  mist() {
    const m = new T.Mesh(new T.CircleGeometry(190, 48).rotateX(-Math.PI / 2), new T.MeshBasicMaterial({ color: FAR }));
    m.position.y = -6; this.scene.add(m);
  }

  marks() {
    this.ring = new T.Mesh(new T.RingGeometry(0.8, 0.95, 40).rotateX(-Math.PI / 2), new T.MeshBasicMaterial({ color: '#fff6dc', transparent: true, opacity: 0.85, depthTest: false }));
    this.ring.visible = false; this.ring.renderOrder = 2; this.scene.add(this.ring);
    this.dust = new T.InstancedMesh(new T.IcosahedronGeometry(1, 0), new T.MeshStandardMaterial({ color: '#d9bd85', transparent: true, opacity: 0.5, flatShading: true }), DUST);
    this.dust.count = 0; this.dust.frustumCulled = false; this.scene.add(this.dust); this.at = new T.Object3D();
  }

  /** Draw another world from here on. */
  show({ side, heights }) {
    for (const s of this.stones) { this.scene.remove(s); s.geometry.dispose(); s.material.dispose(); }
    this.stones = []; this.now = this.before = new Float32Array(0); this.fall = []; this.puffs = [];
    if (this.ground) { this.scene.remove(this.ground); this.ground.traverse(o => { o.geometry?.dispose(); o.material?.dispose(); }); }
    this.side = side; this.heights = heights; this.half = (side - 1) / 2; this.ground = new T.Group();
    const g = new T.PlaneGeometry(side - 1, side - 1, side - 1, side - 1).rotateX(-Math.PI / 2), p = g.attributes.position;
    for (let i = 0; i < p.count; i++) p.setY(i, heights[i]);
    g.computeVertexNormals();
    const n = g.attributes.normal, colour = new Float32Array(p.count * 3), c = new T.Color();
    for (let i = 0; i < p.count; i++) {
      const steep = 1 - n.getY(i), tall = heights[i] / 4;
      c.copy(hill[0]).lerp(hill[1], T.MathUtils.clamp(0.3 + tall * 0.5 + steep * 3, 0, 1)).lerp(hill[2], T.MathUtils.clamp(tall - 0.3, 0, 1)).offsetHSL(0, 0, (Math.random() - 0.5) * 0.05).toArray(colour, i * 3);
    }
    g.setAttribute('color', new T.BufferAttribute(colour, 3));
    const top = this.top = new T.Mesh(g, new T.MeshStandardMaterial({ vertexColors: true, roughness: 1 }));
    top.receiveShadow = top.castShadow = true; this.ground.add(top, this.cliff()); this.scene.add(this.ground);
  }

  /** The cut sides of the land, going down into the mist. */
  cliff() {
    const { side, half, heights } = this, v = [], edge = [];
    for (let i = 0; i < side - 1; i++) edge.push([i, 0, i + 1, 0], [side - 1, i, side - 1, i + 1], [side - 1 - i, side - 1, side - 2 - i, side - 1], [0, side - 1 - i, 0, side - 2 - i]);
    for (const [a, b, c, d] of edge) { const p = [a - half, heights[b * side + a], b - half], q = [c - half, heights[d * side + c], d - half], P = [p[0], -9, p[2]], Q = [q[0], -9, q[2]]; v.push(...p, ...q, ...P, ...q, ...Q, ...P); }
    const g = new T.BufferGeometry(); g.setAttribute('position', new T.Float32BufferAttribute(v, 3)); g.computeVertexNormals();
    return new T.Mesh(g, new T.MeshStandardMaterial({ color: '#8a6a45', roughness: 1, flatShading: true, side: T.DoubleSide }));
  }

  height(x, z) {
    const { side, half, heights } = this, k = v => T.MathUtils.clamp(v + half, 0, side - 1.001), gx = k(x), gz = k(z), i = gx | 0, j = gz | 0, u = gx - i, v = gz - j, h = (a, b) => heights[b * side + a];
    return (h(i, j) * (1 - u) + h(i + 1, j) * u) * (1 - v) + (h(i, j + 1) * (1 - u) + h(i + 1, j + 1) * u) * v;
  }

  addStone({ shade, corners }) {
    const points = []; for (let i = 0; i < corners.length; i += 3) points.push(new T.Vector3(corners[i], corners[i + 1], corners[i + 2]));
    const m = new T.Mesh(new ConvexGeometry(points), new T.MeshStandardMaterial({ color: new T.Color().setHSL(0.55 + shade * 0.08, 0.08 + shade * 0.06, 0.36 + shade * 0.26), roughness: 0.9, flatShading: true }));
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

  puff(x, z, force, wide) {
    const n = Math.round(6 + force * 14);
    for (let i = 0; i < n && this.puffs.length < DUST; i++) { const a = i / n * 6.283 + Math.random(), v = (1 + Math.random() * 2) * (0.5 + force); this.puffs.push({ x: x + Math.cos(a) * wide * 0.7, y: this.height(x, z) + 0.15, z: z + Math.sin(a) * wide * 0.7, vx: Math.cos(a) * v, vy: 0.6 + Math.random() * 1.6 * force, vz: Math.sin(a) * v, age: 0, size: 0.1 + Math.random() * 0.2 * (0.6 + force) }); }
  }

  /** What is under the pointer: a stone, or null. `near` widens it for fingers, in pixels. */
  pick(x, y, near) {
    const hit = this.ray(x, y).intersectObjects([this.top, ...this.stones], false)[0];
    if (hit?.object.userData.thing !== undefined) return hit.object.userData.thing;
    let best = null, least = near; const v = new T.Vector3();
    for (const s of this.stones) { v.copy(s.position).project(this.cam); const d = Math.hypot((v.x + 1) / 2 * innerWidth - x, (1 - v.y) / 2 * innerHeight - y); if (d < least && v.z < 1) { least = d; best = s.userData.thing; } }
    return best;
  }

  ray(x, y) { const r = this.caster ??= new T.Raycaster(); r.setFromCamera(new T.Vector2(x / innerWidth * 2 - 1, 1 - y / innerHeight * 2), this.cam); return r; }

  /** The spot under the pointer at a given height, or null when looking at the sky. */
  spot(x, y, height) { return this.ray(x, y).ray.intersectPlane(new T.Plane(new T.Vector3(0, 1, 0), -height), new T.Vector3()); }

  /** `part`: how far we are between the last two steps, 0 to 1. */
  draw(part, dt, held) {
    const { now, before } = this, a = new T.Quaternion(), b = new T.Quaternion();
    this.stones.forEach((s, i) => {
      const o = i * 7; if (now.length < o + 7) return;
      s.position.set(...[0, 1, 2].map(k => before[o + k] + (now[o + k] - before[o + k]) * part));
      a.fromArray(before, o + 3); b.fromArray(now, o + 3); s.quaternion.slerpQuaternions(a, b, part);
      s.material.emissive.setHex(i === held ? 0x4a3a1c : 0);
    });
    this.ring.visible = held !== null && !!this.stones[held];
    if (this.ring.visible) { const p = this.stones[held].position; this.ring.position.set(p.x, this.height(p.x, p.z) + 0.08, p.z); this.ring.scale.setScalar(this.stones[held].geometry.boundingSphere.radius); }
    this.puffs = this.puffs.filter(p => (p.age += dt) < 1.1);
    this.puffs.forEach((p, i) => { p.x += p.vx * dt; p.y += p.vy * dt; p.z += p.vz * dt; const slow = 1 - 2.4 * dt; p.vx *= slow; p.vy *= slow; p.vz *= slow; this.at.position.set(p.x, p.y, p.z); this.at.scale.setScalar(p.size * (1 + p.age * 1.5) * (1 - p.age / 1.1)); this.at.updateMatrix(); this.dust.setMatrixAt(i, this.at.matrix); });
    this.dust.count = this.puffs.length; this.dust.instanceMatrix.needsUpdate = true;
    const w = innerWidth, h = innerHeight; if (this.w !== w || this.h !== h) { this.r.setSize(this.w = w, this.h = h, false); this.cam.aspect = w / h; this.cam.updateProjectionMatrix(); }
    const away = this.away * (w < h ? 1.75 : 1), flat = Math.cos(this.tilt) * away;
    this.cam.position.set(Math.sin(this.turn) * flat, Math.sin(this.tilt) * away + 1, Math.cos(this.turn) * flat); this.cam.lookAt(0, 0.5, 0);
    this.r.render(this.scene, this.cam);
  }

  swing(dx, dy) { this.turn -= dx * 0.006; this.tilt = T.MathUtils.clamp(this.tilt + dy * 0.005, 0.22, 1.35); }
  zoom(by) { this.away = T.MathUtils.clamp(this.away * by, 14, 70); }
}
