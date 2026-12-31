// The page's only way to the simulator. Turns plain numbers and bytes into something pleasant to use.

export const LIVE = 0, REPLAY = 1, STEPS_PER_SECOND = 60;
const COVER = ['pool', 'damp', 'snow', 'plant', 'dead', 'ash', 'fire', 'lava', 'flow', 'sandy', 'bed'], EVENTS = ['storm', 'flood', 'drought', 'wildfire', 'slide', 'frost', 'quake', 'lava'];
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
    land: which => ({ side: sim.land_side(), gap: sim.land_gap(), heights: reals(sim.land_heights(which)) }),
    shaped: which => sim.land_shaped(which),
    day: which => sim.day(which),
    /** One list a kind, one number a cell. */
    cover(which) { const all = reals(sim.land_cover(which)), n = all.length / COVER.length; return Object.fromEntries(COVER.map((k, i) => [k, all.subarray(i * n, i * n + n)])); },
    sky(which) { const [heat, cloud, rain, windX, windZ, bolt, shake, year] = reals(sim.sky(which)); return { heat, cloud, rain, windX, windZ, bolt, shake, year }; },
    news(which) { const all = reals(sim.news(which)), out = []; for (let i = 0; i < all.length; i += 3) out.push({ day: all[i], what: EVENTS[all[i + 1]], size: all[i + 2] }); return out; },
    shape(which, thing) { const all = reals(sim.thing_shape(which, thing)); return { shade: all[0], corners: all.subarray(1) }; },
    /** Animals: { id, kind, x, z, way, size }. Remains: { x, z, flesh, bone }. */
    beasts(which) { const a = reals(sim.beasts(which)), out = []; for (let i = 0; i < a.length; i += 6) out.push({ id: a[i], kind: a[i + 1], x: a[i + 2], z: a[i + 3], way: a[i + 4], size: a[i + 5] }); return out; },
    remains(which) { const a = reals(sim.remains(which)), out = []; for (let i = 0; i < a.length; i += 4) out.push({ x: a[i], z: a[i + 1], flesh: a[i + 2], bone: a[i + 3] }); return out; },
    poses: which => reals(sim.poses(which)),
  };
}
