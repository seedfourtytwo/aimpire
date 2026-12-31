// What you left on the land: pictures on carved stones, and places a people is drawn to or shuns.
import * as T from 'three';
import { picture } from './things.js';

const RINGS = 12;

export class Marks {
  constructor(scene, look) {
    this.scene = scene; this.look = look; this.stones = new Map();
    this.rings = Array.from({ length: RINGS }, () => { const m = new T.Mesh(new T.RingGeometry(1.5, 1.72, 40, 1, 0, Math.PI * 2).rotateX(-Math.PI / 2), new T.MeshBasicMaterial({ transparent: true, depthWrite: false, depthTest: false })); m.visible = false; scene.add(m); return m; });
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
      const text = new T.Sprite(new T.SpriteMaterial({ map: new T.CanvasTexture(face), transparent: true })); text.material.map.colorSpace = T.SRGBColorSpace; text.scale.set(1.7, 0.69, 1); text.position.y = 1.75; g.add(slab, text); g.position.set(w.x, Math.max(0, this.look.height(w.x, w.z)), w.z); this.scene.add(g); return g;
    });
  }

  /** Warm rings where a people likes to be, dark ones where it doesn't dare to go. */
  spots(all) { this.rings.forEach((m, i) => { const s = all[i]; m.visible = !!s; if (!s) return; m.position.set(s.x, Math.max(0, this.look.height(s.x, s.z)) + 0.12, s.z); m.material.color.set(s.feels > 0 ? '#ffd65c' : '#46262e'); m.material.opacity = Math.min(0.75, 0.2 + Math.abs(s.feels)); }); }

  draw() { for (const [i, s] of this.stones) { const m = this.look.stones[i]; if (m) s.sprite.position.set(m.position.x, m.position.y + m.geometry.boundingSphere.radius * 0.45, m.position.z); } }
  clear() { this.carved([]); this.spots([]); this.words([]); }
}
