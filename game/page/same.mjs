// Plays the same script as `lab script` in the browser's version of the simulator, saves and reopens halfway,
// and prints the fingerprint. With a third argument, also writes the save there, for `lab replay`.
import fs from 'node:fs';
import { openSimulator, LIVE } from './world.js';
const [seed, steps] = process.argv.slice(2, 4).map(Number), out = process.argv[4];
const wasm = fs.readFileSync(new URL('../target/wasm32-unknown-unknown/release/aimpire_web.wasm', import.meta.url));
let sim = await openSimulator(wasm);
sim.begin(seed);
for (let s = 0; s < steps; s++) {
  if (s === Math.floor(steps / 2)) { const save = sim.save(); sim = await openSimulator(wasm); if (!sim.open(save)) throw Error('its own save did not open'); }
  const m = s % 90;
  if (m === 5) sim.stone([(s * 37) % 9000, 9000, (s * 53) % 9000 - 4000].map(v => v / 1000));
  else if (m === 20) sim.lift(Math.floor(s / 90) % 16);
  else if (m > 20 && m <= 60) sim.carry([m * 180 - 8000, 5000, 1500].map(v => v / 1000));
  else if (m === 61) sim.drop();
  if (m === 70) { const all = sim.folk(LIVE); if (all.length) sim.praise(all[Math.floor(s / 90) % all.length].id, s % 180 < 90 ? 800 : -800); }
  if (m === 72 && s % 270 < 90) { const p = sim.folk(LIVE)[Math.floor(s / 270) % 9]; if (p) sim.holdPerson(p.id); }
  if (m === 72 && s % 270 >= 90) { const b = sim.beasts(LIVE)[Math.floor(s / 90) % 20]; if (b) sim.holdBeast(b.id); }
  if (m > 72 && m < 86) sim.carry([(m - 80) * 900, 3000 + s % 3600 * 2, 2500].map(v => v / 1000));
  if (m === 86) sim.drop();
  if (m === 88) { const all = sim.folk(LIVE); if (all.length) { const who = all[Math.floor(s / 90) % all.length].id; sim.heal(who); sim.carve(Math.floor(s / 90) % 16, who); } }
  if (m === 87) sim.carveWord([(s * 13) % 30000 - 15000, (s * 7) % 30000 - 15000].map(v => v / 1000), s % 3600);
  if (m === 89) sim[['rain', 'grow', 'bolt'][Math.floor(s / 90) % 3]]([(s * 71) % 40000 - 20000, (s * 29) % 40000 - 20000].map(v => v / 1000));
  sim.pass(1);
}
if (out) fs.writeFileSync(out, sim.save());
console.log(sim.digest(LIVE));
