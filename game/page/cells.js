// The sums behind the workbench: which cells a finger drew, and whether they make one thing.

export const SIDE = 11, WATER = 17; // cells along one side, as in core/src/craft/thing.rs, and the one stuff no hand can shape

/** Cells with the numbers the simulator wants (one more than a stuff's place) from a thing people made. A stuff they cooked or mixed becomes what it was first. */
export const cellsOf = thing => Uint8Array.from(thing.cells, s => { if (!s) return 0; const from = thing.kinds[s - 1].from; for (let n = 0; n < 32; n++) if (from >> n & 1) return n === WATER ? 0 : n + 1; return 0; });
/** Which stuffs somebody's land has, given one number a people with a bit for each. */
export const usable = (lands, many) => Array.from({ length: many }, (_, n) => n).filter(n => n !== WATER && lands.some(l => l >> n & 1));
/** Which of the peoples in `alive` have all the stuffs in these cells on their land. Only they can make anything of it. */
export const knowing = (lands, alive, cells) => alive.filter(t => cells.every(s => !s || lands[t] >> s - 1 & 1));
/** The cells on the way from one to another, so a quick finger leaves no gaps. */
export function between([ax, ay], [bx, by]) { const n = Math.max(Math.abs(bx - ax), Math.abs(by - ay), 1); return Array.from({ length: n + 1 }, (_, i) => [Math.round(ax + (bx - ax) * i / n), Math.round(ay + (by - ay) * i / n)]); }

/** Whether all of it hangs together. A cell beside the rest would float in the air. */
export function whole(cells) { const open = [cells.findIndex(Boolean)], seen = new Set(); while (open.length) { const i = open.pop(); if (i < 0 || i >= cells.length || !cells[i] || seen.has(i)) continue; seen.add(i); open.push(i - SIDE, i + SIDE); if (i % SIDE) open.push(i - 1); if (i % SIDE < SIDE - 1) open.push(i + 1); } return seen.size > 0 && seen.size === cells.filter(Boolean).length; }
