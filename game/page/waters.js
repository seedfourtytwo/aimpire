// Where sea, pools and snow begin and end, worked out for every dot of the picture, so that no edge follows the grid below it.
import * as T from 'three';
import { TRAILS } from './trails.js';

/** How deep a pool is drawn at most, in metres: whoever stands in a flood still shows. */
const DEEPEST = 0.75;

const LOOKS_UP = `
uniform sampler2D map, feet; uniform vec3 grid; uniform float time; varying vec2 at;
// Height of the ground, height of the water on it, snow, and how much water runs by. A smooth curve through the cells, from four looks at the map.
vec4 land(vec2 p) {
  p = (p + grid.y) / grid.z; vec2 i = floor(p), f = p - i, g = 1. - f;
  vec2 w0 = g * g * g / 6., w1 = (4. - 6. * f * f + 3. * f * f * f) / 6., w3 = f * f * f / 6., w2 = 1. - w0 - w1 - w3;
  vec2 a = (i - .5 + w1 / (w0 + w1)) / grid.x, b = (i + 1.5 + w3 / (w2 + w3)) / grid.x, s = w0 + w1;
  return mix(mix(texture2D(map, b), texture2D(map, vec2(a.x, b.y)), s.x), mix(texture2D(map, vec2(b.x, a.y)), texture2D(map, a), s.x), s.y);
}
float rough(vec2 p) { vec2 i = floor(p), f = p - i; f = f * f * (3. - 2. * f); vec4 h = fract(sin(vec4(i.x, i.x + 1., i.x, i.x + 1.) * 12.9898 + vec4(i.y, i.y, i.y + 1., i.y + 1.) * 78.233) * 4375.85); return mix(mix(h.x, h.y, f.x), mix(h.z, h.w, f.x), f.y); }
float grain(vec2 p) { return rough(p) * .6 + rough(p * 2.7 + 9.) * .4; }
`;
const RIPPLES = `{ float a = at.x * 1.3 + at.y * .7 + time * .9, b = at.y * 1.7 - at.x * .6 - time * .7; normal = normalize((viewMatrix * vec4(.035 * cos(a) + .02 * cos(b * 1.9), 1., .035 * cos(b) + .02 * cos(a * 2.3), 0.)).xyz); }`;
const WET = { side: `
  vec4 here = land(at); float off = max(abs(at.x), abs(at.y)), deep = mix(-here.r, 9., smoothstep(grid.y - 9., grid.y - 2., off));
  float line = 0.;
  vec3 tint = mix(vec3(.24, .62, .62), vec3(.05, .33, .43), smoothstep(.2, 5., deep));
  if (deep < 1.) line = smoothstep(.55, 1., sin(deep * 9. + time * .9 + grain(at * .5 + time * .05) * 5.)) * smoothstep(.02, .12, deep) * (1. - smoothstep(.25, .9, deep));
  diffuseColor = vec4(mix(tint, vec3(.95), line * .55), max(smoothstep(0., .7, deep) * .62 + smoothstep(1., 5., deep) * .38, line * .5));`,
pool: `
  vec4 here = land(at); float deep = here.g - here.r; if (deep < -.03) discard; float edge = deep + (grain(at * 1.6) - .5) * .09, show = smoothstep(.03, .2, edge) * smoothstep(-.1, .25, here.r);
  if (show < .01) discard;
  float line = smoothstep(.03, .08, edge) * (1. - smoothstep(.1, .17, edge));
  line += .8 * smoothstep(.4, 2., here.a) * smoothstep(.62, .8, grain(vec2(at.x * 1.1, at.y * 1.1) + vec2(here.r * 1.7 + time * 1.4, here.r * 1.1)));
  diffuseColor = vec4(mix(mix(vec3(.2, .46, .45), vec3(.07, .29, .34), smoothstep(.1, .6, deep)), vec3(.8, .9, .88), line * .3), show * mix(.6, .86, smoothstep(.1, .6, deep)));` };
const SNOW = `
  vec4 here = land(at); if (here.b > .0004 && here.r > 0.) { vec2 stray = vec2(rough(at * .55), rough(at * .55 + 31.)) - .5; float much = land(at + stray * 4.5).b * (.3 + 1.4 * grain(at * 1.6)) * (1. - .75 * smoothstep(.22, .5, 1. - up)) * smoothstep(0., .5, here.r);
  diffuseColor.rgb = mix(diffuseColor.rgb, vec3(1.1, 1.18, 1.28), .96 * smoothstep(.015, .06, much)); }`;

export class Waters {
  constructor() { this.shared = { map: { value: null }, feet: { value: null }, grid: { value: new T.Vector3() }, time: { value: 0 } }; }

  /** Teach a material to look at the map. `says` colours a dot; `flat` gives it the small waves of water. */
  teach(material, says, flat) {
    material.onBeforeCompile = s => {
      Object.assign(s.uniforms, this.shared);
      s.vertexShader = s.vertexShader.replace('#include <common>', '#include <common>\nvarying vec2 at; varying float up;').replace('#include <begin_vertex>', '#include <begin_vertex>\nat = position.xz; up = normal.y;');
      s.fragmentShader = s.fragmentShader.replace('#include <common>', `#include <common>\nvarying float up;${LOOKS_UP}`).replace('#include <color_fragment>', `#include <color_fragment>\n${says}`);
      if (flat) s.fragmentShader = s.fragmentShader.replace('#include <normal_fragment_maps>', RIPPLES);
    };
    material.customProgramCacheKey = () => says; // or the library takes sea, pools and ground for one and the same
    return material;
  }
  sea() { return this.teach(new T.MeshStandardMaterial({ roughness: 0.75, transparent: true, depthWrite: false }), WET.side, true); }
  pool() { return this.teach(new T.MeshStandardMaterial({ roughness: 0.7, transparent: true, depthWrite: false }), WET.pool, true); }
  ground() { return this.teach(new T.MeshStandardMaterial({ vertexColors: true, roughness: 1 }), TRAILS + SNOW); }

  /** Draw the map anew: how high the ground is, where the water on it stands, and how much snow lies. */
  chart({ side, half, gap, heights }, { pool, flow, snow }) {
    const n = side * side; this.level ??= new Float32Array(n); this.data ??= new Uint16Array(n * 4);
    const { level, data, shared } = this, half16 = T.DataUtils.toHalfFloat, deep = i => heights[i] <= 0 ? 0 : Math.max(Math.min(pool[i], DEEPEST), 0.26 * T.MathUtils.smoothstep(flow[i], 0.9, 2.2));
    for (let i = 0; i < n; i++) {
      const own = deep(i); if (own > 0.06) { level[i] = heights[i] + own; continue; }
      // Dry ground beside a pool: the water is level up to where the ground rises above it.
      let sum = 0, count = 0; const x = i % side, z = i / side | 0;
      for (let b = Math.max(0, z - 1); b <= Math.min(side - 1, z + 1); b++) for (let a = Math.max(0, x - 1); a <= Math.min(side - 1, x + 1); a++) { const j = b * side + a, d = deep(j); if (d > 0.06) { sum += heights[j] + d; count++; } }
      level[i] = Math.max(heights[i] - 0.5, Math.min(heights[i] - 0.06, count ? sum / count : -99));
    }
    for (let i = 0; i < n; i++) { data[i * 4] = half16(heights[i]); data[i * 4 + 1] = half16(level[i]); data[i * 4 + 2] = half16(snow[i]); data[i * 4 + 3] = half16(heights[i] > 0 ? Math.min(flow[i], 4) : 0); }
    if (!shared.map.value) { const t = shared.map.value = new T.DataTexture(data, side, side, T.RGBAFormat, T.HalfFloatType); t.minFilter = t.magFilter = T.LinearFilter; shared.grid.value.set(side, half, gap); }
    shared.map.value.needsUpdate = true;
  }
}
