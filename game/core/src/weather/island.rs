//! The land itself.

use super::{
    nature::Nature,
    watch::{News, Watcher},
};
use crate::{
    chance::Chance,
    digest::Digest,
    maths::{cos, sin, sqrt},
};
use serde::{Deserialize, Serialize};

/// Cells along one side.
pub const SIDE: usize = 64;
/// How many of them the home land takes up, in the middle. Around it is the sea, and somewhere in it another shore.
pub const HOME: usize = 40;
/// Days in a year.
pub const YEAR: u32 = 120;

/// What a player may set before a world begins. 1 is like Earth, except warmth.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Dials {
    /// Degrees warmer or colder than a mild coast, -10 to 12.
    pub warmth: f32,
    /// How much water the sea gives to the air, 0.3 to 2.5.
    pub rain: f32,
    /// How far summer and winter lie apart, 0 to 2.
    pub seasons: f32,
    /// Water runs faster and slopes slide sooner when it is high, 0.4 to 2.
    pub gravity: f32,
    /// How wildly the weather swings, 0 to 2.5.
    pub temper: f32,
    /// How restless the ground is, 0 to 3.
    pub below: f32,
}
impl Default for Dials {
    fn default() -> Self {
        Self {
            warmth: 0.0,
            rain: 1.0,
            seasons: 1.0,
            gravity: 1.0,
            temper: 1.0,
            below: 1.0,
        }
    }
}

/// What hangs over the whole island today.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Sky {
    /// Degrees at the shore.
    pub heat: f32,
    pub sun: f32,
    /// 0 clear, 1 covered.
    pub cloud: f32,
    /// Water falling today, before hills change it.
    pub rain: f32,
    pub wind: [f32; 2],
    /// The way the wind blows, in radians.
    pub way: f32,
    /// A slow drift in the warmth of the sea, and a restless swing from day to day.
    pub drift: f32,
    pub mood: f32,
    /// How warm the far sea is this year or two, and how much ash hides the sun, 0 to 1.
    pub sea: f32,
    pub veil: f32,
    /// What a storm in the god's hand has gathered. At 1 it strikes.
    pub charge: f32,
    /// Where lightning struck.
    pub bolt: Option<u32>,
}

impl Sky {
    /// How hard the wind blows.
    pub fn gust(&self) -> f32 {
        sqrt(self.wind[0] * self.wind[0] + self.wind[1] * self.wind[1])
    }
}

/// What builds up in the ground.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Below {
    pub strain: f32,
    pub magma: f32,
    /// How hard the ground shook today.
    pub shake: f32,
    /// Days the mountain stays open.
    pub open: u32,
    /// The cell where it opens.
    pub vent: u32,
}

/// Every list has one entry per cell, row by row. Depths are in metres.
#[derive(Clone, Serialize, Deserialize)]
pub struct Island {
    pub dials: Dials,
    pub nature: Nature,
    pub day: u32,
    pub chance: Chance,
    pub sky: Sky,
    pub below: Below,
    /// Another shore across the sea: the cell in its middle, and how many cells it reaches from there.
    pub far: [f32; 3],
    /// Bare rock. Zero or less is sea.
    pub rock: Vec<f32>,
    /// What the soil is like: 0 heavy clay, 1 loose sand that lets water through and feeds little.
    pub sandy: Vec<f32>,
    /// What the rock below is.
    pub bed: Vec<Bed>,
    pub soil: Vec<f32>,
    /// Water held in the soil, and water standing on it.
    pub damp: Vec<f32>,
    pub pool: Vec<f32>,
    /// Water that sank below the roots. It creeps downhill and comes out again as springs.
    pub deep: Vec<f32>,
    pub snow: Vec<f32>,
    /// How thick the ice is on a pool, or on the sea along the shore.
    pub ice: Vec<f32>,
    /// Water that ran off today: where the streams are.
    pub flow: Vec<f32>,
    /// 0 bare, about 1 forest.
    pub plant: Vec<f32>,
    /// What share each sort of plant has of it, and how tall the trees have grown, 0 to 1: see `woods.rs`.
    pub sorts: Vec<[f32; super::woods::SORTS]>,
    pub tall: Vec<f32>,
    pub dead: Vec<f32>,
    /// Goodness left by what rotted here, clay baked hard by fires, and a god's rain still at work. In `fertile.rs`.
    pub rich: Vec<f32>,
    pub baked: Vec<f32>,
    pub fresh: Vec<f32>,
    /// Sick plants above 0, and below 0 those that are safe from it for now.
    pub ill: Vec<f32>,
    pub ash: Vec<f32>,
    pub fire: Vec<f32>,
    pub lava: Vec<f32>,
    /// Land cells, highest first, so water can go down in one sweep.
    pub order: Vec<u32>,
    /// What lies there of stars that fell.
    pub stars: Vec<super::star::Star>,
    /// The day the last one fell.
    pub fell: Option<u32>,
    pub watcher: Watcher,
    pub news: Vec<News>,
}

/// Kinds of bedrock. Each covers a stretch of land and leaves its own things lying about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Bed {
    Granite,
    /// White rock full of shells, with flint in it.
    Chalk,
    /// Granite with veins of green ore.
    Green,
    /// Rusty rock and heavy black sand.
    Red,
}

/// A smooth field of chance, about -1 to 1: waves of many lengths laid over each other.
struct Waves(Vec<[f32; 4]>);
impl Waves {
    fn new(chance: &mut Chance, first: f32, step: f32, count: u32) -> Self {
        let wave = |i: u32| {
            let (tight, i) = (first + i as f32 * step, i as f32);
            let mut lean = || (chance.unit() - 0.5) * tight * 2.0;
            [lean(), lean(), chance.unit() * 6.3, 1.0 / (1.0 + i * 0.55)]
        };
        Self((0..count).map(wave).collect())
    }
    fn at(&self, x: f32, y: f32) -> f32 {
        self.0.iter().map(|[a, b, c, tall]| sin(a * x + b * y + c) * tall).sum()
    }
}

/// How far the soil of a whole island may lean towards clay or sand, in the measure of its waves.
const LEANS: f32 = 0.25;
/// How deep the sea is at most, in the measure of `rock`.
const DEEP: f32 = -12.0;
/// How many cells of water lie between the home land and the other shore.
const WATER: [f32; 2] = [7.5, 11.0];

pub const NEAR: [(i32, i32); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1), (1, -1), (-1, 1)];

/// The cells around a cell, with the way to each.
pub fn around(i: usize) -> impl Iterator<Item = (usize, i32, i32)> {
    let (x, y) = ((i % SIDE) as i32, (i / SIDE) as i32);
    let inside = 0..SIDE as i32;
    NEAR.into_iter()
        .filter(move |(a, b)| inside.contains(&(x + a)) && inside.contains(&(y + b)))
        .map(move |(a, b)| (((y + b) * SIDE as i32 + x + a) as usize, a, b))
}

impl Island {
    /// The plain land with these settings.
    pub fn new(seed: u64, dials: Dials) -> Self {
        Self::with(seed, Nature::plain(dials))
    }

    pub fn with(seed: u64, nature: Nature) -> Self {
        let mut chance = Chance::new(seed, "weather", 0);
        let none = || vec![0.0f32; SIDE * SIDE];
        let waves = Waves::new(&mut chance, 0.12, 0.05, 14);
        // A ridge runs across the island and bends, so people on either side seldom meet.
        let (turn, bend) = (chance.unit() * std::f32::consts::PI, chance.between(-0.5, 0.5));
        let half = HOME as f32 / 2.0;
        let edge = (SIDE - HOME) as f32 / 2.0;
        let mut rock = none();
        let (mut top, mut vent) = (-9.0f32, 0);
        for (i, high) in rock.iter_mut().enumerate() {
            let (x, y) = ((i % SIDE) as f32 - edge, (i / SIDE) as f32 - edge);
            let (dx, dy) = ((x - half + 0.5) / half, (y - half + 0.5) / half);
            let (along, across) = (dx * cos(turn) + dy * sin(turn), dy * cos(turn) - dx * sin(turn));
            let ridge = (1.0 - (across - bend * along * along).abs() / 0.3).max(0.0);
            // How far down it is from the nearest hump, 0 on top of it. At 1 a hump has gone below the sea.
            let (mut out, mut next) = (f32::MAX, f32::MAX);
            for [a, b, wide] in &nature.humps {
                let far = ((dx - a) * (dx - a) + (dy - b) * (dy - b)) / (wide * wide);
                (out, next) = if far < out { (far, out) } else { (out, next.min(far)) };
            }
            // Halfway between two humps the sea may run through.
            let between = (1.0 - (next - out) / 0.55).max(0.0) * nature.strait;
            *high = (1.0 - out * 1.35) * 5.5 + ridge * ridge * 7.0 * nature.ridge * (1.0 - out).max(0.0) + waves.at(x, y) * 2.3 * (1.0 - out * 0.5) - 1.2 - between * 8.0;
            // Far out nothing but sea.
            let beyond = dx.abs().max(dy.abs()) - 1.0;
            *high = if beyond > 0.0 { high.min(-3.0 * beyond) } else { *high }.max(DEEP);
            if *high > top {
                (top, vent) = (*high, i as u32);
            }
        }
        let far = Self::another_shore(&mut rock, &mut chance);
        let mut land = Self {
            dials: nature.dials,
            nature,
            day: 0,
            chance,
            sky: Sky { heat: 15.0, ..Sky::default() },
            below: Below { vent, ..Below::default() },
            far,
            rock,
            sandy: none(),
            bed: vec![Bed::Granite; SIDE * SIDE],
            soil: none(),
            damp: none(),
            pool: none(),
            deep: none(),
            snow: none(),
            ice: none(),
            flow: none(),
            plant: none(),
            sorts: vec![[0.25; super::woods::SORTS]; SIDE * SIDE],
            tall: none(),
            dead: none(),
            rich: none(),
            baked: none(),
            fresh: none(),
            ill: none(),
            ash: none(),
            fire: none(),
            lava: none(),
            order: vec![],
            stars: vec![],
            fell: None,
            watcher: Watcher::default(),
            news: vec![],
        };
        for i in 0..SIDE * SIDE {
            land.rock[i] *= land.nature.tall / top.max(6.0);
            let high = land.rock[i];
            if high > 0.0 {
                land.soil[i] = (1.4 - high * 0.05).clamp(0.3, 1.4);
                land.damp[i] = 0.5;
                land.plant[i] = 0.6 * (1.2 - high / 16.0).clamp(0.0, 1.0);
            }
        }
        land.lay_ground();
        // From a stream of its own, so that the weather stays as it was.
        super::woods::begin(&mut land, &mut Chance::new(seed, "woods", 0));
        land.sort();
        land
    }

    /// Raise a small island out of the sea, across enough water that nobody swims it, in a place the home land leaves free.
    fn another_shore(rock: &mut [f32], chance: &mut Chance) -> [f32; 3] {
        let wide = chance.between(4.2, 5.6);
        let (want, start) = (chance.between(WATER[0], WATER[1]), chance.unit() * std::f32::consts::TAU);
        let home: Vec<(f32, f32)> = (0..SIDE * SIDE).filter(|i| rock[*i] > 0.0).map(|i| ((i % SIDE) as f32, (i / SIDE) as f32)).collect();
        let (middle, most) = ((SIDE - 1) as f32 / 2.0, (SIDE - 1) as f32 / 2.0 - wide - 1.0);
        let mut best = ([0.0; 3], f32::MAX);
        for n in 0..96 {
            let (way, out) = (start + (n % 24) as f32 / 24.0 * std::f32::consts::TAU, 1.0 - 0.08 * (n / 24) as f32);
            // To the rim of the square sea, so there is more room in the corners.
            let (c, s) = (cos(way), sin(way));
            let out = most * out / c.abs().max(s.abs());
            let (x, y) = (middle + c * out, middle + s * out);
            let water = home.iter().map(|h| (h.0 - x) * (h.0 - x) + (h.1 - y) * (h.1 - y)).fold(f32::MAX, f32::min).sqrt() - wide;
            let off = (water - want).abs() + if water < WATER[0] { 50.0 } else { 0.0 };
            if off < best.1 - 0.5 {
                best = ([x, y, wide], off);
            }
        }
        let [x, y, _] = best.0;
        let waves = Waves::new(chance, 0.35, 0.1, 6);
        for (i, high) in rock.iter_mut().enumerate() {
            let (a, b) = ((i % SIDE) as f32, (i / SIDE) as f32);
            let out = ((a - x) * (a - x) + (b - y) * (b - y)) / (wide * wide);
            if out < 2.5 {
                *high = high.max((1.0 - out) * 4.0 + waves.at(a, b) * 0.9 * (1.0 - out * 0.6).max(0.0));
            }
        }
        best.0
    }

    /// Is this cell on the other side of the sea?
    pub fn beyond(&self, i: usize) -> bool {
        let ([x, y, wide], a, b) = (self.far, (i % SIDE) as f32, (i / SIDE) as f32);
        ((a - x) * (a - x) + (b - y) * (b - y)).sqrt() < wide * 1.6
    }

    /// Where the soil is sand or clay, and which rock lies below. Large stretches, so places differ.
    fn lay_ground(&mut self) {
        let soils = Waves::new(&mut self.chance, 0.16, 0.05, 6);
        let beds = [Waves::new(&mut self.chance, 0.14, 0.04, 5), Waves::new(&mut self.chance, 0.14, 0.04, 5)];
        let edge = (SIDE - HOME) as f32 / 2.0;
        let spot = |i: usize| ((i % SIDE) as f32 - edge, (i / SIDE) as f32 - edge);
        // Every island has its poor and its rich stretches. One that is sand from shore to shore feeds nobody.
        let dry = || (0..SIDE * SIDE).filter(|i| self.rock[*i] > 0.0);
        let mean = dry().map(|i| soils.at(spot(i).0, spot(i).1)).sum::<f32>() / dry().count().max(1) as f32;
        let level = mean.clamp(-LEANS, LEANS) - mean + self.nature.sandy;
        let lean = self.nature.beds;
        for i in 0..SIDE * SIDE {
            let (x, y) = spot(i);
            let shore = (1.0 - self.rock[i] / 1.2).clamp(0.0, 1.0);
            self.sandy[i] = (0.45 + (soils.at(x, y) + level) * 0.42 + shore * 0.5).clamp(0.0, 1.0);
            self.bed[i] = match (beds[0].at(x, y) + lean[0] > 0.0, beds[1].at(x, y) + lean[1]) {
                (true, v) if v > 0.7 => Bed::Green,
                (true, _) => Bed::Granite,
                (false, v) if v > 0.7 => Bed::Red,
                (false, _) => Bed::Chalk,
            };
        }
        // The far shore is of the rock that the home land has least of, or nothing of.
        let all = [Bed::Granite, Bed::Chalk, Bed::Green, Bed::Red];
        let much = |b: &Bed| (0..SIDE * SIDE).filter(|i| self.is_land(*i) && !self.beyond(*i) && self.bed[*i] == *b).count();
        let least = all.into_iter().min_by_key(much).expect("four kinds");
        (0..SIDE * SIDE).filter(|i| self.beyond(*i)).collect::<Vec<_>>().into_iter().for_each(|i| self.bed[i] = least);
    }

    pub fn ground(&self, i: usize) -> f32 {
        self.rock[i] + self.soil[i]
    }
    pub fn is_land(&self, i: usize) -> bool {
        self.rock[i] > 0.0
    }

    /// Slopes change slowly, so this is done once a month.
    pub fn sort(&mut self) {
        let mut order: Vec<u32> = (0..(SIDE * SIDE) as u32).filter(|i| self.is_land(*i as usize)).collect();
        order.sort_by(|a, b| self.ground(*b as usize).total_cmp(&self.ground(*a as usize)));
        self.order = order;
    }

    /// The lowest neighbour, and how far down it is.
    pub fn down(&self, i: usize) -> Option<(usize, f32)> {
        let here = self.ground(i) + self.pool[i];
        let mut best = None;
        let mut most = 0.0;
        for (j, a, b) in around(i) {
            let far = if a != 0 && b != 0 { sqrt(2.0) } else { 1.0 };
            let drop = (here - self.ground(j).max(0.0) - self.pool[j]) / far;
            if drop > most {
                most = drop;
                best = Some((j, drop));
            }
        }
        best
    }

    /// How readily the plants here catch fire. Above 1 for dead, dry leaves; below 0 under snow.
    pub fn tinder(&self, i: usize) -> f32 {
        let wet = (self.damp[i] / self.soil[i].max(0.05) * 1.5).clamp(0.0, 1.0);
        1.0 - wet + (self.dead[i] * 0.6).min(0.25) - if self.snow[i] > 0.02 { 1.0 } else { 0.0 }
    }

    pub fn pass_day(&mut self) {
        self.day += 1;
        for (_, law) in super::DAY {
            law(self);
        }
        if self.day.is_multiple_of(30) {
            self.sort();
        }
        super::watch::watch(self);
    }

    /// Every list that the days read or change.
    pub fn fingerprint(&self, digest: &mut Digest) {
        digest.number(u64::from(self.day));
        digest.number(self.chance.clone().draw());
        let (s, b) = (&self.sky, &self.below);
        [s.way, s.drift, s.mood, s.cloud, s.sea, s.veil, s.charge, b.strain, b.magma].iter().for_each(|v| digest.real(*v));
        digest.number(u64::from(b.open));
        self.bed.iter().for_each(|b| digest.number(*b as u64));
        self.far.iter().for_each(|v| digest.real(*v));
        self.stars.iter().for_each(|s| s.digest(digest));
        digest.number(self.fell.map_or(0, |d| u64::from(d) + 1));
        for list in [
            &self.rock,
            &self.sandy,
            &self.soil,
            &self.damp,
            &self.pool,
            &self.deep,
            &self.snow,
            &self.ice,
            &self.plant,
            &self.tall,
            &self.dead,
            &self.rich,
            &self.baked,
            &self.fresh,
            &self.ill,
            &self.ash,
            &self.fire,
            &self.lava,
        ] {
            list.iter().for_each(|v| digest.real(*v));
        }
        self.sorts.iter().flatten().for_each(|v| digest.real(*v));
    }
}
