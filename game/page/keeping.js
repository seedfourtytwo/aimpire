// When to save, and what to do when that goes wrong. The bytes themselves go through the keeper.
import { keeper } from './keeper.js';

const LAND = 'first-land', BEFORE = 'first-land-before';

export class Keeping {
  /** `bytes` gives the land as it is now, `warn` shows a lasting line, `lost` is called when another tab took over. */
  constructor({ bytes, warn, lost }) { Object.assign(this, { bytes, warn, lost, ready: false, wanted: false, busy: false }); }

  /** The last land and the one before it, or nothing. Until this has worked, nothing is ever written. */
  async open() {
    this.ready = false;
    try { await keeper.claim(); const land = await keeper.fetch(LAND), before = await keeper.fetch(BEFORE).then(b => b?.length ? b : undefined); this.ready = true; this.warn(''); return { land, before }; }
    catch { this.warn('This browser won’t keep your land after you close it.'); return {}; }
  }

  /** A land that can't be opened goes to a place of its own. Nothing may be written over it until that worked. */
  async setAside(land) {
    this.ready = false;
    try { this.ready = await keeper.keep({ [`unopened-${Date.now()}`]: land }); } catch { /* told below */ }
    if (!this.ready) this.warn('Your last land couldn’t be opened. It is still there, so this new one won’t be kept.');
    return this.ready;
  }

  /** The land before the last one can't be opened either: it gets a place of its own, where no later land is written over it. */
  async setBeforeAside(before) {
    if (!this.ready) return;
    try { await keeper.keep({ [`unopened-before-${Date.now()}`]: before, [BEFORE]: new Uint8Array(0) }); }
    catch { this.ready = false; this.warn('An older land couldn’t be put safely aside, so this one won’t be kept.'); }
  }

  /** Asks for a save. If one is running, another follows, so the last change always gets in. */
  async save(extra) {
    if (extra) this.extra = { ...this.extra, ...extra };
    this.wanted = true; if (!this.ready || this.busy) return;
    this.busy = true;
    while (this.wanted && this.ready) {
      this.wanted = false; const more = this.extra; this.extra = null;
      try {
        const land = this.bytes(); this.size = land.length;
        if (!await keeper.keep({ ...more, [LAND]: land })) { this.ready = false; this.lost(); break; }
        this.warn('');
      } catch { this.extra = { ...more, ...this.extra }; this.warn('Your last changes aren’t saved. I’ll keep trying.'); break; } // the next save tries again
    }
    this.busy = false;
  }

  /** Save the land that is there now, and remember this other one as the land before it. */
  swap(before) { return this.save({ [BEFORE]: before }); }
}
