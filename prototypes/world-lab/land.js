// THE LAND. Weather, water, soil, plants and fire on a small grid, one day at a time. Nothing here schedules a flood, a drought or a wildfire:
// they are names a watcher gives (see watch()) to what heat, water, wind and gravity did. Settings: 1 is like Earth unless noted.
import { rng } from './blocks.js';
export const DIALS = {
  warmth: { name: 'Warmth', min: -10, max: 12, start: 0, unit: '°', says: 'Degrees warmer or colder than a mild coast.' },
  rain: { name: 'Rain', min: 0.3, max: 2.5, start: 1, unit: '×', says: 'How much water the sea gives to the air.' },
  seasons: { name: 'Seasons', min: 0, max: 2, start: 1, unit: '×', says: 'How far summer and winter lie apart.' },
  gravity: { name: 'Gravity', min: 0.4, max: 2, start: 1, unit: '×', says: 'Water runs faster and slopes slide sooner when it is high.' },
  temper: { name: 'Temper', min: 0, max: 2.5, start: 1, unit: '×', says: 'How wildly the weather swings.' },
  fire: { name: 'Fire below', min: 0, max: 3, start: 1, unit: '×', says: 'How restless the ground is: quakes and lava.' },
};
export const YEAR = 120, N = 40; // days in a year, cells on a side
const clamp = (v, a = 0, b = 1) => v < a ? a : v > b ? b : v, NEAR = [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [-1, -1], [1, -1], [-1, 1]];

export function makeLand(seed = 1, dials = {}) {
  const d = Object.fromEntries(Object.entries(DIALS).map(([k, v]) => [k, dials[k] ?? v.start])), r = rng(seed * 7919 + 13), F = () => new Float32Array(N * N);
  const L = { seed, d, r, day: 0, high: F(), soil: F(), damp: F(), pool: F(), plant: F(), snow: F(), ash: F(), fire: F(), flow: F(), dead: F(), lava: F(), wetDays: 0, T: 15, mood: 0, warm: 0, wind: [1, 0], raining: 0, cloud: 0, strain: 0, magma: 0, news: [], stats: {}, vent: 0, order: null, load: F() };
  const waves = Array.from({ length: 14 }, (_, i) => [(r() - 0.5) * (0.12 + i * 0.05), (r() - 0.5) * (0.12 + i * 0.05), r() * 6.3, 1 / (1 + i * 0.55)]);
  let top = -9; for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) { const i = y * N + x, dx = (x - N / 2 + 0.5) / (N / 2), dy = (y - N / 2 + 0.5) / (N / 2), e = dx * dx + dy * dy; let h = 0; for (const [a, b, c, k] of waves) h += Math.sin(a * x * 2 + b * y * 2 + c) * k; L.high[i] = (1 - e * 1.35) * 9 + h * 2.3 * (1 - e * 0.5) - 2; if (L.high[i] > top) { top = L.high[i]; L.vent = i; } }
  for (let i = 0; i < N * N; i++) { L.high[i] *= 16 / Math.max(6, top); if (L.high[i] > 0) { L.soil[i] = clamp(1.4 - L.high[i] * 0.05, 0.3, 1.4); L.damp[i] = 0.5; L.plant[i] = 0.6 * clamp(1.2 - L.high[i] / 16); } }
  sortLand(L); return L;
}
const ground = (L, i) => L.high[i] + L.soil[i];
function sortLand(L) { L.order = Uint16Array.from({ length: N * N }, (_, i) => i).filter(i => L.high[i] > 0).sort((a, b) => ground(L, b) - ground(L, a)); }
/** The lowest neighbour and how far down it is. */
function down(L, i) { const x = i % N, y = i / N | 0; let best = -1, drop = 0; for (const [a, b] of NEAR) { const X = x + a, Y = y + b; if (X < 0 || Y < 0 || X >= N || Y >= N) continue; const j = Y * N + X, g = (ground(L, i) + L.pool[i] - Math.max(0, ground(L, j)) - L.pool[j]) / (a && b ? 1.41 : 1); if (g > drop) { drop = g; best = j; } } return [best, drop]; }

// The day, law by law. To add one, add a function to DAY.
export const DAY = {
  /** Sun and seasons. A slow drift in sea warmth and a restless daily swing decide how dry or wet it is. */
  sky(L) { const { d, r } = L, a = L.day / YEAR * 6.283; L.warm += -L.warm * 0.012 + (r() - 0.5) * 0.24 * d.temper; L.mood += (-L.mood * 0.14) + (r() - 0.5) * 0.62 * Math.sqrt(d.temper + 0.05); L.sun = 1 + 0.45 * d.seasons * Math.sin(a);
    L.T = 14 + d.warmth + 9 * d.seasons * Math.sin(a - 0.4) - L.cloud * 2.5 + L.warm * 1.5 + (r() - 0.5) * 5; const t = Math.atan2(L.wind[1], L.wind[0]) + (r() - 0.5) * 0.7, v = 0.3 + Math.abs(L.mood) * 0.9 + r() * 0.5 * d.temper; L.wind = [Math.cos(t) * v, Math.sin(t) * v];
    L.cloud = clamp(0.47 + (r() - 0.5) * 0.36 + L.mood * 0.3 + L.warm * 0.2 + 0.08 * Math.sin(a + 3)); L.raining = Math.max(0, L.cloud - 0.5) ** 1.4 * 0.62 * d.rain * (1 + clamp((L.T - 5) / 25) * 0.8) * (0.4 + r() * 1.5); },
  /** Air pushed uphill drops its water, so the side facing the wind is green. Cold turns rain to snow. */
  rain(L) { const [wx, wy] = L.wind; for (const i of L.order) { const x = i % N, y = i / N | 0, X = clamp(Math.round(x - wx * 2), 0, N - 1), Y = clamp(Math.round(y - wy * 2), 0, N - 1), lift = clamp((L.high[i] - Math.max(0, L.high[Y * N + X])) / 5, -0.6, 1.2), T = L.T - L.high[i] * 0.6, w = L.raining * (1 + lift); if (T < 0) L.snow[i] += w; else L.pool[i] += w; if (T > 1 && L.snow[i] > 0) { const m = Math.min(L.snow[i], 0.03 * T); L.snow[i] -= m; L.pool[i] += m; } } },
  /** Gravity pulls water down. Roots and soil drink first; what is left runs off, carries soil and floods the low ground. */
  water(L) { const { d, flow, pool, damp, soil, plant, load } = L, g = Math.sqrt(d.gravity); flow.fill(0); load.fill(0);
    for (const i of L.order) { const room = Math.max(0, soil[i] - damp[i]), take = Math.min(pool[i], room, 0.05 + 0.3 * plant[i] * soil[i]); damp[i] += take; pool[i] -= take; const [j, drop] = down(L, i); if (j < 0) continue; const run = Math.min(pool[i], (0.25 + drop * 0.35) * g * pool[i]); pool[i] -= run; flow[i] += run; if (L.high[j] > 0) pool[j] += run; const bite = Math.min(soil[i] * 0.02, 0.006 * run * Math.min(drop, 2) * g * (1 - 0.94 * clamp(plant[i] * 1.6))); soil[i] -= bite; if (L.high[j] > 0) soil[j] += bite; L.lost = (L.lost || 0) + bite; soil[i] += 0.000012 * plant[i]; }
    for (const i of L.order) { const dryOut = 0.0135 * L.sun * clamp((L.T - L.high[i] * 0.5 + 3) / 18, 0, 1.8) * (1 - L.cloud * 0.6); pool[i] = Math.max(0, pool[i] - dryOut); damp[i] = Math.max(0, Math.min(soil[i], damp[i] * 0.997 - dryOut * (0.3 + 0.55 * plant[i]))); } },
  /** Plants need warmth, water and soil. Ash feeds them. */
  growth(L) { for (const i of L.order) { const T = L.T - L.high[i] * 0.7, wet = L.damp[i] / Math.max(0.05, L.soil[i]), p = L.plant[i], food = Math.min(1, L.soil[i] * 1.2) * (1 + L.ash[i]); if (L.pool[i] > 0.5) L.plant[i] -= 0.03 * p; else if (wet > 0.12 && T > 4) L.plant[i] += 0.03 * (p + 0.015) * (1 - p / clamp(food, 0.05, 1.2)) * clamp(wet * 2.2) * clamp((T - 4) / 12) * L.sun; else if (wet < 0.05 && T > 8) { L.plant[i] -= 0.018 * p; L.dead[i] += 0.018 * p; } L.plant[i] = clamp(L.plant[i], 0, 1.1); L.dead[i] *= 0.996; L.ash[i] *= 0.992; } },
  /** Lightning comes with warm storms. Fire jumps between dry plants, further with the wind, and leaves ash. */
  fire(L) { const { r, fire, plant, damp, soil, d } = L; if (L.raining > 0.03 && L.T > 12 && r() < 0.16 * d.temper || L.cloud > 0.4 && L.T > 20 && r() < 0.05 * d.temper) { const i = L.order[r() * L.order.length | 0]; L.bolt = i; if (dryAt(L, i) > 0.62 && plant[i] > 0.2) fire[i] = 1; } for (let k = 0; k < 6; k++) { const next = []; for (const i of L.order) if (fire[i] > 0) { const x = i % N, y = i / N | 0; for (const [a, b] of NEAR) { const X = x + a, Y = y + b; if (X < 0 || Y < 0 || X >= N || Y >= N) continue; const j = Y * N + X; if (L.high[j] > 0 && !fire[j] && plant[j] > 0.15 && r() < clamp(dryAt(L, j) - 0.42) * (0.55 + 0.5 * (a * L.wind[0] + b * L.wind[1])) * clamp(1 - L.raining * 12)) next.push(j); } L.ash[i] = clamp(L.ash[i] + plant[i] * 0.4); plant[i] *= 0.45; L.dead[i] *= 0.3; fire[i] -= 0.34; if (plant[i] < 0.08 || fire[i] < 0) fire[i] = 0; } for (const j of next) { fire[j] = 1; L.burnt = (L.burnt || 0) + 1; } } },
  /** Steep, soaked soil without roots lets go. */
  slide(L) { const { d, soil, damp, plant } = L; L.slid = 0; for (const i of L.order) { if (soil[i] < 0.3 || damp[i] < 0.8 * soil[i]) continue; const [j, drop] = down(L, i); if (j < 0) continue; if (drop * d.gravity * (0.6 + damp[i] / soil[i] * 0.6) * (1 + (L.shake || 0)) > 3.5 + 4.2 * clamp(plant[i] * 1.5)) { const m = soil[i] * 0.7; soil[i] -= m; damp[i] *= 0.3; if (L.high[j] > 0) { soil[j] += m; plant[j] *= 0.3; } plant[i] *= 0.15; L.slid++; L.slidAll = (L.slidAll || 0) + 1; } } },
  /** Strain builds in the ground and lets go. Heat builds under the peak and breaks out. */
  below(L) { const { d, r } = L; L.strain += 0.00125 * d.fire * r() * 2; L.magma += 0.00033 * d.fire * r() * 2; L.shake = 0; if (L.strain > 0.35 && r() < L.strain * 0.006) { L.shake = L.strain * 2; L.strain = 0; } if (L.magma > 0.4 && r() < L.magma * 0.004) { L.erupt = 12 + r() * 20 | 0; L.magma = 0; } if (L.erupt > 0) { L.erupt--; let i = L.vent; for (let k = 0; k < 14; k++) { L.lava[i] = 1; L.high[i] += 0.12; L.plant[i] = 0; if (L.fire[i] === 0) for (const [a, b] of NEAR) { const j = i + a + b * N; if (j > 0 && j < N * N && L.plant[j] > 0.2 && L.high[j] > 0) L.fire[j] = 1; } const [j] = down(L, i); if (j < 0 || L.high[j] <= 0 || r() < 0.08) break; i = j; } } for (const i of L.order) { if (L.erupt > 0) L.ash[i] = clamp(L.ash[i] + 0.01); if (L.lava[i] > 0) { L.lava[i] = Math.max(0, L.lava[i] - 0.02); L.soil[i] += 0.0005; } } },
};
const dryAt = (L, i) => 1 - clamp(L.damp[i] / Math.max(0.05, L.soil[i]) * 1.5) + Math.min(0.25, L.dead[i] * 0.6) - (L.snow[i] > 0.02 ? 1 : 0);

/** The watcher. It names what already happened and what can be seen coming; the land never reads these names. */
function watch(L) {
  let flood = 0, dry = 0, burn = 0, plant = 0, soil = 0, snow = 0; const n = L.order.length; for (const i of L.order) { if (L.pool[i] > 0.55) flood++; if (L.damp[i] < 0.14 * L.soil[i]) dry++; if (L.fire[i] > 0) burn++; plant += L.plant[i]; soil += L.soil[i]; if (L.snow[i] > 0.05) snow++; }
  const s = L.stats, S = { flood: flood / n, dry: dry / n, plant: plant / n, soil: soil / n, snow: snow / n, T: L.T, rain: L.raining }; L.dryDays = S.dry > 0.35 ? (L.dryDays || 0) + 1 : Math.max(0, (L.dryDays || 0) - 2);
  const say = (id, on, text, gap = 25) => { if (on && !(L.day - (s[id] ?? -999) < gap)) L.news.push({ day: L.day, id, text }); if (on) s[id] = L.day; };
  if (L.day > 40) { say('flood', S.flood - (L.usual ?? S.flood) > 0.035, 'Flood in the low ground. The mud it leaves is rich.'); say('drought', L.dryDays > 14, 'Drought. Leaves brown, and one spark is enough.', 40); if ((L.burnt || 0) > n * 0.03) { say('wildfire', true, `Wildfire over ${Math.round(L.burnt / n * 100)}% of the land. The ash feeds what grows next.`, 12); L.burnt = 0; } if (!burn) L.burnt = 0; say('slide', L.slid >= 3, 'A slope came down after the rain.', 12); say('storm', Math.hypot(...L.wind) > 1.35 && L.raining > 0.1, 'A storm came in off the sea.', 15); say('frost', S.snow > 0.6 && L.T < -4, 'Snow covers most of the land.', 40); }
  if (L.shake) L.news.push({ day: L.day, id: 'quake', text: 'The ground shook. Loose slopes may follow.' }); if (L.erupt > 0) say('lava', true, 'The mountain opened. Lava runs to the sea and ash falls.', 40); L.usual = L.usual === undefined ? S.flood : L.usual * 0.98 + S.flood * 0.02; L.now = S;
}
/** One day passes. */
export function day(L) { L.day++; L.bolt = -1; for (const k in DAY) DAY[k](L); if (L.day % 30 === 0) sortLand(L); watch(L); return L; }
