// The same as `lab each`: lands nobody touches, one fingerprint each.
import fs from 'node:fs';
import { openSimulator, LIVE } from './world.js';
const [seeds, steps] = process.argv.slice(2).map(Number), wasm = fs.readFileSync(new URL('../target/wasm32-unknown-unknown/release/aimpire_web.wasm', import.meta.url)), sim = await openSimulator(wasm);
for (let n = 1; n <= seeds; n++) { sim.begin(Number(BigInt(n) * 2654435761n % 4294967291n)); sim.pass(steps); console.log(sim.digest(LIVE)); }
