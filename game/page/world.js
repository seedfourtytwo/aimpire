// The page's only way to the simulator. Turns plain numbers and bytes into something pleasant to use.

export const LIVE = 0, REPLAY = 1, STEPS_PER_SECOND = 60;
const mm = metres => Math.round(metres * 1000);

export async function openSimulator(bytes) {
  const { instance: { exports: sim } } = await WebAssembly.instantiate(bytes);
  const read = length => new Uint8Array(sim.memory.buffer, sim.buffer(), length).slice();
  const reals = length => new Float32Array(read(length).buffer);
  return {
    begin: seed => sim.begin(seed),
    pass: steps => sim.pass(steps),
    lift: thing => sim.act(0, thing, 0, 0),
    carry: ([x, y, z]) => sim.act(1, mm(x), mm(y), mm(z)),
    holding: () => sim.holding() === 1,
    drop: () => sim.act(2, 0, 0, 0),
    stone: ([x, y, z]) => sim.act(3, mm(x), mm(y), mm(z)),
    save: () => read(sim.save_world()),
    /** False if these bytes are damaged or from a version with other rules. */
    open(save) { const at = sim.room(save.length); /* first: this can move the memory */ new Uint8Array(sim.memory.buffer, at, save.length).set(save); return sim.open_world() === 1; },
    replayBegin: () => sim.replay_begin(),
    /** False once the replay has reached the end. */
    replayPass: steps => sim.replay_pass(steps) === 1,
    step: which => sim.step(which),
    deeds: which => sim.deeds(which),
    digest: which => BigInt.asUintN(64, sim.digest(which)).toString(16).padStart(16, '0'),
    things: which => sim.things(which),
    land: which => ({ side: sim.land_side(), heights: reals(sim.land_heights(which)) }),
    shape(which, thing) { const all = reals(sim.thing_shape(which, thing)); return { shade: all[0], corners: all.subarray(1) }; },
    poses: which => reals(sim.poses(which)),
  };
}
