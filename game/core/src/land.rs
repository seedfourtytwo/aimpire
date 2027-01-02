//! The ground everything stands on: the island of `weather/`, in metres. The weather changes the island once a day,
//! and this keeps the heights that stones, hands and people meet in step with it.

use crate::{
    beasts::{self, Beasts},
    digest::Digest,
    fires::Fires,
    marks::{Marks, METRES},
    matter::Lump,
    meet::Meetings,
    weather::{hours, Dials, Island, Nature, YEAR},
};
use serde::{Deserialize, Serialize};

/// Corners along one side, one for each cell of the island, and metres between two of them.
pub const SIDE: usize = crate::weather::SIDE;
pub const GAP: f32 = 2.0;
/// Metres that one step of the island's own height is here. The sea lies at 0.
pub const TALL: f32 = 0.75;
/// The ground is built again for the stones once a corner has moved this far, in metres.
const MOVED: f32 = 0.04;

#[derive(Clone, Serialize, Deserialize)]
pub struct Land {
    pub island: Island,
    /// How far today has come, 0 to 1, from dawn to dawn.
    pub hour: f32,
    pub beasts: Beasts,
    pub fires: Fires,
    pub marks: Marks,
    /// Blows, bodies in the air and carved stones.
    pub meet: Meetings,
    /// Metres, row by row: `heights[z * SIDE + x]`.
    pub heights: Vec<f32>,
    /// Goes up whenever `heights` changes.
    pub shaped: u32,
    /// Which shore each cell belongs to: cells with the same number can be walked or swum between. 0 is the open sea.
    pub shores: Vec<u8>,
}

/// How green the island has to be before anybody lives on it, how much water its soil has to hold, both from 0 to 1, and
/// how many years it may take.
const ENOUGH: f32 = 0.4;
const DAMP: f32 = 0.25;
const WAITS: u32 = 12;
/// How many cells from a shore somebody still swims out. Two shores up to twice as far apart are one.
const SWUM: i32 = 2;
/// How cold the far sea may be when they arrive.
const COLD: f32 = -0.15;

/// Whether somebody who arrives with nothing finds food and water.
fn feeds(l: &Island) -> bool {
    let mean = |of: &dyn Fn(usize) -> f32| l.order.iter().map(|i| of(*i as usize)).sum::<f32>() / l.order.len().max(1) as f32;
    mean(&|i| l.plant[i]) > ENOUGH && mean(&|i| l.damp[i] / l.soil[i].max(0.05)) > DAMP
}

impl Land {
    /// An island that has already seen two years of weather, so its streams, woods and bare spots are its own.
    pub fn new(seed: u64, dials: Dials) -> Self {
        Self::on(seed, Island::new(seed, dials))
    }

    /// A land with a nature of its own. If nobody could live there even after years, it is one closer to the plain land.
    pub fn wild(seed: u64, dials: Dials) -> Self {
        for wild in [1.0, 0.7, 0.4] {
            let land = Self::on(seed, Island::with(seed, Nature::of(seed, dials, wild)));
            if feeds(&land.island) {
                return land;
            }
        }
        Self::new(seed, dials)
    }

    fn on(seed: u64, mut island: Island) -> Self {
        (0..2 * YEAR).for_each(|_| island.pass_day());
        // Nor do they set out in a run of cold years: the first ones know nothing yet, and one cold spring was the end of them all.
        // After a great fire or an eruption, or in a drought, nothing feeds anybody. People and animals come once it is over.
        for _ in 0..WAITS {
            if feeds(&island) && island.sky.sea > COLD {
                break;
            }
            (0..YEAR).for_each(|_| island.pass_day());
        }
        // What fell before anybody came is rust by now. The first star is one they see fall.
        island.stars.clear();
        island.fell = None;
        let heights = tops(&island);
        let shores = shores(&island);
        let beasts = Beasts::new(seed, &island);
        let fires = Fires::new(seed);
        Self {
            island,
            hour: 0.0,
            beasts,
            fires,
            marks: Marks::new(seed),
            meet: Meetings::default(),
            heights,
            shaped: 0,
            shores,
        }
    }

    pub fn pass_day(&mut self) {
        self.island.pass_day();
        self.shores = shores(&self.island);
        let now = tops(&self.island);
        if now.iter().zip(&self.heights).any(|(a, b)| (a - b).abs() > MOVED) {
            self.heights = now;
            self.shaped += 1;
        }
    }

    /// The heights again, at once, after the god moved the ground.
    pub fn reshape(&mut self) {
        self.heights = tops(&self.island);
        self.shaped += 1;
    }

    /// How light it is, from 0 in the night to 1.
    pub fn light(&self) -> f32 {
        hours::light(self.hour)
    }
    /// How deep somebody stands below the water's edge here, in metres below 0. Ice that carries is as good as land.
    pub fn footing(&self, x: f32, z: f32) -> f32 {
        let high = self.height(x, z);
        if high < 0.0 && self.island.ice[crate::beasts::cell(x, z)] > crate::weather::seldom::CARRIES {
            0.0
        } else {
            high
        }
    }
    /// Is there a way between two cells, on foot or across water that somebody can swim?
    pub fn reaches(&self, a: usize, b: usize) -> bool {
        self.shores[a] == self.shores[b] && self.shores[a] > 0
    }
    /// Degrees in the open now, at the shore.
    pub fn heat(&self) -> f32 {
        hours::heat(&self.island.sky, self.hour)
    }

    /// Metres from the middle of the land to its edge.
    pub fn reach() -> f32 {
        (SIDE - 1) as f32 * GAP / 2.0
    }

    /// Height of the ground at a spot in metres, with the middle of the land at (0, 0).
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let at = |v: f32| ((v + Self::reach()) / GAP).clamp(0.0, (SIDE - 1) as f32 - 0.001);
        let (gx, gz) = (at(x), at(z));
        let (i, j) = (gx as usize, gz as usize);
        let (u, v) = (gx - i as f32, gz - j as f32);
        let h = |a: usize, b: usize| self.heights[b * SIDE + a];
        mix(mix(h(i, j), h(i + 1, j), u), mix(h(i, j + 1), h(i + 1, j + 1), u), v)
    }

    /// The same by name, for whoever only needs to know what there is. Meat that stinks is left alone.
    pub fn lies(&self, i: usize) -> Vec<&'static str> {
        let mut all = self.island.lies(i);
        for r in self.beasts.remains.iter().filter(|r| beasts::cell(r.x, r.z) == i) {
            let good = |p: usize| r.kg(p) > 0.3 && r.of[p].foul < 0.35;
            all.extend(["meat", "fat", "hide", "bone"].iter().enumerate().filter(|(p, _)| good(*p)).map(|(_, name)| name));
        }
        all
    }

    /// Everything someone could pick up at this cell: what the ground offers, and what is left of the dead.
    pub fn matter_at(&self, i: usize) -> Vec<Lump> {
        let mut all = self.island.matter_at(i);
        for r in self.beasts.remains.iter().filter(|r| beasts::cell(r.x, r.z) == i) {
            all.extend(r.of.iter().filter(|t| t.mass() > 0.05));
        }
        all
    }

    /// How worn by feet the ground is at a spot in metres, 0 to 1, and even between two measured spots.
    pub fn worn(&self, x: f32, z: f32) -> f32 {
        let at = |v: f32| (v + METRES as f32 / 2.0 - 0.5).clamp(0.0, METRES as f32 - 1.001);
        let (x, z) = (at(x), at(z));
        let (i, j, u, v) = (x as usize, z as usize, x.fract(), z.fract());
        let w = |a: usize, b: usize| self.marks.worn[b * METRES + a];
        (w(i, j) * (1.0 - u) + w(i + 1, j) * u) * (1.0 - v) + (w(i, j + 1) * (1.0 - u) + w(i + 1, j + 1) * u) * v
    }

    pub fn digest(&self, digest: &mut Digest) {
        self.island.fingerprint(digest);
        self.beasts.digest(digest);
        self.fires.digest(digest);
        self.marks.digest(digest);
        self.meet.digest(digest);
        self.heights.iter().for_each(|h| digest.real(*h));
        self.shores.iter().for_each(|s| digest.number(u64::from(*s)));
    }
}

fn tops(island: &Island) -> Vec<f32> {
    (0..SIDE * SIDE).map(|i| island.ground(i) * TALL).collect()
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Number the shores. Land, and ice that carries, belongs together with everything near enough to swim to.
fn shores(l: &Island) -> Vec<u8> {
    let firm = |i: usize| l.is_land(i) || l.ice[i] > crate::weather::seldom::CARRIES;
    let mut of = vec![0u8; SIDE * SIDE];
    let mut near = vec![false; SIDE * SIDE];
    for i in (0..SIDE * SIDE).filter(|i| firm(*i)) {
        let (x, z) = ((i % SIDE) as i32, (i / SIDE) as i32);
        for (a, b) in (-SWUM..=SWUM).flat_map(|a| (-SWUM..=SWUM).map(move |b| (a, b))) {
            let (x, z) = (x + a, z + b);
            if (0..SIDE as i32).contains(&x) && (0..SIDE as i32).contains(&z) {
                near[z as usize * SIDE + x as usize] = true;
            }
        }
    }
    let mut next = 0;
    for start in 0..SIDE * SIDE {
        if !near[start] || of[start] > 0 {
            continue;
        }
        next += 1;
        let mut open = vec![start];
        of[start] = next;
        while let Some(i) = open.pop() {
            for (j, _, _) in crate::weather::island::around(i) {
                if near[j] && of[j] == 0 {
                    of[j] = next;
                    open.push(j);
                }
            }
        }
    }
    of
}
