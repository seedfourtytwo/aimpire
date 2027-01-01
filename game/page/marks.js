// What you left on the land: pictures on carved stones, and places a people is drawn to or shuns.
import * as T from 'three';
import { picture } from './things.js';
import { POWERS } from './icons.js';

const RINGS = 24, ACTS = { 2: 'hand', 3: 'heal', 4: 'hand', 5: 'hand', 6: 'stone', 7: 'rain', 8: 'bolt', 9: 'grow', 10: 'raise', 11: 'star' }; // what you did, as `Act` counts it, and its picture
/** A round sign with the picture of what you did: gold where they like to be, dark where they don't dare to go. */
const signs = new Map();
function sign(act, good) {
  const key = `${ACTS[act]}|${good}`; if (signs.has(key)) return signs.get(key);
  const face = document.createElement('canvas'); face.width = face.height = 128; const c = face.getContext('2d'), map = new T.CanvasTexture(face); map.colorSpace = T.SRGBColorSpace;
  c.fillStyle = good ? '#ffd65c' : '#46262e'; c.beginPath(); c.arc(64, 64, 60, 0, 7); c.fill(); const pen = new Image(); pen.onload = () => { c.drawImage(pen, 24, 24, 80, 80); map.needsUpdate = true; };
  pen.src = `data:image/svg+xml,${encodeURIComponent(POWERS[ACTS[act]].replace('<svg', '<svg xmlns="http://www.w3.org/2000/svg" width="80" height="80"').replaceAll('currentColor', good ? '#46320a' : '#ffe9e2'))}`; signs.set(key, map); return map;
}

export class Marks {
  constructor(scene, look) {
    this.scene = scene; this.look = look; this.stones = new Map();
    this.rings = Array.from({ length: RINGS }, () => { const m = new T.Mesh(new T.RingGeometry(1.5, 1.72, 40, 1, 0, Math.PI * 2).rotateX(-Math.PI / 2), new T.MeshBasicMaterial({ transparent: true, depthWrite: false, depthTest: false })); m.visible = false; m.sign = new T.Sprite(new T.SpriteMaterial({ transparent: true, depthWrite: false })); m.sign.visible = false; m.sign.scale.setScalar(1.3); scene.add(m, m.sign); return m; });
  }

  /** `carvings` from the simulator; `thing` gives what one looks like. */
  carved(carvings, thing) {
    for (const [stone, s] of this.stones) if (!carvings.some(c => c.stone === stone && c.work === s.work)) { this.scene.remove(s.sprite); s.sprite.material.map.dispose(); s.sprite.material.dispose(); this.stones.delete(stone); }
    for (const c of carvings) {
      if (this.stones.has(c.stone)) { this.stones.get(c.stone).c = c; continue; }
      const face = document.createElement('canvas'); face.width = face.height = 165; picture(face, thing(c.work), '#8d8a82');
      const sprite = new T.Sprite(new T.SpriteMaterial({ map: new T.CanvasTexture(face), transparent: true, depthTest: false })); sprite.renderOrder = 3; sprite.material.map.colorSpace = T.SRGBColorSpace; sprite.scale.setScalar(1.25); this.scene.add(sprite); this.stones.set(c.stone, { sprite, work: c.work, c });
    }
  }

  /** Words you carved: a flat stone with their sounds on it. */
  words(all, spell) {
    const key = all.map(w => `${w.x},${w.z},${w.sound}`).join(); if (key === this.wordKey) return; this.wordKey = key; for (const s of this.slabs ?? []) { this.scene.remove(s); s.traverse(o => { o.geometry?.dispose(); o.material?.map?.dispose(); o.material?.dispose(); }); }
    this.slabs = all.map(w => {
      const g = new T.Group(), slab = new T.Mesh(new T.BoxGeometry(1.7, 1.5, 0.4), new T.MeshStandardMaterial({ color: '#a7a399', roughness: 1 })); slab.position.y = 0.7; slab.castShadow = true;
      const face = document.createElement('canvas'); face.width = 320; face.height = 130; const c = face.getContext('2d'); c.fillStyle = '#5d5a54'; c.beginPath(); c.roundRect(0, 0, 320, 130, 26); c.fill(); c.fillStyle = '#fff6dc'; c.font = '700 84px Gabarito, "Trebuchet MS", sans-serif'; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText(spell(w.sound), 160, 68);
      const text = new T.Sprite(new T.SpriteMaterial({ map: new T.CanvasTexture(face), transparent: true, depthWrite: false })); text.material.map.colorSpace = T.SRGBColorSpace; text.scale.set(1.7, 0.69, 1); text.position.y = 1.75; g.add(slab, text); g.position.set(w.x, Math.max(0, this.look.height(w.x, w.z)), w.z); this.scene.add(g); return g;
    });
  }

  before(s) { const all = this.all ?? []; return all.slice(0, all.indexOf(s)).filter(o => o.sign && Math.hypot(o.x - s.x, o.z - s.z) < 2); }
  same(a, b) { return a.sign.act === b.sign.act && a.feels > 0 === b.feels > 0; }
  /** How high its sign hangs. Where peoples disagree about a place, one hangs above the other. */
  top(s) { const above = this.before(s).filter(o => !this.same(o, s)).length ? 1 : 0; return Math.max(0, this.look.height(s.x, s.z)) + 1.3 + above * 1.4; }
  /** Warm rings where a people likes to be, dark ones where it doesn't dare to go. */
  spots(all) { this.all = all; this.rings.forEach((m, i) => { const s = all[i], tells = !!ACTS[s?.sign?.act] && !this.before(s).some(o => this.same(o, s)); // peoples who agree share one sign
      m.visible = !!s; m.sign.visible = tells; if (!s) return; if (tells) { const map = sign(s.sign.act, s.feels > 0); if (m.sign.material.map !== map) { m.sign.material.map = map; m.sign.material.needsUpdate = true; } m.sign.position.set(s.x, this.top(s), s.z); } m.position.set(s.x, Math.max(0, this.look.height(s.x, s.z)) + 0.12, s.z); m.material.color.set(s.feels > 0 ? '#ffd65c' : '#46262e'); m.material.opacity = Math.min(0.75, 0.2 + Math.abs(s.feels)); }); }

  draw() { for (const [i, s] of this.stones) { const m = this.look.stones[i]; if (m) s.sprite.position.set(m.position.x, m.position.y + m.geometry.boundingSphere.radius * 0.45, m.position.z); } }
  clear() { this.carved([]); this.spots([]); this.words([]); }
}
