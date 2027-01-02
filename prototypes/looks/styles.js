// Graphic directions for C to compare: the same land, drawn in other ways. A trial apart from the game; nothing here decides anything.
import * as T from 'three';

const NOISE = `
float h21(vec2 p){ p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
float vn(vec2 p){ vec2 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f); return mix(mix(h21(i), h21(i + vec2(1, 0)), f.x), mix(h21(i + vec2(0, 1)), h21(i + vec2(1, 1)), f.x), f.y); }
float fbm(vec2 p){ float s = 0., a = .5; for (int i = 0; i < 5; i++) { s += a * vn(p); p = mat2(1.6, 1.2, -1.2, 1.6) * p; a *= .5; } return s; }`;
const HEAD = `precision highp float; varying vec2 uv0; uniform sampler2D tex, deep; uniform vec2 size; uniform float k, time, nearest, farthest; uniform mat4 unproject, toWorld; uniform vec3 eye, aim;
${NOISE}
float raw(vec2 p){ return texture2D(deep, p).x; }
float away(vec2 p){ float z = raw(p) * 2. - 1.; return 2. * nearest * farthest / (farthest + nearest - z * (farthest - nearest)); }
vec3 world(vec2 p){ vec4 v = unproject * vec4(p * 2. - 1., raw(p) * 2. - 1., 1.); return (toWorld * vec4(v.xyz / v.w, 1.)).xyz; }
float lum(vec3 c){ return dot(c, vec3(.299, .587, .114)); }
vec3 see(vec2 p){ return texture2D(tex, p).rgb; }
/* Lines where one thing ends and another begins: a jump in distance, or a crease. */
float edge(vec2 p, float w){ vec2 e = w * k / size; float d = away(p), a = away(p + vec2(e.x, 0.)), b = away(p - vec2(e.x, 0.)), c = away(p + vec2(0., e.y)), f = away(p - vec2(0., e.y)); float jump = (abs(a + b - 2. * d) + abs(c + f - 2. * d)) / d; return jump; }
/* Dark in corners, as in a room with soft light. */
float nook(vec2 p){ float d = away(p), o = 0., r = 1.1 / d * size.y * 1.35; for (int i = 0; i < 16; i++) { float a = float(i) * 2.399 + h21(p * size) * 6.28, l = sqrt((float(i) + .5) / 16.); vec2 q = p + vec2(cos(a), sin(a)) * l * r / size; float s = d - away(q); o += smoothstep(.06, .5, s) * (1. - smoothstep(1.2, 3., s)); } return 1. - o / 16.; }
`;
const PAINT = {
  clay: `void main(){ vec3 c = see(uv0); float ao = nook(uv0); c *= mix(vec3(.55, .42, .48), vec3(1.), pow(ao, 1.35)); c = mix(vec3(lum(c)), c, 1.02); c = pow(c, vec3(.84, .88, .94)); c = mix(c, c * vec3(1.05, 1., .93), .8); float sea = smoothstep(.1, -.15, world(uv0).y); c = mix(c, c * .72 + vec3(.24, .27, .25), sea * .75); gl_FragColor = vec4(c, 1.); }`,
  // A lens close to something small: only a band is sharp.
  lens: `void main(){ float d = away(uv0), f = distance(eye, aim), blur = clamp(abs(d - f) / f * 3.2 - .42, 0., 1.) * 9. * k; vec3 s = vec3(0.); float n = 0.; for (int i = 0; i < 40; i++) { float a = float(i) * 2.399, l = sqrt((float(i) + .5) / 40.); vec2 q = uv0 + vec2(cos(a), sin(a)) * l * blur / size; vec3 t = see(q); float w = .4 + pow(lum(t), 3.) * 2.2; s += t * w; n += w; } vec3 c = s / n; vec2 v = uv0 - .5; c *= 1. - dot(v, v) * .42; gl_FragColor = vec4(c, 1.); }`,
  water: `
vec3 brush(vec2 p, float r){ vec3 best = vec3(0.); float all = 0.; for (int s = 0; s < 8; s++) { float a0 = float(s) * .7854; vec3 m = vec3(0.), q = vec3(0.); float n = 0.; for (int i = 0; i < 9; i++) { float l = sqrt((float(i) + .5) / 9.) * r, a = a0 + (fract(float(i) * .618) - .5) * 1.1; vec3 t = see(p + vec2(cos(a), sin(a)) * l / size); m += t; q += t * t; n += 1.; } m /= n; q = abs(q / n - m * m); float w = 1. / (1. + pow(dot(q, vec3(1.)) * 900., 2.)); best += m * w; all += w; } return best / all; }
void main(){ vec2 px = uv0 * size / k; vec2 wob = (vec2(fbm(px * .035), fbm(px * .035 + 9.)) - .5) * 7. * k / size; vec2 p = uv0 + wob; vec3 w = world(p); float r = 4.6 * k; vec3 c = brush(p, r);
 float rim = clamp((length(dFdx(c)) + length(dFdy(c))) * 2., 0., 1.);
 float grain = fbm(px * .55), pool = fbm(px * .012 + 3.); vec3 paper = vec3(.985, .965, .925) * (.965 + .05 * fbm(px * .9));
 c = mix(vec3(lum(c)), c, 1.22); c = pow(c, vec3(.82)); c = 1. - (1. - c) * (.78 + .38 * pool) * (.86 + .3 * grain); c *= 1. - rim * .55;
 float line = smoothstep(.02, .09, edge(p, 1.1)); c = mix(c, c * vec3(.42, .38, .44), line * .5 * smoothstep(.25, .6, grain));
 float sea = smoothstep(.15, -.1, w.y), far = length(w.xz - aim.xz) + (fbm(w.xz * .11) - .5) * 26.; float bare = sea * smoothstep(20., 46., far); vec2 m = abs(uv0 - .5) * 2.; float side = max(m.x, m.y) + (fbm(px * .03 + 20.) - .5) * .22; bare = max(bare, smoothstep(.86, 1., side));
 if (raw(p) > .9999) bare = max(bare, .72); c = mix(c, vec3(1.), bare * .96) * paper; gl_FragColor = vec4(c, 1.); }`,
  // Earth colours and coal on a cave wall: what people who found only these would have.
  cave: `
vec3 rgb2hsv(vec3 c){ vec4 K = vec4(0., -1. / 3., 2. / 3., -1.); vec4 p = mix(vec4(c.bg, K.wz), vec4(c.gb, K.xy), step(c.b, c.g)); vec4 q = mix(vec4(p.xyw, c.r), vec4(c.r, p.yzx), step(p.x, c.r)); float d = q.x - min(q.w, q.y); return vec3(abs(q.z + (q.w - q.y) / (6. * d + 1e-4)), d / (q.x + 1e-4), q.x); }
vec3 flatten(vec2 p, float r){ vec3 best = vec3(0.); float all = 0.; for (int s = 0; s < 8; s++) { float a0 = float(s) * .7854; vec3 m = vec3(0.), q = vec3(0.); for (int i = 0; i < 7; i++) { float l = sqrt((float(i) + .5) / 7.) * r, a = a0 + (fract(float(i) * .618) - .5) * 1.1; vec3 t = see(p + vec2(cos(a), sin(a)) * l / size); m += t; q += t * t; } m /= 7.; q = abs(q / 7. - m * m); float w = 1. / (1. + pow(dot(q, vec3(1.)) * 900., 2.)); best += m * w; all += w; } return best / all; }
void main(){ vec2 px = uv0 * size / k; vec2 wob = (vec2(fbm(px * .05), fbm(px * .05 + 7.)) - .5) * 6. * k / size; vec2 p = uv0 + wob; vec3 c = flatten(p, 4. * k), h = rgb2hsv(c), w = world(p);
 float rock = fbm(px * .006 + 2.), pit = fbm(px * .12), fine = fbm(px * .5); vec3 wall = mix(vec3(.84, .70, .52), vec3(.95, .85, .69), rock) * (.9 + .16 * pit); wall *= 1. - .16 * smoothstep(.62, .8, fbm(px * .011 + 40.));
 float y = lum(c), rub = .72 + .28 * smoothstep(.3, .55, fine); float land = smoothstep(.02, .2, w.y) * step(raw(p), .9999); vec3 o = wall;
 vec3 yellow = vec3(.84, .60, .24), red = vec3(.68, .17, .08), umber = vec3(.43, .26, .15), coal = vec3(.12, .09, .08), bone = vec3(.98, .94, .84);
 float green = smoothstep(.13, .19, h.x) * smoothstep(.48, .40, h.x) * smoothstep(.25, .42, h.y) * land, lush = green * smoothstep(.62, .42, y);
 o = mix(o, yellow, green * .62 * rub); o = mix(o, umber, lush * .55 * rub); o = mix(o, umber, land * (1. - green) * smoothstep(.56, .30, y) * .8 * rub); o = mix(o, bone, land * smoothstep(.70, .82, y) * (1. - h.y) * .9 * rub);
 float warm = smoothstep(.62, .78, h.y) * (1. - smoothstep(.03, .06, min(h.x, 1. - h.x))); o = mix(o, red, warm * rub); float gold = smoothstep(.62, .8, h.y) * (1. - smoothstep(.02, .045, abs(h.x - .115))) * smoothstep(.6, .78, h.z); o = mix(o, vec3(.97, .68, .12), gold * rub); float blue = smoothstep(.45, .65, h.y) * (1. - smoothstep(.05, .1, abs(h.x - .62))) * land; o = mix(o, red, blue); float plum = (1. - smoothstep(.04, .09, abs(h.x - .74))) * smoothstep(.15, .3, h.y) * land; o = mix(o, mix(umber, red, .35), plum * .8 * rub);
 float e = smoothstep(.014, .05, edge(p, 1.7)); o = mix(o, coal, e * (.62 + .3 * rub) * mix(.5, 1., land));
 float d = length(w.xz) + (fbm(w.xz * .18) - .5) * 9.; float wave = smoothstep(.84, .93, abs(fract(d * .17) * 2. - 1.)) * smoothstep(.40, .55, fbm(w.xz * .5 + 5.)) * (1. - land) * smoothstep(75., 40., length(w.xz - aim.xz)) * step(raw(p), .9999); o = mix(o, umber, wave * .7);
 vec2 v = uv0 - .5; o *= 1. - dot(v, v) * .6; gl_FragColor = vec4(o, 1.); }`,
  // The land goes dark and only minds shine.
  mind: `void main(){ vec3 c = see(uv0), w = world(uv0); float y = lum(c), land = smoothstep(.0, .15, w.y) * step(raw(uv0), .9999); vec3 base = mix(vec3(.022, .045, .095), vec3(.05, .095, .15), land) + y * y * mix(vec3(.02, .06, .11), vec3(.16, .24, .32), land); float line = abs(fract(w.y * 1.25) - .5) * 2., wide = fwidth(w.y * 1.25) * 2.2; float ring = smoothstep(1. - wide, 1., line) * land * (1. - smoothstep(.5, 1.2, wide)); base += ring * vec3(.05, .20, .24) * .7; float e = smoothstep(.02, .1, edge(uv0, 1.)); base += e * vec3(.05, .12, .16) * land; float fade = smoothstep(95., 30., length(w.xz - aim.xz)); if (raw(uv0) > .9999) base = vec3(.014, .026, .06); base *= mix(.45, 1., fade); vec2 v = uv0 - .5; base *= 1. - dot(v, v) * .7; gl_FragColor = vec4(base, 1.); }`,
  jar: `void main(){ vec3 c = see(uv0); vec2 v = uv0 - .5; c = mix(vec3(lum(c)), c, 1.1); c *= 1. - dot(v, v) * .6; gl_FragColor = vec4(c, 1.); }`,
};
const TONE = `precision highp float; varying vec2 uv0; uniform sampler2D tex; uniform float light; void main(){ vec3 x = texture2D(tex, uv0).rgb * light; x = clamp((x * (2.51 * x + .03)) / (x * (2.43 * x + .59) + .14), 0., 1.); x = mix(12.92 * x, 1.055 * pow(x, vec3(1. / 2.4)) - .055, step(.0031308, x)); gl_FragColor = vec4(x, 1.); }`;
const PLAIN = `precision highp float; varying vec2 uv0; uniform sampler2D tex; void main(){ gl_FragColor = vec4(texture2D(tex, uv0).rgb, 1.); }`;
export const STYLES = ['now', 'clay', 'water', 'cave', 'mind', 'jar'];
const JAR = 35;

export class Styles {
  constructor(look) {
    this.look = look; this.name = 'now'; this.cam = new T.OrthographicCamera(-1, 1, 1, -1, 0, 1); this.sheet = new T.Mesh(new T.PlaneGeometry(2, 2)); this.sheet.frustumCulled = false; this.stage = new T.Scene(); this.stage.add(this.sheet); this.cut = { value: 1e9 }; this.over = new T.Scene(); this.extra = new T.Group(); look.scene.add(this.extra);
    this.shared = { tex: { value: null }, deep: { value: null }, size: { value: new T.Vector2() }, k: { value: 1 }, time: { value: 0 }, nearest: { value: 0.5 }, farthest: { value: 900 }, unproject: { value: new T.Matrix4() }, toWorld: { value: new T.Matrix4() }, eye: { value: new T.Vector3() }, aim: { value: new T.Vector3() }, light: { value: 1.0 } };
    const make = f => new T.ShaderMaterial({ uniforms: this.shared, vertexShader: 'varying vec2 uv0; void main(){ uv0 = uv; gl_Position = vec4(position.xy, 0., 1.); }', fragmentShader: f, depthTest: false, depthWrite: false, toneMapped: false });
    this.paints = Object.fromEntries(Object.entries(PAINT).map(([n, f]) => [n, make(HEAD + f)])); this.tone = make(TONE); this.plain = make(PLAIN);
  }
  /** Cut the sea and the ground to a round dish. */
  round() { const { country } = this.look; for (const m of [country.sea, country.top, country.water]) { if (!m || m.userData.cut) continue; m.userData.cut = true; const was = m.material.onBeforeCompile, key = m.material.customProgramCacheKey; m.material.onBeforeCompile = (s, r) => { was(s, r); s.uniforms.cut = this.cut; s.fragmentShader = s.fragmentShader.replace('void main() {', 'uniform float cut;\nvoid main() {\nif (length(at) > cut) discard;'); }; m.material.customProgramCacheKey = () => key() + 'cut'; m.material.needsUpdate = true; } }
  set(name) { this.name = name; const { look } = this; this.round();
    look.scene.traverse(o => { const m = o.material; if (!m?.isMeshStandardMaterial) return; m.userData.flat ??= m.flatShading; const flat = name === 'clay' || name === 'jar' ? false : m.userData.flat; if (m.flatShading !== flat) { m.flatShading = flat; m.needsUpdate = true; } });
    look.country.idle = false; const jar = name === 'jar'; this.cut.value = jar ? JAR : 1e9; look.dome.visible = !jar; look.country.clouds.visible = name === 'now' || name === 'clay'; look.ties.dots.visible = look.ties.sticks.visible = !jar && name !== 'mind'; look.country.hideDeep?.(jar); this.extra.clear(); this.over.clear(); if (jar) this.jar(); look.scene.background = jar ? new T.Color('#171310') : null; Object.assign(look.scene.fog, jar ? { near: 5000, far: 9000 } : { near: 110, far: 330 }); look.scene.traverse(o => { if (o.isSprite) { o.userData.was ??= o.material.opacity; o.material.opacity = name === 'now' || name === 'clay' ? o.userData.was : 0; } }); }
  /** The whole land in a glass vessel on a table. */
  jar() {
    const g = this.extra, R = JAR, wood = new T.MeshStandardMaterial({ color: '#4a2a1a', roughness: 0.42 }), brass = new T.MeshStandardMaterial({ color: '#b98a4a', roughness: 0.4, metalness: 0.35 });
    const wall = new T.Mesh(new T.CylinderGeometry(R, R * 0.97, 7, 96, 1, true).translate(0, -3.4, 0), new T.MeshStandardMaterial({ color: '#2a8fa3', roughness: 0.25, transparent: true, opacity: 0.94, emissive: '#0c3b48' })), bed = new T.Mesh(new T.CylinderGeometry(R * 1.0, R * 1.02, 1.4, 96).translate(0, -7.4, 0), new T.MeshStandardMaterial({ color: '#b39a6c', roughness: 1 }));
    const ring = new T.Mesh(new T.CylinderGeometry(R * 1.07, R * 1.07, 1.6, 96).translate(0, -8.8, 0), brass), base = new T.Mesh(new T.LatheGeometry([[1.1, -9.6], [1.12, -10.2], [1.1, -10.9], [1.13, -12.2], [1.2, -13.4], [1.235, -14.2], [1.24, -14.9]].map(([a, b]) => new T.Vector2(a * R, b)).reverse(), 96), wood), foot = new T.Mesh(new T.CylinderGeometry(R * 1.27, R * 1.27, 1.6, 96).translate(0, -15.2, 0), wood);
    const table = new T.Mesh(new T.CircleGeometry(420, 64).rotateX(-Math.PI / 2).translate(0, -16, 0), new T.ShaderMaterial({ vertexShader: 'varying vec3 p; void main(){ p = position; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.); }', fragmentShader: `varying vec3 p; ${NOISE} void main(){ float d = length(p.xz - vec2(-10., 6.)); vec3 c = mix(vec3(.17, .095, .05), vec3(.25, .145, .075), fbm(vec2(p.x * .012, p.z * .22))); c *= exp(-d * d / 9500.) * 1.25 + .05; float sh = smoothstep(${(R * 1.24).toFixed(1)}, ${(R * 1.75).toFixed(1)}, length(p.xz - vec2(9., 9.))); c *= mix(.3, 1., sh); gl_FragColor = vec4(c, 1.); }` }));
    const glassy = new T.ShaderMaterial({ transparent: true, depthWrite: false, side: T.DoubleSide, vertexShader: 'varying vec3 n, v, p; void main(){ p = position; vec4 m = modelViewMatrix * vec4(position, 1.); n = normalize(normalMatrix * normal); v = normalize(-m.xyz); gl_Position = projectionMatrix * m; }', fragmentShader: `varying vec3 n, v, p; void main(){ vec3 m = normalize(n); if (!gl_FrontFacing) m = -m; float f = pow(1. - abs(dot(m, normalize(v))), 3.2); vec3 q = normalize(p); float win = smoothstep(.02, .05, .2 - abs(q.y - .62)) * smoothstep(.02, .05, .16 - abs(atan(q.x, q.z) + .95)) ; win *= 1. - smoothstep(.0, .012, .012 - abs(atan(q.x, q.z) + .95)); win *= 1. - smoothstep(0., .012, .012 - abs(q.y - .62)); float side = smoothstep(.06, .0, abs(atan(q.x, q.z) - 1.25)) * smoothstep(.05, .3, q.y) * smoothstep(.85, .5, q.y); vec3 c = vec3(.75, .9, .95) * f * .8 + vec3(1., .93, .8) * (win * .34 + side * .22) * (gl_FrontFacing ? 1. : .25); gl_FragColor = vec4(c, clamp(f * .55 + win * .34 + side * .2, 0., 1.)); }` });
    const dome = new T.Mesh(new T.SphereGeometry(R * 1.05, 96, 48, 0, Math.PI * 2, 0, Math.PI / 2).scale(1, 0.98, 1).translate(0, -7.8, 0), glassy); dome.renderOrder = 9; this.outside(); for (const m of [ring, base, foot]) { m.castShadow = false; m.receiveShadow = false; } g.add(wall, bed, ring, base, foot, table, dome);
  }
  /** Nothing of the far shore hangs outside the glass. */
  outside() { const m = new T.Matrix4(), none = new T.Matrix4().makeScale(0, 0, 0); this.look.scene.traverse(o => { if (!o.isInstancedMesh) return; for (let i = 0; i < o.count; i++) { o.getMatrixAt(i, m); if (Math.hypot(m.elements[12], m.elements[14]) > JAR - 1) o.setMatrixAt(i, none); } o.instanceMatrix.needsUpdate = true; }); }
  /** Everybody shines; a thread runs to whom they go by. A sketch: the game knows how many heed somebody, the page picks the nearest. */
  minds(voices) {
    const { look } = this, add = (o, c, a) => new T.MeshBasicMaterial({ color: c, transparent: true, opacity: a, blending: T.AdditiveBlending, depthTest: false, depthWrite: false, toneMapped: false }), box = document.createElement('canvas'); box.width = box.height = 128; const x = box.getContext('2d'), r = x.createRadialGradient(64, 64, 0, 64, 64, 64); r.addColorStop(0, '#fff'); r.addColorStop(0.12, '#fffc'); r.addColorStop(0.35, '#fff3'); r.addColorStop(1, '#fff0'); x.fillStyle = r; x.fillRect(0, 0, 128, 128); const map = this.glowMap ??= new T.CanvasTexture(box);
    const TINT = ['#ff7a55', '#5f9bff', '#ffc24a', '#c48bff', '#8fe06a', '#ff9fc4', '#4fe0d6', '#cfd6e2'], head = p => { const s = look.folk.places.get(p.id) ?? p; return new T.Vector3(s.x, look.footing(s.x, s.z) + 2.6, s.z); }, top = new Map(voices.map(v => [v.who, v.many])); this.wipe();
    for (const p of look.folk.all) { const s = new T.Sprite(new T.SpriteMaterial({ map, color: TINT[p.tribe % 8], blending: T.AdditiveBlending, depthTest: false, depthWrite: false, toneMapped: false })), big = top.has(p.id) ? 6.5 : 2.6 + 2 * Math.min(1, p.age / 100); s.scale.setScalar(big); s.position.copy(head(p)); this.over.add(s); }
    const line = (a, b, tint, w, o) => { const m = a.clone().lerp(b, 0.5); m.y += 1.2 + a.distanceTo(b) * 0.28; this.over.add(new T.Mesh(new T.TubeGeometry(new T.QuadraticBezierCurve3(a, m, b), 24, w, 5), add(0, tint, o))); };
    for (const v of voices) { const me = look.folk.all.find(p => p.id === v.who); if (!me) continue; const a = head(me), near = look.folk.all.filter(p => p.tribe === me.tribe && p.id !== me.id).sort((p, q) => head(p).distanceTo(a) - head(q).distanceTo(a)).slice(0, Math.max(3, v.many)); near.forEach(p => { line(a, head(p), TINT[me.tribe % 8], 0.07, 0.75); line(a, head(p), TINT[me.tribe % 8], 0.2, 0.14); }); }
    for (const p of look.folk.all) { const a = head(p), near = look.folk.all.filter(q => q.id > p.id && q.tribe === p.tribe).sort((u, w) => head(u).distanceTo(a) - head(w).distanceTo(a)).slice(0, 2); near.forEach(q => { if (head(q).distanceTo(a) < 22) line(a, head(q), TINT[p.tribe % 8], 0.035, 0.35); }); }
  }
  wipe() { for (const o of this.over.children) { o.geometry?.type === 'TubeGeometry' && o.geometry.dispose(); o.material.dispose(); } this.over.clear(); }
  render(r, scene, cam) {
    if (this.name === 'mind' && this.voices && !(performance.now() - this.drawn < 250)) { this.drawn = performance.now(); this.minds(this.voices()); }
    if (this.name === 'jar') this.outside();
    if (this.name === 'now') return r.render(scene, cam);
    if (this.name !== 'clay') this.look.country.rain.visible = false; const size = r.getDrawingBufferSize(new T.Vector2()), s = this.shared, W = size.x, H = size.y; if (!this.a || this.a.width !== W || this.a.height !== H) { for (const t of [this.a, this.b, this.c]) t?.dispose(); this.a = new T.WebGLRenderTarget(W, H, { type: T.HalfFloatType, samples: 4, depthTexture: new T.DepthTexture(W, H, T.UnsignedIntType) }); this.b = new T.WebGLRenderTarget(W, H); this.c = new T.WebGLRenderTarget(W, H); }
    const quad = (material, from, to) => { s.tex.value = from; this.sheet.material = material; r.setRenderTarget(to); r.render(this.stage, this.cam); };
    s.size.value.copy(size); s.k.value = r.getPixelRatio(); s.unproject.value.copy(cam.projectionMatrixInverse); s.toWorld.value.copy(cam.matrixWorld); s.eye.value.copy(cam.position); s.aim.value.copy(this.look.aim); s.nearest.value = cam.near; s.farthest.value = cam.far; s.deep.value = null;
    r.setRenderTarget(this.a); r.render(scene, cam); s.light.value = { clay: 1.45, water: 0.8, cave: 0.85, mind: 0.72, jar: 0.95 }[this.name]; s.deep.value = null; quad(this.tone, this.a.texture, this.b); s.deep.value = this.a.depthTexture;
    if (this.name === 'clay') { quad(this.paints.clay, this.b.texture, this.c); quad(this.paints.lens, this.c.texture, null); } else quad(this.paints[this.name], this.b.texture, null);
    if (this.name === 'mind') { const auto = r.autoClear; r.autoClear = false; r.render(this.over, cam); r.autoClear = auto; }
    r.setRenderTarget(null);
  }
}
