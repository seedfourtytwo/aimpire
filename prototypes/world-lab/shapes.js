// Ways to lay cells out by hand, for checks and the page. Rows are written top first; a letter is one cell, upper and lower case or a digit are different pieces.
/** grid(['..a', 'bbb'], { a: [stuff, piece], b: [stuff, piece] }) gives { m, p } on an S by S grid. */
export function grid(rows, key, S = 11) { const o = { m: new Uint8Array(S * S), p: new Uint8Array(S * S) }; rows.forEach((r, k) => [...r].forEach((c, x) => { if (key[c]) { const i = (rows.length - 1 - k) * S + x; [o.m[i], o.p[i]] = key[c]; } })); return o; }
export const bar = (len, thick, k = 1, S = 11) => grid(Array(thick).fill('a'.repeat(len)), { a: [k, 1] }, S);
