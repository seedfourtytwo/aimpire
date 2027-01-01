//! What people leave on the land: things that stay standing where they were used, and ground that feet have worn.
//!
//! Nobody has to know who made something to lie under it. Weather, rot, fire, quakes and falling stones take it down again.
//! The dead plants, the ash and the holes people leave are in the island itself.

use crate::{
    beasts::cell,
    chance::Chance,
    craft::{doings, kindle, looks, Kind, Thing},
    digest::Digest,
    land::{Land, SIDE},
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
const APART: f32 = 3.0;
const ALIKE: f32 = 7.5;
/// How many times as long as one person makes it a thing can get, and what one more pair of hands adds to it, in such lengths.
const LONGEST: f32 = 8.0;
const ADDS: f32 = 0.018;
/// How much of its length a better one takes over from what stood there, and how much more a thing gives for each length it has more.
const TAKEN_OVER: f32 = 0.9;
const ROOM: f32 = 0.05;
/// How much of a day's weather gets at a long thing: each length shields the next.
const OPEN: f32 = 0.35;
/// A thing that gives less than this in all has fallen to rubbish.
const RUBBISH: f32 = 0.25;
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
}

impl Standing {
    /// What it gives with room for more at once: a longer roof, more water swept. Climbing gets no higher.
    pub fn gives(&self, need: usize) -> f32 {
        self.gives[need] * if self.doing == 5 { 1.0 } else { 1.0 + ROOM * (self.long - 1.0) }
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
    /// How worn the ground of each cell is by feet, 0 to 1.
    pub worn: Vec<f32>,
    pub tally: Tally,
    chance: Chance,
    next: u32,
    #[serde(skip, default = "Ways::earth")]
    ways: Ways,
}

impl Marks {
    pub fn new(seed: u64) -> Self {
        Self {
            standing: vec![],
            worn: vec![0.0; SIDE * SIDE],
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
        // Whoever makes something no better for the same puts it on at the end, as far as it is any good.
        if let Some(s) = self.standing.iter_mut().filter(|s| near(s) && s.doing as usize == doing).find(|s| sum(&s.gives) + 0.1 >= worth) {
            s.long += ADDS * (worth / sum(&s.gives)).min(1.0) * (1.0 - s.long / LONGEST);
            return;
        }
        if self.standing.iter().any(|s| near(s) && sum(&s.gives) + 0.1 >= worth) {
            return;
        }
        // What stood there goes into the new one, as far as it was for the same.
        let old = self.standing.iter().filter(|s| near(s) && s.doing as usize == doing).map(|s| s.long).fold(0.0, f32::max);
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
            long: (old * TAKEN_OVER).max(1.0),
        });
    }

    /// The standing thing within `range` metres of a spot that stills a need best.
    pub fn best(&self, need: usize, from: [f32; 2], range: f32) -> Option<&Standing> {
        let near = |s: &&Standing| (s.at[0] - from[0]) * (s.at[0] - from[0]) + (s.at[1] - from[1]) * (s.at[1] - from[1]) < range * range;
        self.standing.iter().filter(near).max_by(|a, b| a.gives(need).total_cmp(&b.gives(need)).then(b.id.cmp(&a.id)))
    }

    /// One like this that stands within reach already, so nobody has to haul it together again.
    pub fn same(&self, thing: &Thing, doing: usize, from: [f32; 2], range: f32) -> Option<&Standing> {
        let near = |s: &&Standing| (s.at[0] - from[0]) * (s.at[0] - from[0]) + (s.at[1] - from[1]) * (s.at[1] - from[1]) < range * range;
        let look = looks(thing);
        self.standing.iter().filter(|s| s.doing as usize == doing).filter(near).find(|s| looks(&s.thing) == look)
    }

    /// Feet on the ground: the plants suffer and a path shows.
    pub fn tread(&mut self, l: &mut Island, i: usize) {
        self.worn[i] += (1.0 - self.worn[i]) * 0.0012;
        l.plant[i] *= 0.99995;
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
        self.worn.iter_mut().for_each(|w| *w *= 0.985);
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
            self.lose(k, OPEN, |_, kind, luck| {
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
            d.real(s.long);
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
                marks.lose(k, 1.0, |_, _, luck| luck.unit() < force);
            }
            // Sparks from a fire right beside it, or a wood burning around it.
            if shared.step.is_multiple_of(crate::fires::MOMENT) {
                let wood = island.fire[cell(x, z)] > 0.0;
                let close = fires.nearest(x, z).is_some_and(|(f, away)| away < 1.3 && marks.chance.unit() < f.power * 0.01);
                if wood || close {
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
