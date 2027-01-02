// Your workbench: shape a thing from what lies on their land, cell by cell, and give it to them. What it is for is not yours to say.
import { DOING } from './icons.js';
import { picture, tint } from './things.js';
import * as sheets from './sheets.js';
import * as words from './words.js';
import { SIDE, between, cellsOf, knowing, usable, whole } from './cells.js';

const NONE = -1; // in hand to rub out
let draft = new Uint8Array(SIDE * SIDE), before = [], stuff = 0, purpose = ''; // what was begun stays on the bench until it is given or the bench is used for something else
const cap = s => s[0].toUpperCase() + s.slice(1);
const el = (tag, cls, ...inside) => { const e = document.createElement(tag); if (cls) e.className = cls; e.append(...inside); return e; };

/** Opens the bench. `alive` are the peoples that still live. `give(cells)` is called when the thing is ready, `best` are things people have, to start from.
 *  For a dream, `dream` is { title, about, doing }: then you also say what the thing is for, and `give` gets that as well. */
export function bench(sim, which, alive, best, give, dream) {
  const kinds = sim.stuffs(), lands = sim.lands(which), have = usable(alive.map(t => lands[t]), kinds.length), now = dream?.title ?? ''; if (now !== purpose) { purpose = now; draft = new Uint8Array(SIDE * SIDE); before = []; } draft = draft.map(s => s && have.includes(s - 1) ? s : 0); if (stuff !== NONE && !have.includes(stuff)) stuff = have.includes(10) ? 10 : have[0];
  const board = el('canvas', 'board'), g = board.getContext('2d'), ready = el('button', 'main', dream ? 'Send the dream' : 'Give it to them'); board.width = board.height = 660; board.setAttribute('role', 'img'); board.setAttribute('aria-label', 'What you are shaping, seen from the side');
  const about = el('p'), rgb = s => `rgb(${tint(kinds[s - 1].kinds[0])})`;
  const draw = () => {
    const c = board.width / SIDE, at = (x, y) => x < 0 || y < 0 || x >= SIDE || y >= SIDE ? 0 : draft[y * SIDE + x]; g.clearRect(0, 0, board.width, board.height);
    g.fillStyle = '#d9cfae'; g.fillRect(0, board.height - 6, board.width, 6); g.fillStyle = '#00000014'; for (let y = 0; y < SIDE; y++) for (let x = 0; x < SIDE; x++) { g.beginPath(); g.arc((x + 0.5) * c, (y + 0.5) * c, 3, 0, 7); g.fill(); }
    for (let y = 0; y < SIDE; y++) for (let x = 0; x < SIDE; x++) {
      const s = at(x, y); if (!s) continue; const px = x * c, py = board.height - (y + 1) * c, e = 4; g.fillStyle = rgb(s);
      // Touching cells of one stuff are one piece, and look it. Others have a seam.
      const l = at(x - 1, y) === s ? 0 : e, r = at(x + 1, y) === s ? 0 : e, t = at(x, y + 1) === s ? 0 : e, b = at(x, y - 1) === s ? 0 : e, k = (p, q) => p && q ? c * 0.3 : 0;
      g.beginPath(); g.roundRect(px + l - (l ? 0 : 0.5), py + t - (t ? 0 : 0.5), c - l - r + 1, c - t - b + 1, [k(l, t), k(r, t), k(r, b), k(l, b)]); g.fill(); g.fillStyle = '#ffffff30'; if (t) g.fillRect(px + l + 6, py + t + 5, c - l - r - 12, 7);
    }
    const some = draft.some(Boolean), all = whole(draft); ready.disabled = !all; const know = knowing(lands, alive, draft); about.textContent = some && !all ? 'Part of it hangs in the air. Join it up with the rest.' : !know.length ? 'No people has all of this on its land, so nobody could make it again.' : know.length < alive.length ? `Only ${words.list(know.map(words.tribe))} can make sense of it: the others lack some of this on their land.` : dream?.about ?? 'Draw it from the side. They will guess for themselves what it is good for.'; undo.disabled = !before.length;
  };
  const keep = () => { before.push(draft.slice()); before = before.slice(-40); };
  const undo = el('button', 'edge', 'Undo'), clear = el('button', 'edge', 'Clear'); undo.onclick = () => { draft = before.pop() ?? draft; draw(); }; clear.onclick = () => { keep(); draft = new Uint8Array(SIDE * SIDE); draw(); };
  let was = null, puts = 0, tapped = null; const cell = e => { const r = board.getBoundingClientRect(); return [Math.floor((e.clientX - r.left) / r.width * SIDE), SIDE - 1 - Math.floor((e.clientY - r.top) / r.height * SIDE)]; };
  const stroke = e => { const now = cell(e); for (const [x, y] of between(was ?? now, now)) if (x >= 0 && y >= 0 && x < SIDE && y < SIDE) draft[y * SIDE + x] = puts; was = now; draw(); };
  // A single tap on a cell of the stuff in hand takes it away again. A line may start from one.
  board.onpointerdown = e => { board.setPointerCapture(e.pointerId); keep(); const [x, y] = cell(e); puts = stuff + 1; tapped = draft[y * SIDE + x] === puts ? [x, y] : null; was = null; stroke(e); }; board.onpointermove = e => { if (!was) return; stroke(e); if (tapped && (was[0] !== tapped[0] || was[1] !== tapped[1])) tapped = null; }; board.onpointerup = board.onpointercancel = () => { if (was && tapped) { draft[tapped[1] * SIDE + tapped[0]] = 0; draw(); } was = tapped = null; };
  // Without a pointer: the arrows walk from cell to cell, the space bar puts the stuff there or takes it away.
  board.tabIndex = 0; let key = null; board.onkeydown = e => { const step = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] }[e.key]; if (!step && e.key !== ' ') return; e.preventDefault(); key ??= [5, 0]; if (step) key = key.map((v, i) => Math.max(0, Math.min(SIDE - 1, v + step[i]))); else { keep(); const i = key[1] * SIDE + key[0]; draft[i] = draft[i] === stuff + 1 ? 0 : stuff + 1; } draw(); const c = board.width / SIDE; g.strokeStyle = '#15333b'; g.lineWidth = 5; g.strokeRect(key[0] * c + 3, board.height - (key[1] + 1) * c + 3, c - 6, c - 6); };
  const colours = el('div', 'stuffs', ...[...have, NONE].map(n => { const b = el('button', 'edge', n === NONE ? 'rub out' : words.STUFFS[n]), dot = el('span', n === NONE ? 'dot none' : 'dot'); if (n !== NONE) dot.style.background = rgb(n + 1); b.prepend(dot); b.setAttribute('aria-pressed', n === stuff); b.onclick = () => { stuff = n; for (const o of colours.children) o.setAttribute('aria-pressed', o === b); }; return b; }));
  const start = best.length ? el('div', 'starts', el('span', 'soft', 'Change one of theirs, or draw your own:'), ...best.map(({ thing, label }) => { const c = el('canvas', 'pic'), b = el('button', '', c); c.width = c.height = 120; picture(c, thing); b.setAttribute('aria-label', label); b.onclick = () => { keep(); draft = cellsOf(thing); draw(); }; return b; })) : '';
  let doing = dream?.doing ?? 0; const label = el('p', 'soft'), says = () => { label.textContent = `The dream shows it ${words.DOINGS[doing].plain}.`; }; says();
  const uses = dream ? el('div', 'uses', ...words.DOINGS.map((D, d) => { const b = el('button', 'edge'); b.innerHTML = DOING[d]; b.setAttribute('aria-label', cap(D.short)); b.setAttribute('aria-pressed', d === doing); b.onclick = () => { doing = d; says(); for (const o of uses.children) o.setAttribute('aria-pressed', o === b); }; return b; })) : '';
  ready.onclick = () => { const cells = draft.slice(); draft = new Uint8Array(SIDE * SIDE); before = []; sheets.close(); give(cells, doing); };
  sheets.open(dream?.title ?? 'Shape a thing for them', [about, uses, dream ? label : '', start, colours, board, el('div', 'acts', undo, clear, ready)]); draw();
}
