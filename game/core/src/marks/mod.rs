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
const MOST: usize = 28;
/// Two things need this many metres between them, and two of the same use more: the better one stays.
const APART: f32 = 1.9;
const ALIKE: f32 = 6.0;
/// A thing that gives less than this in all has fallen to rubbish.
const RUBBISH: f32 = 0.25;
/// How far feet wear the ground in one turn, a tenth of a second, and how much of it grows over in a day. Grass takes a few feet a day and
/// stands up again. Where it is thin already it gives way sooner (`GRASS` is how soon where nothing is worn), so a way that many go turns
/// into a trail and the ground beside it heals.
const WEARS: f32 = 0.006;
const GRASS: f32 = 0.01;
const HEALS: f32 = 0.1;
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
            tally: Tally::default(),
            chance: Chance::new(seed, "marks", 0),
            next: 0,
            ways: Ways::earth(),
        }
    }

    /// Leave a thing where it was used, if it is worth more there than what already stands in that spot.
    pub fn leave(&mut self, at: [f32; 2], thing: &Thing, doing: usize) {
        if !STAYS.contains(&doing) {
            return;
        }
        // What would not hold up by itself lies in a heap and is no use to anyone.
        let mut thing = if doing == 6 { thing.set_down() } else { thing.stand(0.0) };
        thing.tidy();
        let gives = doings::outcome(&thing, doing);
        let worth = sum(&gives);
        if worth < RUBBISH * 2.0 {
            return;
        }
        let near = |s: &Standing| (s.at[0] - at[0]).abs().max((s.at[1] - at[1]).abs()) < if s.doing as usize == doing { ALIKE } else { APART };
        if self.standing.iter().any(|s| near(s) && sum(&s.gives) + 0.1 >= worth) {
            return;
        }
        self.standing.retain(|s| !near(s));
        if self.standing.len() >= MOST {
            let worths = self.standing.iter().map(|s| sum(&s.gives)).enumerate();
            match worths.min_by(|a, b| a.1.total_cmp(&b.1)) {
                Some((i, least)) if least < worth => self.standing.remove(i),
                _ => return,
            };
        }
        self.next += 1;
        self.tally.built += 1;
        self.standing.push(Standing {
            id: self.next,
            at,
            thing,
            doing: doing as u8,
            gives,
            age: 0,
        });
    }

    /// The standing thing within `range` metres of a spot that stills a need best.
    pub fn best(&self, need: usize, from: [f32; 2], range: f32) -> Option<&Standing> {
        let near = |s: &&Standing| (s.at[0] - from[0]) * (s.at[0] - from[0]) + (s.at[1] - from[1]) * (s.at[1] - from[1]) < range * range;
        self.standing.iter().filter(near).max_by(|a, b| a.gives[need].total_cmp(&b.gives[need]).then(b.id.cmp(&a.id)))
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
    fn lose(&mut self, k: usize, gone: impl Fn(usize, &Kind, &mut Chance) -> bool) {
        let s = &mut self.standing[k];
        let mut left = s.thing.clone();
        for i in 0..left.stuff.len() {
            if s.thing.at(i).is_some_and(|k| gone(i, k, &mut self.chance)) {
                left.set(i, 0, 0);
            }
        }
        if left.stuff != s.thing.stuff {
            s.thing = if s.doing == 6 { left } else { left.stand(0.0) };
            s.thing.tidy();
            s.gives = doings::outcome(&s.thing, s.doing as usize);
        }
    }

    /// One day of weather on everything that stands.
    fn day(&mut self, l: &Island) {
        self.worn.iter_mut().for_each(|w| *w *= 1.0 - HEALS);
        let (gust, rain, shake) = (l.sky.gust(), l.sky.rain, l.below.shake);
        let air = Air {
            heat: f64::from(l.sky.heat),
            damp: if rain > 0.02 { 0.95 } else { 0.5 },
            ..Air::default()
        };
        for k in 0..self.standing.len() {
            let ways = &self.ways;
            let s = &mut self.standing[k];
            s.age += 1;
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
            self.lose(k, |_, kind, luck| {
                // Wind tears at what is weak, rain washes away what goes soft in it, and what is foul crumbles.
                let soft = if kind.pull_wet < kind.pull * 0.6 { rain * 0.6 } else { 0.0 };
                let torn = (0.0015 + 0.03 * (gust - 0.9).max(0.0) + 0.1 * shake) / kind.pull;
                luck.unit() < torn + soft + 0.03 * kind.lump.foul as f32
            });
        }
    }

    pub fn digest(&self, d: &mut Digest) {
        d.number(self.chance.clone().draw());
        for s in &self.standing {
            d.number(u64::from(s.id) << 8 | u64::from(s.doing));
            d.number(looks(&s.thing));
            s.at.iter().chain(&s.gives).for_each(|v| d.real(*v));
        }
        self.worn.iter().for_each(|v| d.real(*v));
    }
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
            let [x, z] = marks.standing[k].at;
            // A stone or a bolt breaks it, the harder the more of it.
            let hit = |b: &&crate::meet::Blow| (b.at[0] - x) * (b.at[0] - x) + (b.at[1] - z) * (b.at[1] - z) < b.wide * b.wide;
            if let Some(force) = meet.blows.iter().filter(hit).map(|b| b.force).reduce(f32::max) {
                marks.lose(k, |_, _, luck| luck.unit() < force);
            }
            // Sparks from a fire right beside it, or a wood burning around it.
            if shared.step.is_multiple_of(crate::fires::MOMENT) {
                let wood = island.fire[cell(x, z)] > 0.0;
                let close = fires.nearest(x, z).is_some_and(|(f, away)| away < 1.3 && marks.chance.unit() < f.power * 0.01);
                if wood || close {
                    let fuel = kindle::fuel(&marks.standing[k].thing);
                    if fuel.mass() > 0.5 {
                        fires.feed(x, z, fuel);
                        marks.lose(k, |_, kind, _| kind.burns > 0.05);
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
