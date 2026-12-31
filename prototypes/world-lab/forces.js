// FORCES. Objects are grids of small cells (m = stuff number, 0 is nothing; p = piece number), the same as in ../open-workshop. Here the cells really move.
// Written in: gravity, touch, rubbing, and joints that stretch, give and snap. Not written in: levers, springs, bows, throwing, hammering. Those are what the above adds up to.
// Real units: metres, kilograms, seconds, newtons. One cell is 3 cm. Joints and touches are plain springs stepped 10,000 times a second; mechanics() keeps every stuff soft enough for that.
export const SIDE = 0.03, STEP = 1 / 10000; const AREA = SIDE * SIDE, HALF = SIDE / 2, MOST = 1.8e7, SPIN = 1.5, clamp = (v, a, b) => v < a ? a : v > b ? b : v;

/** What the forces need per stuff, from matter.js cell(). Everything is about ten times weaker and springier than a 3 cm bar on Earth, as if it were thin: so bare hands can bend and break things, and you can see it. */
export function mechanics(c) { const strong = c.pull * c.pull * 6e4, far = 0.008 + 0.09 * c.bend, mass = c.weight * 1000 * AREA * SIDE; return { mass, strong, stiff: Math.min(mass * MOST, strong * AREA * 0.5 / (far * SIDE)), gives: c.gives > 0.15 ? c.gives : 0, dent: c.hard * c.hard * 6e5 + 5e4, frail: clamp(1.1 - (c.tough ?? 0.3) * 1.3, 0.05, 1), grip: (c.grip / 4) ** 2 * 4e5 }; }

export function makeWorld({ gravity = 1, rub = 0.55 } = {}) { return { g: 9.81 * gravity, rub, n: 0, x: [], y: [], a: [], vx: [], vy: [], w: [], im: [], ii: [], stuff: [], piece: [], thing: [], hurt: [], joints: [], pair: new Set(), hands: [], t: 0, k: 0, things: 0, work: 0, news: [], near: [], stale: true }; }
/** Put an object in the world, its grid corner at (X, Y) metres. table[k] = mechanics of stuff k. Returns the world number of each grid cell. */
export function add(W, o, table, X = 0, Y = 0, { S = 11, fixed = false } = {}) {
  const at = new Map(), T = W.things++; for (let i = 0; i < o.m.length; i++) if (o.m[i]) { const k = W.n++, q = table[o.m[i]]; at.set(i, k); W.x.push(X + (i % S + 0.5) * SIDE); W.y.push(Y + (Math.floor(i / S) + 0.5) * SIDE); W.a.push(0); W.vx.push(0); W.vy.push(0); W.w.push(0); W.im.push(fixed ? 0 : 1 / q.mass); W.ii.push(fixed ? 0 : SPIN / (q.mass * AREA)); W.stuff.push(q); W.piece.push(T * 256 + o.p[i]); W.thing.push(T); W.hurt.push(0); } W.stale = true;
  for (const [i, a] of at) for (const [j, dx, dy] of [[i + 1, 1, 0], [i + S, 0, 1]]) { if (dx && i % S === S - 1 || !at.has(j)) continue; const b = at.get(j), A = W.stuff[a], C = W.stuff[b], one = W.piece[a] === W.piece[b], strong = one ? Math.min(A.strong, C.strong) : Math.max(A.grip, C.grip); if (strong < 3e3) continue;
    const stiff = 1 / (0.5 / A.stiff + 0.5 / C.stiff); W.pair.add(a * 65536 + b); W.joints.push({ a, b, dx, dy, strong, soft: 1 / (one ? stiff : Math.min(stiff, strong * AREA * 0.5 / (0.03 * SIDE))), gives: one ? Math.min(A.gives, C.gives) : 0, bent: 0, off: [0, 0, 0, 0], one, load: 0 }); }
  return at;
}
/** A hand: it drags a cell towards path(t) = [x, y] with at most `force` newtons, or pushes steadily if `push` = [fx, fy]. until = when it lets go. */
export const hand = (W, cell, how) => { const h = { cell, force: 300, until: Infinity, ...how }; W.hands.push(h); return h; };
/** Motion, height and what is stored in bent joints, in joules. */
export function energy(W) { let e = 0; for (let i = 0; i < W.n; i++) if (W.im[i]) e += 0.5 * (W.vx[i] ** 2 + W.vy[i] ** 2) / W.im[i] + 0.5 * W.w[i] ** 2 / W.ii[i] + W.g * W.y[i] / W.im[i]; for (const j of W.joints) for (let c = 0; c < 2; c++) { const [dx, dy] = gap(W, j, c); e += 0.5 * (dx * dx + dy * dy) / j.soft; } return e; }
function ends(W, j, c) { const s = c ? HALF : -HALF, ax = j.dx * HALF + j.dy * s, ay = j.dy * HALF + j.dx * s, bx = -j.dx * HALF + j.dy * s, by = -j.dy * HALF + j.dx * s, ca = Math.cos(W.a[j.a]), sa = Math.sin(W.a[j.a]), cb = Math.cos(W.a[j.b]), sb = Math.sin(W.a[j.b]), X = ax + j.off[c * 2], Y = ay + j.off[c * 2 + 1]; return [X * ca - Y * sa, X * sa + Y * ca, bx * cb - by * sb, bx * sb + by * cb, ca, sa]; }
function gap(W, j, c) { const [ax, ay, bx, by] = ends(W, j, c); return [W.x[j.b] + bx - W.x[j.a] - ax, W.y[j.b] + by - W.y[j.a] - ay]; }

/** One small step of time: add up every force, then move. */
export function step(W, h = STEP) {
  const { x, y, a, vx, vy, w, im, ii, stuff, hurt } = W, n = W.n; if (!W.fx || W.fx.length !== n) { W.fx = new Float64Array(n); W.fy = new Float64Array(n); W.tq = new Float64Array(n); } const { fx, fy, tq } = W; fx.fill(0); fy.fill(0); tq.fill(0); W.t += h; W.k++;
  for (const H of W.hands) { H.now = null; if (W.t > H.until) continue; const i = H.cell; let X, Y; if (H.push) [X, Y] = H.push; else { const [tx, ty] = H.path(W.t), k = H.force / 0.02, c = 2 * Math.sqrt(k * 0.1); X = (tx - x[i]) * k - vx[i] * c; Y = (ty - y[i]) * k - vy[i] * c; const f = Math.hypot(X, Y); if (f > H.force) { X *= H.force / f; Y *= H.force / f; } } fx[i] += X; fy[i] += Y; H.now = [X, Y]; }
  // Joints: two springs per shared side, so a joint resists pulling, shearing and bending.
  let broke = false; for (const j of W.joints) { const A = j.a, C = j.b, o = j.off, k = 1 / j.soft, damp = k * 2.5e-5, ca = Math.cos(a[A]), sa = Math.sin(a[A]), cb = Math.cos(a[C]), sb = Math.sin(a[C]), nx = j.dx * ca - j.dy * sa, ny = j.dx * sa + j.dy * ca; let worst = 0;
    for (let c = 0; c < 2; c++) { const s = c ? HALF : -HALF, X = j.dx * HALF + j.dy * s + o[c * 2], Y = j.dy * HALF + j.dx * s + o[c * 2 + 1], U = -j.dx * HALF + j.dy * s, V = -j.dy * HALF + j.dx * s, ax = X * ca - Y * sa, ay = X * sa + Y * ca, bx = U * cb - V * sb, by = U * sb + V * cb, dx = x[C] + bx - x[A] - ax, dy = y[C] + by - y[A] - ay;
      const Fx = k * dx + damp * (vx[C] - w[C] * by - vx[A] + w[A] * ay), Fy = k * dy + damp * (vy[C] + w[C] * bx - vy[A] - w[A] * ax); fx[A] += Fx; fy[A] += Fy; tq[A] += ax * Fy - ay * Fx; fx[C] -= Fx; fy[C] -= Fy; tq[C] -= bx * Fy - by * Fx;
      const pull = k * (dx * nx + dy * ny), side = k * Math.abs(dy * nx - dx * ny), stress = ((pull > 0 ? pull : -pull / 8) + side * 0.5) / (AREA * 0.5); if (stress > worst) worst = stress; // things are far stronger squeezed than pulled
      if (j.gives && stress > j.strong * 0.5) { const q = (1 - j.strong * 0.5 / stress) * 0.05; o[c * 2] += (dx * ca + dy * sa) * q; o[c * 2 + 1] += (-dx * sa + dy * ca) * q; j.bent += Math.hypot(dx, dy) * q / SIDE; } }
    j.load = worst / j.strong; const weak = 1 - 0.9 * Math.max(hurt[A] * stuff[A].frail, hurt[C] * stuff[C].frail); if (j.load > weak * (j.gives ? 1.6 : 1) || j.bent > 0.15 + j.gives * 1.2) { j.gone = true; broke = true; W.stale = true; W.news.push({ t: W.t, id: j.one ? 'snap' : 'loose', a: A, b: C }); W.pair.delete(A * 65536 + C); } }
  if (broke) W.joints = W.joints.filter(j => !j.gone);
  touch(W, h);
  for (let i = 0; i < n; i++) if (im[i]) { vx[i] += h * fx[i] * im[i]; vy[i] += h * (fy[i] * im[i] - W.g); w[i] += h * tq[i] * ii[i]; x[i] += h * vx[i]; y[i] += h * vy[i]; a[i] += h * w[i]; }
  for (const H of W.hands) if (H.now) W.work += h * (H.now[0] * vx[H.cell] + H.now[1] * vy[H.cell]);
}
/** Which cells are close enough to touch soon. Looked up again only when something may have moved far enough. */
function neighbours(W) { const { x, y, im, vx, vy } = W, n = W.n, R = SIDE * 1.4, grid = new Map(), old = new Map(W.near.map(c => [c.i * 65536 + c.j, c])), list = []; let fast = 0.5; const key = (i, dx, dy) => (Math.floor(x[i] / R) + dx + 5000) * 20000 + Math.floor(y[i] / R) + dy + 5000, put = (i, j) => list.push(old.get(i * 65536 + j) || { i, j, s: 0 }); for (let i = 0; i < n; i++) { fast = Math.max(fast, Math.hypot(vx[i], vy[i])); const k = key(i, 0, 0), l = grid.get(k); if (l) l.push(i); else grid.set(k, [i]); if (y[i] < R && im[i]) put(i, 65535); }
  for (let i = 0; i < n; i++) for (let dx = -1; dx < 2; dx++) for (let dy = -1; dy < 2; dy++) for (const j of grid.get(key(i, dx, dy)) || []) if (j > i && (im[i] || im[j]) && Math.hypot(x[i] - x[j], y[i] - y[j]) < R && !W.pair.has(i * 65536 + j)) put(i, j); W.near = list; W.stale = false; W.look = W.k + Math.max(1, Math.floor(SIDE * 0.15 / (fast * 1.5 * STEP))); }
/** Cells push back when they touch, and rub until pushed too hard. A hard thing pressed on a softer one dents it, and what is dented and frail breaks sooner. */
function touch(W, h) {
  if (W.stale || W.k >= W.look) neighbours(W); const { x, y, vx, vy, w, im, stuff, fx, fy, tq, hurt } = W;
  for (const c of W.near) { const i = c.i, G = c.j === 65535, j = c.j; let nx = 0, ny = 1, d = y[i] + HALF; if (!G) { nx = x[i] - x[j]; ny = y[i] - y[j]; d = Math.sqrt(nx * nx + ny * ny) || 1e-9; nx /= d; ny /= d; } const deep = SIDE - d; if (deep <= 0) { c.s = 0; continue; }
    const A = stuff[i], B = G ? A : stuff[j], k = 0.5 * Math.min(A.stiff, B.stiff), m = 1 / (im[i] + (G ? 0 : im[j]) || 1), cd = 1.1 * Math.sqrt(k * m), ux = vx[i] - (G ? 0 : vx[j]), uy = vy[i] - (G ? 0 : vy[j]), N = Math.max(0, k * deep - cd * (ux * nx + uy * ny)), slide = -ux * ny + uy * nx - (w[i] + (G ? 0 : w[j])) * HALF; // N is how hard they press
    c.s += slide * h; const kt = k * 0.5, most = W.rub * N; let F = -kt * c.s - cd * 0.5 * slide; if (F > most || F < -most) { F = clamp(F, -most, most); c.s = -F / kt; } const X = N * nx - F * ny, Y = N * ny + F * nx; fx[i] += X; fy[i] += Y; tq[i] -= F * HALF; if (!G) { fx[j] -= X; fy[j] -= Y; tq[j] -= F * HALF; }
    const press = N / (AREA * 0.12), soft = G || A.dent < B.dent ? i : j, q = stuff[soft]; if (press > q.dent * (G ? 2 : 1)) hurt[soft] = Math.min(1, hurt[soft] + Math.min(0.1, (press / q.dent - 1) * 0.02)); }
}
export function run(W, seconds, each) { const n = Math.round(seconds / STEP); for (let k = 0; k < n; k++) { step(W); each?.(W, k); } return W; }
/** Which cells still hang together with this one. */
export function whole(W, i) { const near = new Map(); for (const j of W.joints) { (near.get(j.a) || near.set(j.a, []).get(j.a)).push(j.b); (near.get(j.b) || near.set(j.b, []).get(j.b)).push(j.a); } const seen = new Set([i]), q = [i]; while (q.length) for (const k of near.get(q.pop()) || []) if (!seen.has(k)) { seen.add(k); q.push(k); } return seen; }
/** Which piece each cell belongs to NOW: 1, 2, 3 and so on. Two halves of a snapped stick get different numbers; glued pieces keep their own. Use this, not the numbers a thing started with, when handing pieces back. */
export function pieces(W) { const id = Array(W.n).fill(0), near = Array.from({ length: W.n }, () => []); for (const j of W.joints) if (j.one) { near[j.a].push(j.b); near[j.b].push(j.a); } let k = 0; for (let i = 0; i < W.n; i++) if (!id[i]) { id[i] = ++k; const q = [i]; while (q.length) for (const b of near[q.pop()]) if (!id[b]) { id[b] = k; q.push(b); } } return id; }
