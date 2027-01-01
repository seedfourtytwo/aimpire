// What a people is known for, shown where it lives: a pole with a sign of what it does more than the others. Gold if it goes back to you.
import * as T from 'three';
import { DOING } from './icons.js';
import * as words from './words.js';

const HIGH = 3.5, SIZE = 2; // metres the pole stands, and across the sign
const LEAST = 0.07, MORE = 1.25, STAYS = 0.03; // part of their days it must take, how much more than the others, and the lead a new one needs over the old
const faces = new Map();

function face(doing, tribe, yours) {
  const key = `${doing}|${tribe}|${yours}`; if (faces.has(key)) return faces.get(key);
  const box = document.createElement('canvas'); box.width = box.height = 160; const c = box.getContext('2d'), map = new T.CanvasTexture(box); map.colorSpace = T.SRGBColorSpace;
  // A hide stretched on sticks: uneven at the edge, sewn round with the people's colour.
  const edge = r => { c.beginPath(); for (let k = 0; k <= 22; k++) { const a = k / 22 * 6.2832, m = r * (1 + 0.05 * Math.sin(k * 2.4 + tribe * 2) + 0.03 * Math.cos(k * 4.1 + tribe)); c[k ? 'lineTo' : 'moveTo'](80 + Math.cos(a) * m, 80 + Math.sin(a) * m); } c.closePath(); };
  edge(71); c.fillStyle = '#6b4a2e'; c.fill(); edge(65); c.fillStyle = yours ? '#ffce4a' : '#e6cda2'; c.fill(); edge(56); c.strokeStyle = words.COLOURS[tribe]; c.lineWidth = 8; c.setLineDash([13, 7]); c.lineCap = 'round'; c.stroke(); c.setLineDash([]);
  const pen = new Image(); pen.onload = () => { c.drawImage(pen, 42, 42, 76, 76); map.needsUpdate = true; };
  pen.src = `data:image/svg+xml,${encodeURIComponent(DOING[doing].replace('<svg', '<svg xmlns="http://www.w3.org/2000/svg" width="76" height="76"').replaceAll('currentColor', '#3a2c1c'))}`; faces.set(key, map); return map;
}

/** What each people stands out by: { doing, share, than, yours }, or nothing while none does. `tribes` as the simulator tells them, null for who is gone;
 *  `had` is what each stood out by until now. Drinking and lying down are everybody's. */
export function knownFor(tribes, had = []) {
  const shares = tribes.map(t => { const sum = t?.spent.reduce((a, b) => a + b, 0); return sum ? [...t.spent].map(v => v / sum) : null; });
  return shares.map((own, t) => {
    if (!own) return null; const others = shares.filter((s, o) => s && o !== t), than = d => others.length ? others.reduce((s, o) => s + o[d], 0) / others.length : 0;
    const lead = d => own[d] >= LEAST && (!others.length || own[d] > than(d) * MORE) ? own[d] - than(d) + (d === had[t]?.doing ? STAYS : 0) : 0;
    const doing = own.map((_, d) => d).slice(2).sort((a, b) => lead(b) - lead(a))[0]; if (!lead(doing)) return null;
    return { doing, share: own[doing], than: others.length ? than(doing) : null, yours: tribes[t].yours[doing] > 0.12 };
  });
}

/** The same in words. */
export function says(t, k) {
  const much = Math.round(k.share * 100), them = words.tribe(t).replace('the', 'The');
  return `${them} are known for ${words.DOINGS[k.doing].like}: ${much} of 100 things they do${k.than === null ? '' : `, against ${Math.round(k.than * 100)} elsewhere`}.${k.yours ? ' They like it because of you.' : ' They came to it on their own.'}`;
}

export class Standards {
  constructor(scene, look) {
    this.look = look; this.known = null; this.news = []; this.all = words.COLOURS.map(() => {
      const pole = new T.Mesh(new T.CylinderGeometry(0.07, 0.1, HIGH, 6).translate(0, HIGH / 2, 0), new T.MeshStandardMaterial({ color: '#7a5a3a', roughness: 1, flatShading: true })); pole.castShadow = true;
      const sign = new T.Sprite(new T.SpriteMaterial({ transparent: true, depthWrite: false })); sign.scale.setScalar(SIZE); sign.position.y = HIGH + SIZE * 0.4; pole.add(sign); pole.visible = false; scene.add(pole); return { pole, sign };
    });
  }
  clear() { this.known = null; this.news = []; for (const s of this.all) s.pole.visible = false; }

  /** `day` is days since the land began. What was so when the land was opened is no news. */
  show(homes, tribes, day) {
    const had = this.known, now = this.known = knownFor(tribes, had ?? []); this.news = this.news.filter(n => day - n.day < 8);
    if (had) now.forEach((k, t) => { if (k?.yours && !(had[t]?.yours && had[t].doing === k.doing)) this.news.push({ key: `known${t}|${k.doing}`, day, tribe: t, worth: 12, text: [`${words.tribe(t).replace('the', 'The')} are known for ${words.DOINGS[k.doing].like} now,`, ' and they like it because of you. The sign at their home turns golden.'] }); });
    this.all.forEach(({ pole, sign }, t) => {
      const k = this.known[t], h = homes[t]; pole.visible = !!(k && h); if (!pole.visible) return;
      const map = face(k.doing, t, k.yours); if (sign.material.map !== map) { sign.material.map = map; sign.material.needsUpdate = true; } const z = h[1] - 2.2; pole.position.set(h[0], Math.max(0, this.look.height(h[0], z)) - 0.1, z);
    });
  }
  /** What the sign under a finger says, or nothing. */
  at(x, y) {
    for (const [t, { pole, sign }] of this.all.entries()) { if (!pole.visible) continue; const p = pole.position, s = this.look.onScreen(p.x, p.y + sign.position.y, p.z); if (s && Math.hypot(s[0] - x, s[1] - y) < 30) return says(t, this.known[t]); }
    return null;
  }
}
