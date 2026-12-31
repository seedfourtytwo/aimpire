// Keeps the picture smooth: a device that can't keep up gets a coarser picture, step by step, never a jerky one.

/** How sharp the picture and the shadows are, and at which frames the shadows are drawn again. */
const STEPS = [
  { sharp: 2, shadow: 2048, every: 1 },
  { sharp: 1.5, shadow: 2048, every: 2 },
  { sharp: 1.25, shadow: 1024, every: 2 },
  { sharp: 1, shadow: 1024, every: 3 },
];
/** Seconds a frame may take on average, and how many frames it is judged by. */
const SLOW = 1 / 42, FRAMES = 50;

export class Easy {
  constructor(renderer, sun) { Object.assign(this, { renderer, sun, step: 0, sum: 0, count: -FRAMES, frame: 0, long: 0 }); renderer.shadowMap.autoUpdate = false; this.set(); }

  set() {
    const { sharp, shadow } = STEPS[this.step], { renderer, sun } = this;
    renderer.setPixelRatio(Math.min(devicePixelRatio, sharp));
    if (sun.shadow.mapSize.x !== shadow) { sun.shadow.mapSize.set(shadow, shadow); sun.shadow.map?.dispose(); sun.shadow.map = null; }
  }

  /** Once a frame. The first frames don't count, as the device is still getting ready. Nor does one long frame, such as after another tab; many in a row do. */
  pass(dt) {
    this.renderer.shadowMap.needsUpdate = this.frame++ % STEPS[this.step].every === 0;
    this.long = dt < 0.1 ? 0 : this.long + 1; if (this.long && this.long < 5 || ++this.count <= 0) return;
    this.sum += dt; if (this.count < FRAMES) return;
    const slow = this.sum / this.count > SLOW; this.sum = this.count = 0;
    if (slow && this.step < STEPS.length - 1) { this.step++; this.count = -10; this.set(); }
  }
}
