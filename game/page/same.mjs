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
  sim.pass(1);
}
if (out) fs.writeFileSync(out, sim.save());
console.log(sim.digest(LIVE));
