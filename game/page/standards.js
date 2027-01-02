// What a people is known for, shown where it lives: a pole with a sign of what it does more than the others. Gold if it goes back to you, with a feather more for every while it lasts.
import * as T from 'three';
import { DOING } from './icons.js';
import * as words from './words.js';

const HIGH = 3.5, SIZE = 2; // metres the pole stands, and across the sign
const LEAST = 0.07, MORE = 1.25, STAYS = 0.03; // part of their days it must take, how much more than the others, and the lead a new one needs over the old
const EACH = 15, MOST = 7, TALL = 230 / 160; // days a habit of yours must last for one more feather, the most that hang there, and height against width
const SETTLED = 3; // days before a people can be known for anything
const faces = new Map();

function face(doing, tribe, yours, feathers) {
  const key = `${doing}|${tribe}|${yours}|${feathers}`; if (faces.has(key)) return faces.get(key);
  const box = document.createElement('canvas'); box.width = 160; box.height = 230; const c = box.getContext('2d'), map = new T.CanvasTexture(box); map.colorSpace = T.SRGBColorSpace;
  // A hide stretched on sticks: uneven at the edge, sewn round with the people's colour.
  const edge = r => { c.beginPath(); for (let k = 0; k <= 22; k++) { const a = k / 22 * 6.2832, m = r * (1 + 0.05 * Math.sin(k * 2.4 + tribe * 2) + 0.03 * Math.cos(k * 4.1 + tribe)); c[k ? 'lineTo' : 'moveTo'](80 + Math.cos(a) * m, 80 + Math.sin(a) * m); } c.closePath(); };
  for (let i = 0; i < feathers; i++) { const a = (i - (feathers - 1) / 2) * 0.27; c.save(); c.translate(80 + Math.sin(a) * 62, 80 + Math.cos(a) * 62); c.rotate(-a * 0.5); c.beginPath(); c.moveTo(0, -6); c.quadraticCurveTo(13, 34, 0, 76); c.quadraticCurveTo(-13, 34, 0, -6); c.fillStyle = i % 2 ? '#fff6df' : words.COLOURS[tribe]; c.fill(); c.strokeStyle = '#6b4a2e'; c.lineWidth = 3; c.stroke(); c.beginPath(); c.moveTo(0, 0); c.lineTo(0, 66); c.lineWidth = 2; c.stroke(); c.restore(); }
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
    return { doing, share: own[doing], than: others.length ? than(doing) : null, once: tribes[t].first?.[doing] >= 0, yours: tribes[t].yours[doing] > Math.max(0.12, (tribes[t].likes?.[doing] ?? 0) / 2) };
  });
}

/** The same in words. */
export function says(t, k) {
  const much = Math.round(k.share * 100), them = words.tribe(t).replace('the', 'The');
  return `${them} are known for ${words.DOINGS[k.doing].like}: ${much} of 100 things they do${k.than === null ? '' : `, against ${Math.round(k.than * 100)} elsewhere`}.${k.yours ? k.kept?.outlived ? ' You praised it, and it has outlived everybody who was there.' : k.kept ? ` They like it because of you${k.feathers ? `, for ${Math.floor(k.kept.days)} days now` : ''}.` : ' They like it because of how they took something you did.' : k.once ? ' You praised it once, and by now they have their own reasons for it.' : ' They came to it on their own.'}`;
}

export class Standards {
  constructor(scene, look) {
    this.look = look; this.known = null; this.news = []; this.all = words.COLOURS.map(() => {
      const pole = new T.Mesh(new T.CylinderGeometry(0.07, 0.1, HIGH, 6).translate(0, HIGH / 2, 0), new T.MeshStandardMaterial({ color: '#7a5a3a', roughness: 1, flatShading: true })); pole.castShadow = true;
      const sign = new T.Sprite(new T.SpriteMaterial({ transparent: true, depthWrite: false })); sign.scale.set(SIZE, SIZE * TALL, 1); sign.center.set(0.5, 1 - 0.5 / TALL); sign.position.y = HIGH + SIZE * 0.4; pole.add(sign); pole.visible = false; scene.add(pole); return { pole, sign };
    });
  }
  clear() { this.known = null; this.news = []; for (const s of this.all) s.pole.visible = false; }

  /** `day` is days since the land began, `kept(tribe, doing)` how long your praise for it has lasted. What was so when the land was opened is no news. */
  show(homes, tribes, day, kept) {
    const had = this.known, now = this.known = knownFor(day < SETTLED ? [] : tribes, had ?? []); now.forEach((k, t) => { if (k?.yours) { k.kept = kept(t, k.doing); k.feathers = k.kept ? Math.min(MOST, Math.floor(k.kept.days / EACH)) : 0; } }); this.news = this.news.filter(n => day - n.day < 8);
    if (had) now.forEach((k, t) => { if (k?.yours && !(had[t]?.yours && had[t].doing === k.doing)) this.news.push({ key: `known${t}|${k.doing}`, day, tribe: t, worth: 12, text: [`${words.tribe(t).replace('the', 'The')} are known for ${words.DOINGS[k.doing].like} now,`, ' and they like it because of you. The sign at their home turns golden.'] }); });
    this.all.forEach(({ pole, sign }, t) => {
      const k = this.known[t], h = homes[t]; pole.visible = !!(k && h); if (!pole.visible) return;
      const map = face(k.doing, t, k.yours, k.feathers ?? 0); if (sign.material.map !== map) { sign.material.map = map; sign.material.needsUpdate = true; } const z = h[1] - 2.2; pole.position.set(h[0], Math.max(0, this.look.height(h[0], z)) - 0.1, z);
    });
  }
  /** What the sign under a finger says, or nothing. */
  at(x, y) {
    for (const [t, { pole, sign }] of this.all.entries()) { if (!pole.visible) continue; const p = pole.position, s = this.look.onScreen(p.x, p.y + sign.position.y, p.z); if (s && Math.hypot(s[0] - x, s[1] - y) < 30) return says(t, this.known[t]); }
    return null;
  }
}
