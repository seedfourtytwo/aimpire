// Ground that feet have worn, drawn dot by dot so that a trail stays a thin line. The world says how worn every square metre is.
import * as T from 'three';

/** For the ground's material: bare earth where it is worn, with a ragged edge. `at` is the spot in metres, `grain` is in `waters.js`. */
export const TRAILS = `
  { float worn = texture2D(feet, at / 128. + .5).r, bare = smoothstep(.18, .42, worn + (grain(at * 2.3) - .5) * .22);
  diffuseColor.rgb = mix(diffuseColor.rgb, mix(vec3(.42, .25, .12), vec3(.55, .35, .18), worn), bare * .9); }`;

/** Put how worn the ground is (one number a square metre, row by row) where the material looks for it. */
export function chart(feet, worn) {
  const side = Math.round(Math.sqrt(worn.length)); if (!side) return;
  if (!feet.value) { const t = feet.value = new T.DataTexture(new Uint8Array(side * side * 4), side, side); t.minFilter = t.magFilter = T.LinearFilter; }
  const { data } = feet.value.image; for (let i = 0; i < worn.length; i++) data[i * 4] = worn[i] * 255;
  feet.value.needsUpdate = true;
}
