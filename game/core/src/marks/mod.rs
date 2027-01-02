//! What people leave on the land: things that stay standing where they were used, and ground that feet have worn.
//!
//! Nobody has to know who made something to lie under it. Weather, rot, fire, quakes and falling stones take it down again.
//! The dead plants, the ash and the holes people leave are in the island itself.

use crate::{
    beasts::cell,
    chance::Chance,
    craft::{doings, kindle, looks, Kind, Thing},
    digest::Digest,
    land::{Land, GAP, SIDE},
    matter::{
        laws::{pass, Air},
        Ways,
    },
    minds::body::NEEDS,
    part::{Part, Shared},
    weather::{Island, DAY_STEPS},
};
use serde::{Deserialize, Serialize};

/// Which doings leave the thing where it was used: lying under it, climbing on it, pulling it through shallows and leaving it there.
pub const STAYS: [usize; 3] = [1, 5, 6];
/// The most things that stand at once. The least useful makes room.
const MOST: usize = 48;
/// Two things need this many metres between them, and two of the same use more: the better one stays.
const APART: f32 = 3.0;
const ALIKE: f32 = 7.5;
/// How many times as long as one person makes it a thing can get, and what one more pair of hands adds to it, in such lengths.
const LONGEST: f32 = 8.0;
const ADDS: f32 = 0.018;
/// How much of that whoever only uses it does, in passing.
const MENDS: f32 = 0.5;
/// Metres one length takes: of a thing to lie under, as long as a body, and of anything else.
const LENGTH: [f32; 2] = [1.63, 0.38];
/// How much of its length a better one takes over from what stood there, and how much more a thing gives for each length it has more.
const TAKEN_OVER: f32 = 0.9;
const ROOM: f32 = 0.05;
/// What stands breaks the wind up to so many metres away. `HALVES` lengths of a big thing right beside a spot keep off half of it.
const LEE: f32 = 6.0;
const HALVES: f32 = 4.0;
/// A thing with so many cells breaks as much wind as a thing can.
const BIG: f32 = 20.0;
/// From this length on a thing is finished, and whoever builds for the same use may begin another one beside it.
const DONE: f32 = 4.0;
/// Whatever is shorter than this makes room for something better.
const SMALL: f32 = 2.0;
/// How much of a day's weather gets at a long thing: each length shields the next.
const OPEN: f32 = 0.35;
/// A thing that gives less than this in all has fallen to rubbish.
const RUBBISH: f32 = 0.25;
/// How far feet wear the ground in one turn, a tenth of a second, and how much of it grows over in a day. Grass takes a few feet a day and
/// stands up again. Where it is thin already it gives way sooner (`GRASS` is how soon where nothing is worn), so a way that many go turns
/// into a trail and the ground beside it heals.
const WEARS: f32 = 0.006;
const GRASS: f32 = 0.01;
const HEALS: f32 = 0.1;
/// How much of that goes deep in a day, how much of it roots and frost undo in a day, and how bare it keeps a path nobody uses.
const PACKS: f32 = 0.015;
const LOOSENS: f32 = 0.003;
const STAYS_BARE: f32 = 0.85;
/// How many metres the land is wide, for the ground that feet wear.
pub const METRES: usize = SIDE * GAP as usize;
/// Steps between two looks at what hit something: as often as people move, and before they do.
const LOOK: u64 = 6;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Standing {
    pub id: u32,
    pub at: [f32; 2],
    pub thing: Thing,
    pub doing: u8,
    /// What it gives where the land gives everything.
    pub gives: [f32; NEEDS],
    /// Days since it was put there.
    pub age: u32,
    /// How long it has become, 1 as one person makes it. Whoever makes something for the same there puts theirs on at the end, so what
    /// a people holds on to grows, and what it gives up falls down.
    pub long: f32,
    /// Metres from one length to the next along x and z: away from the home it was built for.
    pub step: [f32; 2],
    /// Days since somebody first built for this here, and how often each people put something on.
    pub since: u32,
    pub by: Vec<u32>,
}

impl Standing {
    /// Metres from a spot to the nearest part of it.
    pub fn far(&self, at: [f32; 2]) -> f32 {
        let (dx, dz, [sx, sz]) = (at[0] - self.at[0], at[1] - self.at[1], self.step);
        let along = ((dx * sx + dz * sz) / (sx * sx + sz * sz)).clamp(0.0, self.long - 1.0);
        let (x, z) = (dx - sx * along, dz - sz * along);
        (x * x + z * z).sqrt()
    }

    fn credit(&mut self, tribe: usize) {
        self.by.resize(self.by.len().max(tribe + 1), 0);
        self.by[tribe] += 1;
    }

    /// How much wind it breaks at a spot, 1 for a length of something big that stands right there.
    fn breaks(&self, at: [f32; 2]) -> f32 {
        let (each, size) = (|n: f32| [0, 1].map(|i| self.at[i] + self.step[i] * n - at[i]), (self.thing.cells() as f32 / BIG).min(1.0));
        let lengths = (0..self.long.round() as usize).map(|n| each(n as f32)).map(|[x, z]| (1.0 - (x * x + z * z).sqrt() / LEE).max(0.0));
        size * lengths.sum::<f32>()
    }

    /// What it gives with room for more at once: a longer roof, more water swept. Climbing gets no higher.
    pub fn gives(&self, need: usize) -> f32 {
        self.gives[need] * if self.doing == 5 { 1.0 } else { 1.0 + ROOM * (self.long - 1.0) }
    }

    /// All it is worth as it stands. Nobody tears down something long for a thing that is a little better by itself.
    fn worth(&self) -> f32 {
        (0..NEEDS).map(|n| self.gives(n)).sum()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tally {
    pub built: u32,
    pub burnt: u32,
    pub fell: u32,
    pub used: u32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Marks {
    pub standing: Vec<Standing>,
    /// How worn the ground is by feet, 0 to 1, metre by metre: `worn[z * METRES + x]`. Cells of the island are too wide for a trail.
    pub worn: Vec<f32>,
    /// How hard the ground is from being walked on for long. A path worn there year after year does not grow over in a few weeks.
    pub packed: Vec<f32>,
    /// How much wind what stands breaks in each cell of the island, in lengths. Looked at once a day.
    pub broken: Vec<f32>,
    pub tally: Tally,
    chance: Chance,
    next: u32,
    #[serde(skip, default = "Ways::earth")]
    ways: Ways,
}

/// Where in [`Marks::worn`] a spot is.
pub fn metre(at: [f32; 2]) -> usize {
    let [x, z] = at.map(|v| (v + METRES as f32 / 2.0).clamp(0.0, METRES as f32 - 1.0) as usize);
    z * METRES + x
}

impl Marks {
    pub fn new(seed: u64) -> Self {
        Self {
            standing: vec![],
            worn: vec![0.0; METRES * METRES],
            packed: vec![0.0; METRES * METRES],
            broken: vec![0.0; SIDE * SIDE],
            tally: Tally::default(),
            chance: Chance::new(seed, "marks", 0),
            next: 0,
            ways: Ways::earth(),
        }
    }

    /// How much of the wind is kept off a spot by what stands around it, 0 to 1. Trees and hills are not counted.
    pub fn lee(&self, at: [f32; 2]) -> f32 {
        let broken = self.broken[cell(at[0], at[1])];
        broken / (broken + HALVES)
    }

    /// How many lengths of things stand within `range` metres of a spot.
    pub fn around(&self, at: [f32; 2], range: f32) -> f32 {
        self.standing.iter().filter(|s| s.far(at) < range).map(|s| s.long).sum()
    }

    /// Somebody of a tribe leaves a thing they made where it was used, if it is worth more there than what already stands in that spot.
    /// `used` is true for whoever came to use the very thing that stands there. They only mend it with what lies around.
    pub fn leave(&mut self, at: [f32; 2], thing: &Thing, doing: usize, home: [f32; 2], tribe: usize, used: bool) -> f32 {
        if !STAYS.contains(&doing) {
            return 0.0;
        }
        // What would not hold up by itself lies in a heap and is no use to anyone.
        let mut thing = if doing == 6 { thing.set_down() } else { thing.stand(0.0) };
        thing.tidy();
        let gives = doings::outcome(&thing, doing);
        let worth = sum(&gives);
        if worth < RUBBISH * 2.0 {
            return 0.0;
        }
        // Beside one that is finished there may be a second for the same.
        let near = |s: &Standing| s.far(at) < if s.doing as usize == doing && s.long < DONE { ALIKE } else { APART };
        // Whoever makes something no better for the same puts it on at the end, as far as it is any good and nothing is in the way.
        if let Some(k) = (0..self.standing.len()).find(|k| {
            let s = &self.standing[*k];
            near(s) && s.doing as usize == doing && s.worth() + 0.1 >= worth
        }) {
            let s = &self.standing[k];
            // At the far end, or else at the near one, as long as the middle of the home stays open.
            let free = |to: [f32; 2]| self.standing.iter().all(|o| o.id == s.id || o.far(to) > APART / 2.0);
            let (far_end, near_end) = ([0, 1].map(|i| s.at[i] + s.step[i] * s.long), [0, 1].map(|i| s.at[i] - s.step[i]));
            let open = far(near_end, home) > APART && free(near_end);
            if free(far_end) || open {
                let inwards = !free(far_end);
                let s = &mut self.standing[k];
                let was = s.long;
                s.long += ADDS * if used { MENDS } else { 1.0 } * (worth / sum(&s.gives)).min(1.0) * (1.0 - s.long / LONGEST);
                if inwards {
                    s.at = [0, 1].map(|i| s.at[i] - s.step[i] * (s.long - was));
                }
                s.credit(tribe);
                return s.long - was;
            }
            return 0.0;
        }
        if self.standing.iter().any(|s| near(s) && s.worth() + 0.1 >= worth) {
            return 0.0;
        }
        // What stood there goes into the new one, as far as it was for the same.
        let alike = self.standing.iter().filter(|s| near(s) && s.doing as usize == doing);
        let old = alike.max_by(|a, b| a.long.total_cmp(&b.long).then(b.id.cmp(&a.id))).cloned();
        // Only what it replaces and what is small goes. Where something large stands for another use, or a second one, nothing else is built.
        let goes = |s: &Standing| old.as_ref().is_some_and(|o| o.id == s.id) || near(s) && s.long < SMALL;
        if self.standing.iter().any(|s| near(s) && !goes(s)) {
            return 0.0;
        }
        self.standing.retain(|s| !goes(s));
        if self.standing.len() >= MOST {
            let worths = self.standing.iter().map(Standing::worth).enumerate();
            match worths.min_by(|a, b| a.1.total_cmp(&b.1)) {
                Some((i, least)) if least < worth => self.standing.remove(i),
                _ => return 0.0,
            };
        }
        self.next += 1;
        self.tally.built += 1;
        // It keeps to the line of what it replaces, or leads away from home.
        let (x, z) = (at[0] - home[0], at[1] - home[1]);
        let (away, each) = ((x * x + z * z).sqrt(), if doing == 1 { LENGTH[0] } else { LENGTH[1] });
        let mut new = Standing {
            id: self.next,
            at: old.as_ref().map_or(at, |o| o.at),
            thing,
            doing: doing as u8,
            gives,
            age: 0,
            long: old.as_ref().map_or(1.0, |o| (o.long * TAKEN_OVER).max(1.0)),
            step: old.as_ref().map_or(if away > 0.1 { [x / away * each, z / away * each] } else { [each, 0.0] }, |o| o.step),
            since: old.as_ref().map_or(0, |o| o.since),
            by: old.map_or(vec![], |o| o.by),
        };
        new.credit(tribe);
        self.standing.push(new);
        1.0
    }

    /// The standing thing within `range` metres of a spot that stills a need best, of those that `suits` allows.
    pub fn best(&self, need: usize, from: [f32; 2], range: f32, suits: impl Fn(&&Standing) -> bool) -> Option<&Standing> {
        let near = |s: &&Standing| (s.at[0] - from[0]) * (s.at[0] - from[0]) + (s.at[1] - from[1]) * (s.at[1] - from[1]) < range * range;
        self.standing
            .iter()
            .filter(near)
            .filter(suits)
            .max_by(|a, b| a.gives(need).total_cmp(&b.gives(need)).then(b.id.cmp(&a.id)))
    }

    /// One like this that stands within reach already, so nobody has to haul it together again.
    pub fn same(&self, thing: &Thing, doing: usize, from: [f32; 2], range: f32) -> Option<&Standing> {
        let near = |s: &&Standing| (s.at[0] - from[0]) * (s.at[0] - from[0]) + (s.at[1] - from[1]) * (s.at[1] - from[1]) < range * range;
        let look = looks(thing);
        self.standing.iter().filter(|s| s.doing as usize == doing).filter(near).find(|s| looks(&s.thing) == look)
    }

    /// Feet on the ground: the plants suffer and a path shows.
    pub fn tread(&mut self, l: &mut Island, at: [f32; 2]) {
        let w = &mut self.worn[metre(at)];
        *w += (GRASS + *w) * (1.0 - *w) * WEARS;
        l.plant[cell(at[0], at[1])] *= 0.99995;
    }

    /// How worn a whole cell of the island is.
    pub fn worn_in(&self, i: usize) -> f32 {
        let wide = GAP as usize;
        let (x, z) = (i % SIDE * wide, i / SIDE * wide);
        (0..wide * wide).map(|k| self.worn[(z + k / wide) * METRES + x + k % wide]).sum::<f32>() / (wide * wide) as f32
    }

    /// Whatever stands here loses these cells, and what no longer holds comes down with them.
    /// `open` is how much of its length is at the mercy of it, 0 to 1.
    fn lose(&mut self, k: usize, open: f32, gone: impl Fn(usize, &Kind, &mut Chance) -> bool) {
        let s = &mut self.standing[k];
        let mut left = s.thing.clone();
        for i in 0..left.stuff.len() {
            if s.thing.at(i).is_some_and(|k| gone(i, k, &mut self.chance)) {
                left.set(i, 0, 0);
            }
        }
        if left.stuff != s.thing.stuff {
            // A long thing gets shorter: what broke is a part of its length, and its sound rest stands.
            let rest = s.long * (1.0 - open * (1.0 - left.cells() as f32 / s.thing.cells() as f32));
            if rest >= 1.0 {
                s.long = rest;
                return;
            }
            s.long = 1.0;
            s.thing = if s.doing == 6 { left } else { left.stand(0.0) };
            s.thing.tidy();
            s.gives = doings::outcome(&s.thing, s.doing as usize);
        }
    }

    /// One day of weather on everything that stands.
    fn day(&mut self, l: &Island) {
        for (w, p) in self.worn.iter_mut().zip(&mut self.packed) {
            *p += if *w > *p { (*w - *p) * PACKS } else { -*p * LOOSENS };
            *w = (*w * (1.0 - HEALS)).max(*p * STAYS_BARE);
        }
        let (gust, rain, shake) = (l.sky.gust(), l.sky.rain, l.below.shake);
        let air = Air {
            heat: f64::from(l.sky.heat),
            damp: if rain > 0.02 { 0.95 } else { 0.5 },
            ..Air::default()
        };
        for (i, b) in self.broken.iter_mut().enumerate() {
            let at = [i % SIDE, i / SIDE].map(|v| v as f32 * GAP - Land::reach());
            *b = self.standing.iter().map(|s| s.breaks(at)).sum();
        }
        for k in 0..self.standing.len() {
            // The others around it keep the wind off.
            let s = &self.standing[k];
            let others = (self.broken[cell(s.at[0], s.at[1])] - s.breaks(s.at)).max(0.0);
            let gust = gust * (1.0 - others / (others + HALVES));
            let ways = &self.ways;
            let s = &mut self.standing[k];
            s.age += 1;
            s.since += 1;
            // Rot, rust and drying, by the laws of matter. Every tenth day is close enough, and far cheaper.
            if s.age.is_multiple_of(10) {
                for kind in &mut s.thing.kinds {
                    let mut lump = kind.lump;
                    (0..10).for_each(|_| {
                        pass(&mut lump, &air, 24.0, ways);
                    });
                    *kind = kind.became(&lump, ways).0;
                }
                s.gives = doings::outcome(&s.thing, s.doing as usize);
            }
            self.lose(k, OPEN, |_, kind, luck| {
                // Wind tears at what is weak, rain washes away what goes soft in it, and what is foul crumbles.
                let soft = if kind.pull_wet < kind.pull * 0.6 { rain * 0.6 } else { 0.0 };
                let torn = (0.0015 * (1.0 - others / (others + HALVES)) + 0.03 * (gust - 0.9).max(0.0) + 0.1 * shake) / kind.pull;
                luck.unit() < torn + soft + 0.03 * kind.lump.foul as f32
            });
        }
    }

    pub fn digest(&self, d: &mut Digest) {
        d.number(self.chance.clone().draw());
        for s in &self.standing {
            d.number(u64::from(s.id) << 8 | u64::from(s.doing));
            d.number(looks(&s.thing));
            d.real(s.long);
            s.at.iter().chain(&s.gives).chain(&s.step).for_each(|v| d.real(*v));
        }
        self.worn.iter().chain(&self.packed).chain(&self.broken).for_each(|v| d.real(*v));
    }
}

fn far(a: [f32; 2], b: [f32; 2]) -> f32 {
    let (x, z) = (a[0] - b[0], a[1] - b[1]);
    (x * x + z * z).sqrt()
}

fn sum(gives: &[f32; NEEDS]) -> f32 {
    gives.iter().sum()
}

/// Lets what stands wear. It is in `Shared`, with the land, because everything meets it.
pub struct Wear;

impl Part for Wear {
    fn every(&self) -> u64 {
        LOOK
    }
    fn turn(&mut self, shared: &mut Shared) {
        let Land { island, fires, meet, marks, .. } = shared.land;
        if shared.step.is_multiple_of(DAY_STEPS) {
            marks.day(island);
        }
        for k in (0..marks.standing.len()).rev() {
            // A stone or a bolt breaks as much of it as it is wide, the harder the more of it.
            let s = &marks.standing[k];
            let all = s.long * (s.step[0] * s.step[0] + s.step[1] * s.step[1]).sqrt();
            let hit = meet.blows.iter().filter(|b| s.far(b.at) < b.wide).map(|b| (b.force, (b.wide * 2.0 / all).min(1.0)));
            if let Some((force, open)) = hit.reduce(|a, b| (a.0.max(b.0), a.1.max(b.1))) {
                marks.lose(k, open, |_, _, luck| luck.unit() < force);
            }
            // Sparks from a fire right beside it, or a wood burning around it, anywhere along it.
            if shared.step.is_multiple_of(crate::fires::MOMENT) {
                let s = &marks.standing[k];
                let spots = (0..s.long as usize).map(|n| [0, 1].map(|i| s.at[i] + s.step[i] * n as f32));
                let wood = spots.clone().find(|[x, z]| island.fire[cell(*x, *z)] > 0.0);
                let beside = spots
                    .filter_map(|[x, z]| fires.nearest(x, z).map(|(f, away)| (away, f.power, [x, z])))
                    .min_by(|a, b| a.0.total_cmp(&b.0));
                let sparks = beside.filter(|(away, power, _)| *away < 1.3 && marks.chance.unit() < power * 0.01).map(|b| b.2);
                if let Some([x, z]) = wood.or(sparks) {
                    let fuel = kindle::fuel(&marks.standing[k].thing);
                    if fuel.mass() > 0.5 {
                        fires.feed(x, z, fuel);
                        marks.lose(k, 1.0, |_, kind, _| kind.burns > 0.05);
                        marks.tally.burnt += 1;
                    }
                }
            }
            if sum(&marks.standing[k].gives) < RUBBISH {
                marks.standing.remove(k);
                marks.tally.fell += 1;
            }
        }
    }
    fn digest(&self, _: &mut Digest) {}
}
