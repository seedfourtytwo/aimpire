// When to save, and what to do when that goes wrong. The bytes themselves go through the keeper.
import { keeper } from './keeper.js';

/** From this many bytes on a land is large, and then saves lie at least this many milliseconds apart. */
export const LARGE = 3e6;
const REST = 8000;
const LAND = 'first-land', BEFORE = 'first-land-before';

export class Keeping {
  /** `bytes` gives the land as it is now, `warn` shows a lasting line, `lost` is called when another tab took over. */
  constructor({ bytes, warn, lost, rest = REST, store = keeper }) { Object.assign(this, { bytes, warn, lost, rest, store, ready: false, wanted: false, busy: false }); }

  /** The last land and the one before it, or nothing, and as `looks` what is kept under `more`. Until this has worked, nothing is ever written. */
  async open(more) {
    this.ready = false;
    try { await this.store.claim(); const land = await this.store.fetch(LAND), before = await this.store.fetch(BEFORE).then(b => b?.length ? b : undefined); const looks = more && await this.store.fetch(more); this.ready = true; this.warn(''); return { land, before, looks }; }
    catch { this.warn('This browser won’t keep your land after you close it.'); return {}; }
  }

  /** A land that can't be opened goes to a place of its own. Nothing may be written over it until that worked. */
  async setAside(land) {
    this.ready = false;
    try { this.ready = await this.store.keep({ [`unopened-${Date.now()}`]: land }); } catch { /* told below */ }
    if (!this.ready) this.warn('Your last land couldn’t be opened. It is still there, so this new one won’t be kept.');
    return this.ready;
  }

  /** The land before the last one can't be opened either: it gets a place of its own, where no later land is written over it. */
  async setBeforeAside(before) {
    if (!this.ready) return;
    try { await this.store.keep({ [`unopened-before-${Date.now()}`]: before, [BEFORE]: new Uint8Array(0) }); }
    catch { this.ready = false; this.warn('An older land couldn’t be put safely aside, so this one won’t be kept.'); }
  }

  /**
   * Asks for a save. If one is running, another follows, so the last change always gets in.
   * Packing a land full of people who remember a lot holds up the picture, so there quick acts in a row share one save. `now` waits for nothing.
   */
  async save(extra, now) {
    if (extra) this.extra = { ...this.extra, ...extra };
    this.wanted = true; if (!this.ready || this.busy) return;
    const rest = this.size > LARGE && !extra && !now ? this.last + this.rest - performance.now() : 0;
    if (rest > 0) { this.later ??= setTimeout(() => { this.later = null; if (this.wanted) this.save(); }, rest); return; }
    clearTimeout(this.later); this.later = null; this.busy = true;
    while (this.wanted && this.ready) {
      this.wanted = false; const more = this.extra; this.extra = null;
      try {
        const land = this.bytes(); this.size = land.length; this.last = performance.now();
        if (!await this.store.keep({ ...more, [LAND]: land })) { this.ready = false; this.lost(); break; }
        this.warn('');
      } catch { this.extra = { ...more, ...this.extra }; this.warn('Your last changes aren’t saved. I’ll keep trying.'); break; } // the next save tries again
    }
    this.busy = false;
  }

  /** Save the land that is there now, and remember this other one as the land before it. */
  swap(before) { return this.save({ [BEFORE]: before }); }
}
