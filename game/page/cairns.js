// Heaps of stones where people hold to a spot: everybody who makes the moves there leaves one, and the simulator counts them. They stay when nobody
// knows any more what they were for.
import * as T from 'three';
import * as words from './words.js';

const HANGS = 2.7; // metres above the ground that a word hangs
/** How strong a people's colour is on the board: by how many hold to it and how firmly. */
const firm = c => 0.35 + Math.round(4 * Math.min(1, c.hold / Math.max(1, c.of) * (0.5 + c.deep))) * 0.16;
const MOST = 900, FULL = 90, at = new T.Object3D(), tint = new T.Color(), noise = n => { const x = Math.sin(n * 127.1) * 43758.5453; return x - Math.floor(x); };
/** Stones drawn for so many left there. A heap grows in every direction, so its look grows more slowly than the count. */
export const pieces = stones => Math.min(FULL, Math.ceil(stones ** 0.62));

export class Cairns {
  constructor(scene, look) {
    this.scene = scene; this.look = look; this.key = ''; this.all = []; this.boards = [];
    this.stones = new T.InstancedMesh(new T.DodecahedronGeometry(0.24, 0).scale(1.25, 0.62, 1), new T.MeshStandardMaterial({ roughness: 0.95, flatShading: true }), MOST); this.stones.count = 0; this.stones.castShadow = this.stones.receiveShadow = true; this.stones.frustumCulled = false; scene.add(this.stones);
  }
  clear() { this.key = ''; this.all = []; this.stones.count = 0; this.names([]); }

  /** `cairns` as world.js tells them. */
  show(cairns) {
    this.all = cairns; const key = cairns.map(c => `${c.x.toFixed(1)},${c.z.toFixed(1)},${pieces(c.stones)},${c.held > 0}`).join('|') + this.look.formed; if (key === this.key) return; this.key = key; let n = 0;
    for (const c of [...cairns].sort((a, b) => b.stones - a.stones)) {
      const many = pieces(c.stones), wide = 0.3 + Math.sqrt(many) * 0.17, own = Math.round(c.x * 7 + c.z * 13);
      for (let i = 0; i < many && n < MOST; i++) {
        const r = Math.sqrt((i + 0.5) / many) * wide, a = i * 2.4 + own, x = c.x + Math.cos(a) * r, z = c.z + Math.sin(a) * r, ground = this.look.height(x, z); if (ground <= 0) continue;
        at.position.set(x, ground + 0.08 + (1 - r / wide) * wide * 1.25, z); at.rotation.set(noise(i + own) * 0.5 - 0.25, noise(i * 3 + own) * 6.28, noise(i * 7) * 0.5 - 0.25); at.scale.setScalar(0.85 + noise(i * 5 + own) * 0.5); at.updateMatrix();
        // Where nobody comes any more moss grows over it.
        this.stones.setMatrixAt(n, at.matrix); this.stones.setColorAt(n++, tint.set(c.held ? '#d9d2c4' : '#8d9a78').offsetHSL(0, 0, noise(i * 11 + own) * 0.1 - 0.05));
      }
    }
    this.stones.count = n; this.stones.instanceMatrix.needsUpdate = true; if (this.stones.instanceColor) this.stones.instanceColor.needsUpdate = true;
  }
  /** The word for each place peoples hold to now, hung above it, with a band in the colour of everybody who holds to it. Paler where few or only loosely do. */
  names(creeds) {
    const key = creeds.map(c => `${c.tribe}|${c.name}|${c.x.toFixed(1)}|${c.z.toFixed(1)}|${firm(c)}`).join(); if (key === this.named) return; this.named = key;
    for (const b of this.boards) { this.scene.remove(b.sprite); b.sprite.material.map.dispose(); b.sprite.material.dispose(); } this.boards = [];
    for (const c of creeds) { const b = this.boards.find(b => b.name === c.name && Math.hypot(b.x - c.x, b.z - c.z) < 4); if (b) b.own.push(c); else this.boards.push({ name: c.name, x: c.x, z: c.z, own: [c] }); }
    for (const b of this.boards) {
      const text = words.spell(b.name), box = document.createElement('canvas'), c = box.getContext('2d'), font = '700 64px Gabarito, "Trebuchet MS", sans-serif'; c.font = font; const wide = Math.ceil(c.measureText(text).width) + 56; box.width = wide; box.height = 116;
      c.fillStyle = '#fffaf0ee'; c.beginPath(); c.roundRect(2, 2, wide - 4, 112, 24); c.fill(); c.font = font; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillStyle = '#12303a'; c.fillText(text, wide / 2, 48);
      b.own.forEach((o, i) => { const w = (wide - 48) / b.own.length; c.globalAlpha = firm(o); c.fillStyle = words.COLOURS[o.tribe]; c.beginPath(); c.roundRect(24 + i * w, 86, w - (i < b.own.length - 1 ? 5 : 0), 13, 6); c.fill(); });
      const map = new T.CanvasTexture(box); map.colorSpace = T.SRGBColorSpace; b.sprite = new T.Sprite(new T.SpriteMaterial({ map, transparent: true, depthWrite: false })); b.sprite.scale.set(wide / 116 * 1.15, 1.15, 1); b.sprite.position.set(b.x, Math.max(0, this.look.height(b.x, b.z)) + HANGS, b.z); this.scene.add(b.sprite);
    }
  }
  /** The heap at a spot, or the one whose word is under a finger, or nothing. */
  at(p, x, y) {
    const near = (p, far) => this.all.filter(c => Math.hypot(c.x - p.x, c.z - p.z) < far).sort((a, b) => b.stones - a.stones)[0], board = this.boards.find(b => { const q = this.look.onScreen(b.x, b.sprite.position.y, b.z); return q && Math.hypot((q[0] - x) / 1.6, q[1] - y) < 24; });
    return board && (near(board, 4) ?? { x: board.x, z: board.z, stones: 0, held: 1 }) || p && near(p, 1.6);
  }
}

const cap = s => s[0].toUpperCase() + s.slice(1), days = n => n < 1 ? 'today' : n < 2 ? 'yesterday' : `${Math.floor(n)} days ago`;
/** What a people holds to, in words. `now` is the day. */
export const holds = (c, now) => `They call it “${words.spell(c.name)}”. ${words.name(c.who)} began it ${days(now - c.began)}. When something gnaws at them, they go there and ${words.moves(c.moves)}. ${c.hold} of ${c.of} grown ones hold to it${c.there < c.hold ? `, ${c.there || 'none'} of them at this very spot` : ''}${c.deep > 0.7 ? ', and little could shake them' : c.deep < 0.4 ? ', but not firmly yet' : ''}.`;
/** What a heap is, for whoever taps it. */
export function about(heap, creeds, now) {
  const own = creeds.filter(c => Math.hypot(c.x - heap.x, c.z - heap.z) < 4), count = !heap.stones ? 'No heap stands there.' : `${heap.stones} stone${heap.stones === 1 ? '' : 's'}, left by those who stood here in need.`;
  if (own.length) return `${cap(words.list(own.map(c => `“${words.spell(c.name)}” of ${words.tribe(c.tribe)}`)))}. ${count} Be kind to them here and it goes deeper. Do harm here and they may give it up.`;
  return `${count} ${heap.held ? `${heap.held} still hold${heap.held === 1 ? 's' : ''} to this place.` : now - heap.last < 3 ? `The last one was left ${days(now - heap.last)}.` : `Nobody holds to this place any more. Somebody of ${words.tribe(heap.tribe)} laid the first. The last one was left ${days(now - heap.last)}.`}`;
}
