// What you gave them or what an older people left, where it lies, and what they made of it. Every word is counted in the simulator.
import * as T from 'three';
import { Things } from './things.js';
import * as words from './words.js';

const CELL = 0.24, GOOD = 0.05;
const cap = s => s[0].toUpperCase() + s.slice(1);

/** One try in words: what somebody took the gift for, and what came of it. */
export function use(u) {
  const good = ['water', 'food', 'warmth'].filter((_, i) => u.gave[i] > 0.15), cost = ['left them thirstier', 'tired them', 'left them colder'].filter((_, i) => u.gave[i] < -0.1), { like, plain } = words.DOINGS[u.doing];
  const got = good.length ? `It gave ${words.list(good)}${cost.length ? ` but ${words.list(cost)}` : ''}` : cost.length ? `It gave nothing and ${words.list(cost)}` : 'Nothing came of it';
  return `${like}. ${got}${u.better > GOOD && good.length ? `, better than all they had ${plain}` : good.length ? u.better < -GOOD ? `, and they already have something better ${plain}` : ', no more than what they had' : ''}.`;
}

export class Gifts {
  constructor(scene, look) {
    this.look = look; this.all = []; this.key = ''; this.known = null; this.told = new Map(); this.news = []; this.things = new Things(scene, 800, CELL);
    this.rings = Array.from({ length: 6 }, () => { const m = new T.Mesh(new T.RingGeometry(1.5, 1.66, 40).rotateX(-Math.PI / 2), new T.MeshBasicMaterial({ color: '#ffd76a', transparent: true, opacity: 0.85, depthWrite: false })); m.visible = false; scene.add(m); return m; });
  }
  clear() { this.key = ''; this.all = []; this.known = null; this.told = new Map(); this.news = []; this.things.start(); this.things.finish(); for (const r of this.rings) r.visible = false; }

  /** `all` as `gifts` in world.js tells them, `shape(work)` what one looks like, `day` the days since the land began. */
  show(all, shape, day) {
    this.all = all; const key = all.map(g => g.work).join() + this.look.formed;
    if (key !== this.key) { this.key = key; this.things.start(); this.rings.forEach((r, i) => { const g = all[i]; r.visible = !!g; if (!g) return; const y = Math.max(0, this.look.height(g.x, g.z)), t = shape(g.work); r.material.color.set(g.of < 0 ? '#ffd76a' : '#cfd6e4'); r.position.set(g.x, y + 0.08, g.z); if (t) this.things.add(t, g.x, y, g.z, 0.5); }); this.things.finish(); }
    this.watch(all, day);
  }

  /** News of every first use somebody thought of, the good ones above all. What was tried before the land was opened is none. */
  watch(all, day) {
    const tries = all.flatMap(g => g.uses.map(u => ({ ...u, work: g.work }))), id = u => `${u.work}|${u.who}|${u.doing}`, had = this.known; this.known = new Set(tries.map(id)); this.news = this.news.filter(n => day - n.day < 4); if (!had) return;
    for (const u of tries) { if (had.has(id(u))) continue; const good = u.better > GOOD && u.gave.some(v => v > 0.15), before = all.find(g => g.work === u.work).uses.filter(o => had.has(id(o))); if (good ? before.some(o => o.doing === u.doing && o.better >= u.better) : (this.told.get(u.work) ?? before.length) > 1 || before.some(o => o.doing === u.doing)) continue; if (!good) this.told.set(u.work, (this.told.get(u.work) ?? before.length) + 1); this.news.push({ key: `gift${u.work}|${u.doing}|${good}`, day, who: u.who, tribe: u.tribe, worth: good ? 14 : 9, gift: u.work, text: [`${words.name(u.who)} tried ${all.find(g => g.work === u.work).of < 0 ? 'your gift' : 'what was left behind'} for`, ` ${use(u)}${good ? ' They will build on it.' : ''}`] }); }
  }

  /** `hopes(gift)` says who may come, and is set from outside.
   *  What is told of the one under a finger at `p`, or nothing. */
  at(p) {
    const far = g => Math.hypot(g.x - p.x, g.z - p.z), g = this.all.filter(g => far(g) < 1.9).sort((a, b) => far(a) - far(b))[0]; if (!g) return null; const n = g.uses.length, whose = g.of < 0 ? 'Your gift.' : `Left by ${words.tribe(g.of)}, who are gone. Only you know what it was for.`; if (!n) return `${whose} Nobody has tried it yet. ${this.hopes?.(g) ?? ''}`;
    const best = [...g.uses].sort((a, b) => b.better - a.better)[0], ways = [...new Set(g.uses.map(u => words.DOINGS[u.doing].like))];
    return `${whose} ${n > 1 ? `${new Set(g.uses.map(u => u.who)).size} of them tried it` : `${words.name(g.uses[0].who)} tried it`} for ${words.list(ways)}. ${best.better > GOOD ? `Best so far: ${words.name(best.who)}, ${use(best)}` : 'It has done nobody any good so far.'}`;
  }
}
