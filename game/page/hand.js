// Your hand: what it points at, what it holds and which power it has. It turns fingers and mice into deeds and decides nothing else.
import * as T from 'three';
import { Glove } from './glove.js';

const LIFT = 240; // milliseconds a finger rests on somebody before it takes them along. A quicker drag moves the view, so nobody is grabbed by mistake
const MOULDS = { raise: 150, dig: 150, rain: 300 }, HOLD = 220; // powers that go on while you hold; milliseconds from touch to touch, and until they begin
const TAP = 9, HANG = 2.6; // pixels a finger may slip and still tap; metres that what you hold hangs above the ground

export class Hand {
  /**
   * `can()` says if the hand may act now. `on` gets what happened: tap(target, spot), take(target), drop(target), power(name, target, spot),
   * and `sim()` is the world that is played.
   */
  constructor(view, look, { can, on, sim }) {
    Object.assign(this, { view, look, can, on, sim, power: 'hand', fingers: new Map(), holding: null, press: null, mouse: null });
    this.glove = new Glove(look.scene); this.at = new T.Vector3(); this.grip = new T.Vector3(); this.pose = 'point'; this.hover = new T.Mesh(new T.RingGeometry(0.7, 0.86, 32).rotateX(-Math.PI / 2), new T.MeshBasicMaterial({ color: '#ffffff', transparent: true, opacity: 0.9, depthTest: false })); this.hover.renderOrder = 2; look.scene.add(this.hover); this.shown = 0;
    view.addEventListener('contextmenu', e => e.preventDefault());
    view.addEventListener('pointerdown', e => this.down(e)); view.addEventListener('pointermove', e => this.move(e));
    for (const k of ['pointerup', 'pointercancel']) view.addEventListener(k, e => this.up(e, k === 'pointerup'));
    view.addEventListener('pointerleave', e => { if (e.pointerType === 'mouse' && !this.holding) this.mouse = null; });
    view.addEventListener('wheel', e => { e.preventDefault(); look.zoom(Math.exp(e.deltaY * 0.001)); }, { passive: false });
    view.addEventListener('keydown', e => { const k = { ArrowLeft: [-14, 0], ArrowRight: [14, 0], ArrowUp: [0, 14], ArrowDown: [0, -14] }[e.key]; if (k) { e.preventDefault(); look.swing(...k); } });
  }

  /** What is under a point: { person }, { beast }, { stone } or null. People come first. */
  under(e) {
    const mouse = e.pointerType === 'mouse', { look } = this, x = e.clientX, y = e.clientY;
    const person = look.folk.pick(x, y, mouse ? 32 : 48); if (person !== null) return { person };
    const beast = look.animals.pick(x, y, mouse ? 22 : 28); if (beast !== null) return { beast };
    const stone = look.pick(x, y, mouse ? 8 : 20); return stone === null ? null : { stone };
  }

  down(e) {
    const { fingers } = this; this.view.setPointerCapture(e.pointerId); fingers.set(e.pointerId, [e.clientX, e.clientY]); this.sense(e);
    if (fingers.size > 1) { this.twist = 0; this.press = null; return this.letGo(); }
    const right = e.button === 2; this.press = { id: e.pointerId, x: e.clientX, y: e.clientY, target: right ? null : this.under(e), right, moved: false, since: e.timeStamp };
  }

  /** Ground goes up or down for as long as you hold it. A quick drag still moves the view. */
  hold(now) {
    const { press } = this; if (!press || press.right || press.moved && !press.moulds || !MOULDS[this.power] || now - press.since < HOLD || !this.can()) return;
    press.moulds = true; if (now < (press.next ?? 0)) return; press.next = now + MOULDS[this.power]; const p = this.look.ground(press.x, press.y); if (p) this.on.power(this.power, null, p, true);
  }

  move(e) {
    this.sense(e); const was = this.fingers.get(e.pointerId); if (!was) return; const at = [e.clientX, e.clientY], { press, look } = this; this.fingers.set(e.pointerId, at);
    if (this.holding?.id === e.pointerId) return this.carry(e);
    if (this.fingers.size === 2) {
      const other = [...this.fingers].find(([id]) => id !== e.pointerId)[1], far = p => Math.max(20, Math.hypot(p[0] - other[0], p[1] - other[1]));
      const way = p => Math.atan2(p[1] - other[1], p[0] - other[0]), twist = Math.atan2(Math.sin(way(at) - way(was)), Math.cos(way(at) - way(was)));
      // A pinch always turns a little. Only a clear turn of the fingers turns the view.
      this.twist += twist; look.zoom(far(was) / far(at)); if (Math.abs(this.twist) > 0.3) look.turn += twist; return look.swing(0, (at[1] - was[1]) / 2);
    }
    if (!press || press.id !== e.pointerId) return;
    if (press.moulds) { press.x = at[0]; press.y = at[1]; return; }
    if (!press.moved && Math.hypot(at[0] - press.x, at[1] - press.y) < TAP) return;
    if (!press.moved) { press.moved = true; if (this.grips(press, e.pointerType, e.timeStamp)) return this.take(press.target, e); }
    if (press.right) look.swing(at[0] - was[0], at[1] - was[1]); else look.pan(at[0] - was[0], at[1] - was[1]);
  }

  up(e, really) {
    this.fingers.delete(e.pointerId); const { press } = this; if (this.holding?.id === e.pointerId) return this.letGo();
    if (press?.id !== e.pointerId) return; this.press = null; if (!really || press.moved || press.right || press.moulds) return;
    const p = this.look.ground(e.clientX, e.clientY); if (this.power === 'hand' || !this.can()) this.on.tap(press.target, p, e.clientX, e.clientY); else this.on.power(this.power, this.power === 'heal' ? { person: this.look.folk.pick(e.clientX, e.clientY, 75) ?? undefined } : press.target, p);
  }

  /** Would moving now take along what you point at? */
  grips(press, kind, now = performance.now()) { return !!press.target && this.power === 'hand' && this.can() && (kind === 'mouse' || now - press.since >= LIFT); }

  take(target, e) {
    const sim = this.sim(); this.press = null; this.last = ''; this.holding = { id: e.pointerId, target, high: null };
    if (target.person !== undefined) sim.holdPerson(target.person); else if (target.beast !== undefined) sim.holdBeast(target.beast); else sim.lift(target.stone);
    this.carry(e); this.on.take(target);
  }

  /** The held one hangs above the ground wherever the finger points, over hills too. */
  carry(e) {
    const { look, holding } = this, r = look.half - 1.5, k = v => Math.max(-r, Math.min(r, v)); let high = holding.high ?? 3, p = null;
    for (let i = 0; i < 3; i++) { p = look.spot(e.clientX, e.clientY, high) ?? p; if (p) high = Math.max(0, look.height(k(p.x), k(p.z))) + HANG; } if (!p) return;
    holding.high = high; const to = [k(p.x), high, k(p.z)].map(v => Math.round(v * 50) / 50), key = to.join(); this.at.set(...to);
    if (key !== this.last) { this.last = key; this.sim().carry(to); }
  }

  letGo() { const { holding } = this; if (!holding) return; this.holding = null; this.sim().drop(); this.glove.play('drop'); this.on.drop(holding.target); }

  sense(e) { this.mouse = { x: e.clientX, y: e.clientY, touch: e.pointerType !== 'mouse' }; this.view.classList.toggle('mouse', !this.mouse.touch); this.shown = this.mouse.touch ? 0.9 : 1e9; }

  /** Moves the glove to where you point. */
  draw(dt, away) {
    this.hold(performance.now()); const { glove, look, mouse } = this; if (!this.holding && !this.fingers.size) this.shown -= dt;
    // Whoever you would pick up has a light ring under their feet.
    const ripe = mouse?.touch && this.press && !this.press.moved && this.press.target?.person !== undefined && this.grips(this.press); if (ripe && !this.press.ripe) { this.press.ripe = true; navigator.vibrate?.(12); }
    const over = ripe ? this.press.target.person : mouse && !mouse.touch && !this.holding && !this.fingers.size && away.shows && (this.power === 'hand' || this.power === 'heal') ? look.folk.pick(mouse.x, mouse.y, 32) : null, feet = over !== null && look.folk.places.get(over);
    this.hover.visible = !!feet; if (feet) this.hover.position.set(feet.x, Math.max(0, look.height(feet.x, feet.z)) + 0.1, feet.z);
    const visible = !!mouse && this.shown > 0 && away.shows; glove.g.visible = visible; look.folk.god = visible ? this.at : null; if (!visible) { this.was = false; return; }
    if (!this.holding) { const p = look.ground(mouse.x, mouse.y); if (!p) { glove.g.visible = false; return; } this.at.copy(p).setY(Math.max(0, p.y) + 0.3); }
    glove.move(dt, { az: look.turn, dist: Math.max(14, look.away) * (innerWidth < innerHeight ? 2.5 : 1.8) }, this.holding ? this.grip.copy(this.at).setY(this.at.y + 1.5) : this.at, this.holding ? 'grab' : this.power === 'hand' ? 'point' : 'open', !this.was); this.was = true;
  }
}
