// Heaps of stones where people hold to a spot: everybody who makes the moves there leaves one, and the simulator counts them. They stay when nobody
// knows any more what they were for.
import * as T from 'three';
import * as words from './words.js';

const MOST = 900, FULL = 90, at = new T.Object3D(), tint = new T.Color(), noise = n => { const x = Math.sin(n * 127.1) * 43758.5453; return x - Math.floor(x); };
/** Stones drawn for so many left there. A heap grows in every direction, so its look grows more slowly than the count. */
export const pieces = stones => Math.min(FULL, Math.ceil(stones ** 0.62));

export class Cairns {
  constructor(scene, look) {
    this.look = look; this.key = ''; this.all = [];
    this.stones = new T.InstancedMesh(new T.DodecahedronGeometry(0.24, 0).scale(1.25, 0.62, 1), new T.MeshStandardMaterial({ roughness: 0.95, flatShading: true }), MOST); this.stones.count = 0; this.stones.castShadow = this.stones.receiveShadow = true; this.stones.frustumCulled = false; scene.add(this.stones);
  }
  clear() { this.key = ''; this.all = []; this.stones.count = 0; }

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
  /** The heap at a spot, or nothing. */
  at(p) { return this.all.filter(c => Math.hypot(c.x - p.x, c.z - p.z) < 1.6).sort((a, b) => b.stones - a.stones)[0]; }
}

const cap = s => s[0].toUpperCase() + s.slice(1), days = n => n < 1 ? 'today' : n < 2 ? 'yesterday' : `${Math.floor(n)} days ago`;
/** What a people holds to, in words. `now` is the day. */
export const holds = (c, now) => `They call it “${words.spell(c.name)}”. ${words.name(c.who)} began it ${days(now - c.began)}. When something gnaws at them, they go there and ${words.moves(c.moves)}. ${c.hold} of ${c.of} grown ones hold to it${c.deep > 0.7 ? ', and little could shake them' : c.deep < 0.4 ? ', but not firmly yet' : ''}.`;
/** What a heap is, for whoever taps it. */
export function about(heap, creeds, now) {
  const own = creeds.filter(c => Math.hypot(c.x - heap.x, c.z - heap.z) < 4), count = `${heap.stones} stone${heap.stones === 1 ? '' : 's'}, one for each time somebody stood here in need.`;
  if (own.length) return `${cap(words.list(own.map(c => `“${words.spell(c.name)}” of ${words.tribe(c.tribe)}`)))}. ${count} Be kind to them here and it goes deeper. Do harm here and they may give it up.`;
  return `${count} ${heap.held ? `${heap.held} still hold${heap.held === 1 ? 's' : ''} to this place.` : `Nobody holds to this place any more. Somebody of ${words.tribe(heap.tribe)} laid the first. The last one was left ${days(now - heap.last)}.`}`;
}
