// What a land lives through while you are away: a day for every hour, never a winter, and never on while a people is dying. So there is
// something to come back to, and nothing you would have wanted to prevent happened behind your back.
import { place, since } from './chronicle.js';
import * as winter from './winter.js';
import * as words from './words.js';

const HOUR = 3600e3, MOST = 10, DAY = 14400, PART = 720, LEFT = 'first-land-left', SPOT = 'first-land-view'; // days at most, steps in a day, steps done between two looks at the clock
const ask = (f, other) => { try { return f(); } catch { return other; } }; // a browser that keeps nothing

/** Remember that you were here just now, with which land. */
export const note = (now = Date.now()) => ask(() => localStorage.setItem(LEFT, String(now)));
/** Where you were looking, on which land, so that you come back to the same spot. */
export const keepView = (seed, { x, z }, far) => ask(() => localStorage.setItem(SPOT, JSON.stringify([seed, x, z, far].map(v => Math.round(v * 10) / 10))));
export const view = seed => { const at = ask(() => JSON.parse(localStorage.getItem(SPOT)), null); return Array.isArray(at) && at.length === 4 && at.every(Number.isFinite) && at[0] === seed ? at.slice(1) : null; };
/** Days that pass for the time since you were last here. */
export const due = (now = Date.now(), last = ask(() => +localStorage.getItem(LEFT), 0)) => last > 0 && now > last ? Math.min(MOST, Math.floor((now - last) / HOUR)) : 0;

/** Why time waits for you, or nothing if it may go on. */
export function waits(sim) {
  const folk = sim.folk(0), w = winter.when(sim, 0); if (!folk.length) return 'gone'; if (w.winter || w.to < 2) return 'winter';
  return sim.homes(0).some((_, t) => { const own = folk.filter(p => p.tribe === t && !p.carried), weak = own.filter(p => p.strength < 0.6).length; return weak && weak * 3 >= own.length; }) ? 'danger' : null;
}

/** Lets up to `days` pass and says what happened, or nothing if nothing could. `rest` gives the screen a moment, `most` is how long it may take in milliseconds. */
export async function live(sim, days, rest = () => new Promise(r => setTimeout(r)), most = 9000) {
  const last = place(sim.tales(0)), from = sim.step(0), began = performance.now(); let why = null, part = began;
  for (let left = days * DAY; left > 0 && performance.now() - began < most; left -= PART) {
    if (left % DAY === 0 && (why = waits(sim))) break; sim.pass(PART); if (performance.now() - part > 30) { await rest((sim.step(0) - from) / DAY); part = performance.now(); }
  }
  const n = Math.round((sim.step(0) - from) / DAY); if (!n) return ''; // Only what came after you left, not what you did on the same day
  return `While you were away, they lived on. ${words.meanwhile(since(sim.tales(0), last), n)}${{ winter: ' Winter comes now. They did not go into it without you.', danger: ' Then things went badly, so time waited for you.' }[why] ?? ''}`;
}
