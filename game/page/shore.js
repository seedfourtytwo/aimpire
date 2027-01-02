// The land across the water: where it is, and who lives there. Nobody on the land knows of it until somebody gets there.
const OUT = 42; // metres from the middle, along either side, where the other shore begins, as SHORE in calls.js

export const beyond = at => Math.max(Math.abs(at[0]), Math.abs(at[1])) > OUT;

/** The middle of the other shore as [x, z], or null where there is none. `land` as world.js tells it. */
export function shore({ side, gap, heights }) {
  let n = 0, x = 0, z = 0; const half = (side - 1) * gap / 2; for (let i = 0; i < heights.length; i++) { const at = [i % side * gap - half, Math.floor(i / side) * gap - half]; if (heights[i] > 0.3 && beyond(at)) { n++; x += at[0]; z += at[1]; } }
  return n > 8 ? [x / n, z / n] : null;
}

/** News of it, in the first days and only once, so that you know what the sea may one day bring. `settled`: whether anybody lives there. */
export const glimpse = (at, day, settled) => at && !settled && day >= 3 && day < 9 ? [{ key: 'glimpse', at, near: 46, worth: 13, text: ['There is land across the water.', ' Nobody here knows of it. Only the wind could take somebody there. Tap to see it.'] }] : [];
