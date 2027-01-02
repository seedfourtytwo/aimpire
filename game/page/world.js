// The page's only way to the simulator. Turns plain numbers and bytes into something pleasant to use.

export const LIVE = 0, REPLAY = 1, STEPS_PER_SECOND = 60;
const COVER = ['pool', 'damp', 'snow', 'plant', 'dead', 'ash', 'fire', 'lava', 'flow', 'sandy', 'bed', 'worn'], EVENTS = ['storm', 'flood', 'drought', 'wildfire', 'slide', 'frost', 'quake', 'lava', 'blight', 'seaice', 'veil', 'star'];
/** Who came ashore: `work` is 1 if they founded a home, and then whether it is across the sea, whether another people lives there, whether anybody ever did,
 *  and whether they are back with the people they once left. */
const shore = n => ({ work: n & 1, beyond: !!(n & 2), others: !!(n & 4), before: !!(n & 8), back: !!(n & 16) });
const mm = metres => Math.round(metres * 1000);

/** Its stuffs, and 121 cells that say which one is there, 0 for none. */
function thing(a) {
  if (!a.length) return null; const kinds = Array.from({ length: a[0] }, (_, k) => { const at = 1 + k * 15; return { of: a.slice(at, at + 12), cooked: a[at + 12], foul: a[at + 13], from: a[at + 14] }; });
  return { kinds, cells: Array.from(a.subarray(1 + kinds.length * 15)) };
}

export async function openSimulator(bytes) {
  const { instance: { exports: sim } } = await WebAssembly.instantiate(bytes);
  const read = length => new Uint8Array(sim.memory.buffer, sim.buffer(), length).slice();
  const reals = length => new Float32Array(read(length).buffer);
  return {
    begin: seed => sim.begin(seed),
    /** Tells one land from another. */
    seed: () => sim.seed(),
    raise: ([x, z]) => sim.act(23, mm(x), 0, mm(z)),
    lead: ([x, z]) => sim.act(25, mm(x), 0, mm(z)),
    /** Let a people forget what it thinks you want of a doing. */
    forget: (tribe, doing) => sim.act(31, tribe, doing, 0),
    /** New peoples on a land where nobody is left. */
    wake: () => sim.act(32, 0, 0, 0), wakes: which => !!sim.wakes(which),
    /** What outlasted each people that is gone: { tribe, work, doing }. */
    legacy(which) { const a = reals(sim.legacy(which)), out = []; for (let i = 0; i < a.length; i += 3) out.push({ tribe: a[i], work: a[i + 1], doing: a[i + 2] }); return out; },
    darken: () => sim.act(30, 0, 0, 0),
    /** The dark sun: the share of people with strong feelings about you, the share it takes, days until it can be done again, how dark it is, and whether it can be done now. */
    omen(which) { const [strong, takes, left, dark, can, earned] = reals(sim.omen(which)); return { strong, takes, left, dark: dark ?? 0, can: !!can, earned: !!earned }; },
    /** True while everybody stands and looks up. */
    gazing: which => !!sim.gazing(which),
    star: ([x, z]) => sim.act(26, mm(x), 0, mm(z)),
    /** Days until another star can be called, what lies there of those that fell, and who has or carries how much. */
    starWaits: which => sim.star_waits(which), starCan: (which, x, z) => sim.star_can(which, x, z) === 1,
    stars(which) { const a = reals(sim.stars(which)), out = []; for (let i = 0; i < a.length; i += 4) out.push({ x: a[i], z: a[i + 1], day: a[i + 2], left: a[i + 3] }); return out; },
    iron(which) { const n = reals(sim.homes(which)).length / 2, a = [...reals(sim.iron(which))]; return { has: a.slice(0, n), carried: a.slice(n) }; },
    dig: ([x, z]) => sim.act(24, mm(x), 0, mm(z)),
    pass: steps => sim.pass(steps),
    lift: thing => sim.act(0, thing, 0, 0),
    carry: ([x, y, z]) => sim.act(1, mm(x), mm(y), mm(z)),
    holdPerson: who => sim.act(4, who, 0, 0),
    holdBeast: id => sim.act(5, id, 0, 0),
    heal: who => sim.act(6, who, 0, 0),
    /** Carve into a stone what somebody made last. */
    carve: (stone, who) => sim.act(7, stone, who, 0),
    /** Set down a thing shaped from 121 cells, each 0 or one more than the place of its stuff in `stuffs`. */
    give([x, z], cells) { const at = sim.room(cells.length); new Uint8Array(sim.memory.buffer, at, cells.length).set(cells); sim.give(mm(x), mm(z)); },
    /** Let somebody dream of a shaped thing, for a doing. */
    dream(who, doing, cells) { const at = sim.room(cells.length); new Uint8Array(sim.memory.buffer, at, cells.length).set(cells); sim.dream(who, doing); },
    /** Dreams that have not come to mind yet: { who, doing }. */
    dreams(which) { const a = reals(sim.dreams(which)), out = []; for (let i = 0; i < a.length; i += 2) out.push({ who: a[i], doing: a[i + 1] }); return out; },
    /** How the last dreams ended, see `ended` in dreams.js. */
    dreamt(which) { const a = reals(sim.dreamt(which)), out = []; for (let i = 0; i < a.length; i += 5) out.push({ number: a[i], who: a[i + 1], doing: a[i + 2], end: a[i + 3], better: a[i + 4] }); return out; },
    /** One cell of every stuff there is, as a thing each, and for each people a number with a bit for every stuff its land ever had. */
    stuffs() { const a = reals(sim.stuffs()), size = 1 + 15 + 121; return Array.from({ length: a.length / size }, (_, i) => thing(a.slice(i * size, (i + 1) * size))); },
    lands: which => [...reals(sim.lands(which))],
    /** Gifts that lie there: { work, x, z, day, uses }, each use { who, tribe, doing, gave, better, day }. */
    gifts(which) { const a = reals(sim.gifts(which)), out = []; for (let i = 0; i < a.length;) { const g = { work: a[i], x: a[i + 1], z: a[i + 2], day: a[i + 3], of: a[i + 4], uses: [] }, n = a[i + 5]; i += 6; for (let k = 0; k < n; k++, i += 8) g.uses.push({ who: a[i], tribe: a[i + 1], doing: a[i + 2], gave: a.slice(i + 3, i + 6), better: a[i + 6], day: a[i + 7] }); out.push(g); } return out; },
    holding: () => sim.holding() === 1,
    drop: () => sim.act(2, 0, 0, 0),
    stone: ([x, y, z]) => sim.act(3, mm(x), mm(y), mm(z)),
    /** A shower, lightning or a grove at a spot. The cover and the sky have changed after each. */
    rain: ([x, z]) => sim.act(20, mm(x), 0, mm(z)),
    bolt: ([x, z]) => sim.act(21, mm(x), 0, mm(z)),
    grow: ([x, z]) => sim.act(22, mm(x), 0, mm(z)),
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
    cover(which) { const all = reals(sim.land_cover(which)).slice(), n = all.length / COVER.length, ground = reals(sim.land_ground(which)).slice(); return { ...Object.fromEntries(COVER.map((k, i) => [k, all.subarray(i * n, i * n + n)])), ...Object.fromEntries(['rich', 'baked', 'fresh', 'tall', 'bush', 'needle', 'leaf', 'fruit'].map((k, i) => [k, ground.subarray(i * n, i * n + n)])), ice: reals(sim.land_ice(which)), trails: reals(sim.land_trails(which)) }; },
    sky(which) { const [heat, cloud, rain, windX, windZ, bolt, shake, year, winters] = reals(sim.sky(which)); return { heat, cloud, rain, windX, windZ, bolt, shake, year, winters, spring: (sim.day(which) + 5) % year < 20 }; },
    /** How far today has come and how light it is, 0 to 1, and how warm. */
    hour(which) { const [hour, light, heat] = reals(sim.hour(which)); return { hour, light, heat }; },
    fires(which) { const a = reals(sim.fires(which)), out = []; for (let i = 0; i < a.length; i += 7) out.push({ id: Math.abs(a[i]), held: a[i] < 0, x: a[i + 1], z: a[i + 2], power: a[i + 3], heat: a[i + 4], smoke: a[i + 5], kg: a[i + 6] }); return out; },
    news(which) { const all = reals(sim.news(which)), out = []; for (let i = 0; i < all.length; i += 3) out.push({ day: all[i], what: EVENTS[all[i + 1]], size: all[i + 2] }); return out; },
    shape(which, thing) { const all = reals(sim.thing_shape(which, thing)); return { shade: all[0], corners: all.subarray(1) }; },
    /** Animals: { id, kind, x, z, way, size }. Remains: { x, z, flesh, bone }. */
    beasts(which) { const a = reals(sim.beasts(which)), out = []; for (let i = 0; i < a.length; i += 6) out.push({ id: a[i], kind: a[i + 1], x: a[i + 2], z: a[i + 3], way: a[i + 4], size: a[i + 5] }); return out; },
    remains(which) { const a = reals(sim.remains(which)), out = []; for (let i = 0; i < a.length; i += 4) out.push({ x: a[i], z: a[i + 1], flesh: a[i + 2], bone: a[i + 3] }); return out; },
    /** Everybody alive. `doing` is -1 for nothing and 20 more for an urge; `state` is 0 thinking, 1 walking, 2 doing, 3 running away. `trust` in you, from -1 to 1. */
    /** What meals left behind: fishbones, bones, root tops, fruit and husks are kinds 0 to 4, `much` is the food they are from. */
    heaps(which) { const a = reals(sim.heaps(which)), out = []; for (let i = 0; i < a.length; i += 4) out.push({ x: a[i], z: a[i + 1], kind: a[i + 2], much: a[i + 3] }); return out; },
    folk(which) { const a = reals(sim.folk(which)), out = [], iron = this.iron(which).carried; for (let i = 0; i < a.length; i += 16) out.push({ id: a[i], tribe: a[i + 1], x: a[i + 2], z: a[i + 3], age: a[i + 4], state: a[i + 5], doing: a[i + 6], strength: a[i + 7], wants: a.slice(i + 8, i + 11), carried: a[i + 11] === 1, lost: a[i + 12] === 1, trust: a[i + 13], fat: a[i + 14] / a[i + 15] ** 3, build: a[i + 15], iron: iron.includes(a[i]) }); return out; },
    /** Everybody in a rite: { who, lack, led, moves, left }, with the seconds left, or -1 for those who are done and look out for an answer. */
    rites(which) { const a = reals(sim.rites(which)), out = []; for (let i = 0; i < a.length; i += 7) out.push({ who: a[i], lack: a[i + 1], led: a[i + 2] === 1, moves: [...a.slice(i + 3, i + 6)], left: a[i + 6] }); return out; },
    /** The rites of a people: what for, the moves, who began it, first and last day, how often it was done, came true, and came from you, how often you were kind instead, and how many hold to it. */
    customs(which, t) { const a = reals(sim.customs(which, t)), out = []; for (let i = 0; i < a.length; i += 12) out.push({ lack: a[i], moves: [...a.slice(i + 1, i + 4)], by: a[i + 4], first: a[i + 5], last: a[i + 6], times: a[i + 7], came: a[i + 8], god: a[i + 9], kind: a[i + 10], holds: a[i + 11] }); return out; },
    /** What half of a people holds to, for each that has it: its word, the spot, the moves, who began it and when, since when all do, how many of the grown ones, the day you last did harm there or -1, and how deep it is from 0 to 1. */
    creeds(which) { const a = reals(sim.creeds(which)), out = []; for (let i = 0; i < a.length; i += 15) out.push({ tribe: a[i], name: a[i + 1], x: a[i + 2], z: a[i + 3], moves: [...a.slice(i + 4, i + 7)], who: a[i + 7], began: a[i + 8], since: a[i + 9], hold: a[i + 10], of: a[i + 11], harmed: a[i + 12], deep: a[i + 13], there: a[i + 14] }); return out; },
    /** How a people reads you: acts seen, named beforehand, hit by always naming the commonest, how well lately, hopes let down, the chance of each kind of act soon, the last big surprise, and what it counts on. */
    watched(which, t) { const a = reals(sim.watched(which, t)), counts = []; for (let i = 14; i < a.length; i += 4) counts.push({ cue: a[i], kind: a[i + 1], since: a[i + 2], sure: a[i + 3] }); return a.length ? { seen: a[0], right: a[1], common: a[2], reads: a[3], down: a[4], now: [...a.slice(5, 10)], surprise: a[10] < 0 ? null : { step: a[10], came: a[11] - 1, instead: a[12], sure: a[13] }, counts } : null; },
    /** What a people tells of you, most told first: what really happened (step, day, act, on, doing, x, z), how most tell it now (doer, did, hero, whom, about, feels), and how many of how many tell it, saw it, who tells it most, through how many mouths it came, and how many agree. */
    legends(which, t) { const a = reals(sim.legends(which, t)), out = [], less = v => v ? v - 1 : null; for (let i = 0; i < a.length; i += 18) out.push({ step: a[i], day: a[i] / 14400, act: a[i + 1], on: less(a[i + 2]), doing: less(a[i + 3]), x: a[i + 4], z: a[i + 5], doer: a[i + 6], did: a[i + 7], hero: a[i + 8], whom: a[i + 9], about: less(a[i + 10]), feels: a[i + 11], tell: a[i + 12], of: a[i + 13], saw: a[i + 14], best: a[i + 15], mouths: a[i + 16], alike: a[i + 17] }); return out; },
    /** The heaps of stones at such spots, old ones too: `held` still hold to it, and somebody of `tribe` laid the first stone. */
    cairns(which) { const a = reals(sim.cairns(which)), out = []; for (let i = 0; i < a.length; i += 6) out.push({ x: a[i], z: a[i + 1], stones: a[i + 2], last: a[i + 3], held: a[i + 4], tribe: a[i + 5] }); return out; },
    /** What somebody tried last, also when it failed: praise and scolding land on this. */
    made: (which, who) => thing(reals(sim.made(which, who))),
    /** Which work they use just now, and whether they are changing it. */
    uses(which, who) { const a = reals(sim.uses(which, who)); return a.length ? { work: a[0], changed: a[1] === 1 } : null; },
    holds: (which, who) => thing(reals(sim.holds(which, who))),
    /** The best thing a tribe has for a doing, and its number. */
    best(which, tribe, doing) { const a = reals(sim.best(which, tribe, doing)); return a.length ? { number: a[0], thing: thing(a.subarray(1)) } : {}; },
    /** The last thing somebody tried, and why. */
    why(which, who) { const a = reals(sim.why(which, who)); return a.length ? { step: a[0], doing: a[1], changed: a[2] === 1, grewFrom: a[3], shownBy: a[4] ? a[4] - 1 : null, whim: a[5] === 1, need: a[6], puzzled: a[7], liking: a[8], likingFrom: a[9] === 0 ? null : a[9] === 1 ? 'god' : a[9] - 2, gave: a.slice(10, 13), better: a[13], likes: a[14], watched: a[15], treasured: a[16] === 1, work: a[17], belief: a[18] } : null; },
    /** What somebody believes, surest first. `god`: about what you like. `so`: 1 it is so, -1 the other way round, 0 no difference, 2 nobody can tell. */
    believes(which, who) { const a = reals(sim.believes(which, who)), out = []; for (let i = 0; i < a.length; i += 6) out.push({ cue: a[i], doing: a[i + 1], god: a[i + 2] === 1, how: a[i + 3], from: a[i + 4] ? a[i + 4] - 1 : null, so: a[i + 5] }); return out; },
    /** The same for what a third of a tribe believes, with how many do. */
    creed(which, t) { const a = reals(sim.creed(which, t)), out = []; for (let i = 0; i < a.length; i += 6) out.push({ cue: a[i], doing: a[i + 1], god: a[i + 2] === 1, how: a[i + 3], many: a[i + 4], so: a[i + 5] }); return out; },
    /** How much praise would tell them, 0 to 1. */
    clear: (which, who) => reals(sim.clear(which, who))[0] ?? 1,
    /** Who just read a word you carved, what they took it for, and if they are off to do it. */
    readings(which) { const a = reals(sim.readings(which)), out = []; for (let i = 0; i < a.length; i += 4) out.push({ who: a[i], sound: a[i + 1], took: a[i + 2], went: a[i + 3] === 1 }); return out; },
    /** `what`: 0 born, 1 died, 2 did better, 3 met, 4 moved on, 5 the last one is gone. `day` counts from the first. */
    tales(which) { const a = reals(sim.tales(which)), out = []; for (let i = 0; i < a.length; i += 7) out.push({ day: a[i], tribe: a[i + 1], what: a[i + 2], who: a[i + 3], with: a[i + 4], ...(a[i + 2] === 24 ? shore(a[i + 5]) : { work: a[i + 5] }), god: a[i + 6] === 1 }); return out; },
    /** Who wears something: { who, look, warm }, where `look` changes with what it looks like and `warm` is how much it helps. */
    dressed(which) { const a = reals(sim.dressed(which)), out = []; for (let i = 0; i < a.length; i += 3) out.push({ who: a[i], look: a[i + 1], warm: a[i + 2] }); return out; },
    wears: (which, who) => thing(reals(sim.wears(which, who))),
    /** Things that stay where they were used: { id, x, z, doing, thing }. */
    stores(which) { const a = reals(sim.stores(which)), out = []; for (let i = 0; i < a.length; i += 7) out.push({ id: a[i], x: a[i + 1], z: a[i + 2], food: a[i + 3], age: a[i + 4], work: a[i + 5], maker: a[i + 6] }); return out; },
    keeps: (which, id) => thing(reals(sim.keeps(which, id))),
    standing(which) { const a = reals(sim.standing(which)), out = []; for (let i = 0; i < a.length; i += 10) out.push({ id: a[i], x: a[i + 1], z: a[i + 2], doing: a[i + 3], long: a[i + 4], since: a[i + 5], step: [a[i + 6], a[i + 7]], tribe: a[i + 8], works: a[i + 9] }); return out.map(s => ({ ...s, thing: thing(reals(sim.stands(which, s.id))) })); },
    /** Whether each people has its home across the sea, and which cells of the land lie there. */
    across(which) { const a = reals(sim.across(which)), n = reals(sim.homes(which)).length / 2; return { homes: Array.from(a.subarray(0, n), v => v === 1), cells: a.slice(n) }; },
    homes(which) { const a = reals(sim.homes(which)); return Array.from({ length: a.length / 2 }, (_, i) => [a[i * 2], a[i * 2 + 1]]); },
    /** From 1000, the warmest praise, to -1000. */
    praise: (who, much) => sim.praise(who, much),
    /** Everybody off their feet: place and turn of the middle of the body. */
    flung(which) { const a = reals(sim.flung(which)), out = []; for (let i = 0; i < a.length; i += 10) out.push({ person: a[i] === 1, id: a[i + 1], at: a.slice(i + 2, i + 5), turn: a.slice(i + 5, i + 9), held: a[i + 9] === 1 }); return out; },
    /** What you did lately and what everybody took it for. `about`: 0 their own doing, 1 the doing of the one it happened to, 2 the spot. */
    signs(which) { const a = reals(sim.signs(which)), out = []; for (let i = 0; i < a.length;) { const s = { step: a[i], act: a[i + 1], x: a[i + 2], z: a[i + 3], on: a[i + 4] ? a[i + 4] - 1 : null, tribe: a[i + 5], doing: a[i + 6] - 1, read: [] }; let n = a[i + 7]; i += 8; for (; n > 0; n--, i += 4) s.read.push({ who: a[i], about: a[i + 1], doing: a[i + 2], feels: a[i + 3] }); out.push(s); } return out; },
    carvings(which) { const a = reals(sim.carvings(which)), out = []; for (let i = 0; i < a.length; i += 6) out.push({ stone: a[i], doing: a[i + 1], work: a[i + 2], maker: a[i + 3], day: a[i + 4], read: a[i + 5] }); return out; },
    /** A thing and everything it grew from, newest first. */
    line(which, work) { const a = reals(sim.line(which, work)), out = []; for (let i = 0; i < a.length; i += 9) out.push({ work: a[i], maker: a[i + 1], doing: a[i + 2], day: a[i + 3], gave: a.slice(i + 4, i + 7), praised: !!(a[i + 7] & 1), scolded: !!(a[i + 7] & 2), carved: !!(a[i + 7] & 4), given: !!(a[i + 7] & 8), dreamt: !!(a[i + 7] & 16), found: !!(a[i + 7] & 32), tool: a[i + 8] }); return out; },
    work: (which, work) => thing(reals(sim.work(which, work))),
    /** How a tribe lives: `spent` and `likes` have one number a doing, `yours` is the part of the likes that goes back to you, `first` and `last` the days you praised it, or -1. */
    /** Two groups in a people that keep apart: how deep the rift is, 1 when they leave, and who the smaller group is. */
    rift(which, t) { const a = reals(sim.rift(which, t)); return a.length ? { deep: a[0], group: [...a.slice(1)] } : null; },
    likings(which, who) { const a = reals(sim.likings(which, who)), out = []; for (let i = 0; i < a.length; i += 2) out.push({ who: a[i], much: a[i + 1] }); return out; },
    tribe(which, t) { const a = reals(sim.tribe(which, t)); if (!a.length) return null; const n = a[0]; return { people: a[1], trust: a[2], spent: a.slice(3, 3 + n), likes: a.slice(3 + n, 3 + 2 * n), yours: a.slice(3 + 2 * n, 3 + 3 * n), first: a.slice(3 + 3 * n, 3 + 4 * n), last: a.slice(3 + 4 * n) }; },
    /** How a people is fed: { share: of what they use up, eaten, or null, each: [for how many days one try of a doing fed one person, lately] }. */
    fare(which, t) { const a = reals(sim.fare(which, t)), spent = this.tribe(which, t)?.spent; if (!a.length || !spent) return null; return { share: a[0] < 0 ? null : a[0], each: [...spent].map((n, d) => n > 0.5 ? a[2 + d] * a[1] / n : null) }; },
    spots(which, t) { const a = reals(sim.spots(which, t)), out = []; for (let i = 0; i < a.length; i += 3) out.push({ x: a[i], z: a[i + 1], feels: a[i + 2] }); return out; },
    /** What was called out in the last seconds: how many heard it, took it for what was meant, or for something else. */
    calls(which) { const a = reals(sim.calls(which)), out = []; for (let i = 0; i < a.length; i += 5) out.push({ who: a[i], sound: a[i + 1], heard: a[i + 2], right: a[i + 3], wrong: a[i + 4] }); return out; },
    /** The sound most of a tribe uses for a doing, how many use it, and how many use another one. */
    words(which, t) { const a = reals(sim.words(which, t)), out = []; for (let i = 0; i < a.length; i += 4) out.push({ doing: a[i], sound: a[i + 1], use: a[i + 2], others: a[i + 3] }); return out; },
    /** The sound in somebody's mind, whose it was (null: a carving) and what they take it for (-1: no idea). */
    hears(which, who) { const a = reals(sim.hears(which, who)); return a.length ? { sound: a[0], from: a[1] ? a[1] - 1 : null, doing: a[2], sure: a[3] } : null; },
    names(which, t) { const a = reals(sim.names(which, t)), out = []; for (let i = 0; i < a.length; i += 9) out.push({ what: a[i], name: [a[i + 1], a[i + 2]], parts: [a[i + 3], a[i + 4]], say: a[i + 5], any: a[i + 6], x: a[i + 7], z: a[i + 8] }); return out; },
    senseWords(which, t) { const a = reals(sim.sense_words(which, t)), out = []; for (let i = 0; i < a.length; i += 4) out.push({ sense: a[i], sound: a[i + 1], use: a[i + 2], others: a[i + 3] }); return out; },
    shouts(which) { const a = reals(sim.shouts(which)), out = []; for (let i = 0; i < a.length; i += 6) out.push({ who: a[i], sound: a[i + 1], then: a[i + 2], heard: a[i + 3], right: a[i + 4], wrong: a[i + 5] }); return out; },
    pairsRead(which) { const a = reals(sim.pairs_read(which)), out = []; for (let i = 0; i < a.length; i += 5) out.push({ who: a[i], sound: a[i + 1], then: a[i + 2], took: a[i + 3], went: a[i + 4] === 1 }); return out; },
    carvedWords(which) { const a = reals(sim.carved_words(which)), out = []; for (let i = 0; i < a.length; i += 3) out.push({ x: a[i], z: a[i + 1], sound: a[i + 2] }); return out; },
    carveWord: ([x, z], sound) => sim.carve_word(x, z, sound),
    /** What somebody imagines: `hope` and `now` are how much better than their best they expected each change to be, then and today. */
    head(which, who) { const a = reals(sim.head(which, who)); return a.length ? { count: a[0], doing: a[1], many: a[2], blind: a[3] === 1, from: a[4] === 1, came: a[5] === 1 ? a[6] : null, lost: a[5] === 2, ideas: Array.from({ length: (a.length - 7) / 3 }, (_, i) => ({ hope: a[7 + i * 3], now: a[8 + i * 3], dreamt: a[9 + i * 3] === 1 })) } : null; },
    imagined: (which, who, n) => thing(reals(sim.imagined(which, who, n))),
    /** What they have understood about a doing: `thinks` is how much more they expect of such a change, `is` how much more it gives. */
    insight(which, who, doing) { const a = reals(sim.insight(which, who, doing)); return a.length ? { judges: a[0] < 0 ? null : a[0], rules: Array.from({ length: (a.length - 1) / 3 }, (_, i) => ({ about: a[1 + i * 3], thinks: a[2 + i * 3], is: a[3 + i * 3] })) } : null; },
    /** How people `a` stands to people `b`: from -1, they hate them, to 1, they are fond of them, or null if they never met; and how often they let them be, showed them something, gave food, grabbed food and drove them off lately. */
    /** Whom the peoples go by: { who, tribe, much, many }, `many` of theirs heed them. */
    voices(which) { const a = reals(sim.voices(which)), out = []; for (let i = 0; i < a.length; i += 4) out.push({ who: a[i], tribe: a[i + 1], much: a[i + 2], many: a[i + 3] }); return out; },
    between(which, a, b) { const v = reals(sim.between(which, a, b)); return { feels: v[0] < -1 ? null : v[0], lately: v.slice(1, 6) }; },
    /** What people did to strangers in the last two seconds: { who, other, deed, step }. */
    deals(which) { const a = reals(sim.deals(which)), out = []; for (let i = 0; i < a.length; i += 4) out.push({ who: a[i], other: a[i + 1], deed: a[i + 2], step: a[i + 3] }); return out; },
    /** What somebody just did to a stranger, if a praise or a scolding now is about that. */
    dealt(which, who) { const v = reals(sim.dealt(which, who)); return v.length ? { other: v[0], deed: v[1], near: v[2] } : null; },
    science(which, tribe, doing) { const a = reals(sim.science(which, tribe, doing)); return { asked: a[0] ?? 0, held: Array.from({ length: Math.max(0, (a.length - 1) / 5) }, (_, i) => ({ about: a[1 + i * 5], helps: a[2 + i * 5], spoils: a[3 + i * 5], isHelps: a[4 + i * 5], isSpoils: a[5 + i * 5] })) }; },
    nature(which, who) { const a = reals(sim.nature(which, who)); return a.length ? { curious: a[0], playful: a[1], stubborn: a[2], daring: a[3], follows: a[4], skill: a.slice(5) } : null; },
    poses: which => reals(sim.poses(which)),
  };
}
