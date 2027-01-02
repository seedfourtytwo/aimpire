//! Tribes: a home, what lies around it, and how well they ever did.

use super::{
    beliefs::Record,
    body::far,
    bonds::Rift,
    ground::{cell, middle, RANGE, RAW},
    hands::Hands,
    life::{What, DIFFER, GROWN, OLD},
    Body, People,
};
use crate::{
    craft::{doings::DOINGS, Kind, Place},
    digest::Digest,
    land::{Land, GAP, SIDE},
    matter::{nature, Ways},
    minds::nature::Nature,
    weather::DAY_STEPS,
};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// How much the first people of a land like or dislike a doing at most, before they ever did it. Half of it is their own.
const TASTES: f32 = 0.3;

/// How many tribes a land begins with, and how many people each.
pub const TRIBES: usize = 2;
const PEOPLE: usize = 8;
/// Homes lie at least this far apart, in metres, so that people meet strangers seldom.
pub(super) const APART: f32 = 30.0;
/// How much one length of what stands within so many metres of a spot counts when they choose where to live, in spots full of food.
const HOLDS: f32 = 1.0;
const BUILT: f32 = 8.0;
/// How far a tribe moves its home at most, along each side.
const WANDER: f32 = 14.0;

#[derive(Serialize, Deserialize)]
pub struct Tribe {
    pub home: [f32; 2],
    /// What lies within reach today.
    pub place: Place,
    /// Everything that ever lay within reach, one bit each in the order of `nature::ALL`.
    pub seen: u32,
    /// Pieces of stuffs from elsewhere, in the order of `nature::ALL`. Only these are counted; what the own land has is there for all.
    pub have: [u8; KINDS],
    /// How much good they think such a piece does them. It begins as mere curiosity.
    pub prizes: f32,
    /// The most good each doing ever did anyone here.
    pub best: Vec<f32>,
    /// What really happened when, for the player to compare with what they believe.
    pub record: Record,
    /// When they last did something in sight of strangers.
    pub met: Option<u64>,
    /// How often they did each doing lately. Each day counts a fifth less than the next.
    pub spent: Vec<f32>,
    /// Where the god did something they will not forget soon.
    pub spots: Vec<super::Spot>,
    /// Where strangers drove them off. They go elsewhere for a while, and so each people comes to have ground of its own.
    pub shuns: Vec<super::Spot>,
    /// Two groups inside that keep apart.
    pub rift: Rift,
    /// Whether anybody here ever ate what was put by.
    pub kept: bool,
    /// The one they all listen to, if there is one.
    pub voice: Option<u32>,
    /// For each doing, the steps of the first and the last praise that made them like it. It begins anew once nothing of that is left.
    pub taught: Vec<Option<[u64; 2]>>,
    /// Rites done here, for the player.
    pub customs: Vec<super::rites::Custom>,
    /// What half of them hold to, if there is such a thing.
    pub creed: Option<super::creed::Shared>,
    /// How they watch the god, and how well they guess it.
    pub watch: super::guess::Watch,
    /// The best of what the last of them knew, by work and doing. New peoples may find it one day.
    pub legacy: Vec<(u32, u8)>,
    /// How they are fed, for the player.
    pub fare: super::fare::Fare,
    /// When the wind last took somebody of them out to sea.
    pub swept: Option<u64>,
}

/// How many stuffs there are.
pub const KINDS: usize = nature::ALL.len();

/// All stuffs that can lie on the ground, worked out once.
pub(super) fn kinds() -> &'static [Kind] {
    static KINDS: OnceLock<Vec<Kind>> = OnceLock::new();
    KINDS.get_or_init(|| {
        let ways = Ways::earth();
        (0..nature::ALL.len())
            .map(|n| Kind {
                from: 1 << n,
                ..Kind::new(&(nature::ALL[n].1)(), &ways)
            })
            .collect()
    })
}

/// The cells within reach of a spot.
pub(super) fn near(home: usize) -> impl Iterator<Item = usize> {
    let reach = RANGE / GAP;
    let (hx, hz) = ((home % SIDE) as f32, (home / SIDE) as f32);
    (0..SIDE * SIDE).filter(move |i| {
        let (x, z) = ((i % SIDE) as f32 - hx, (i / SIDE) as f32 - hz);
        x * x + z * z <= reach * reach
    })
}

/// What lies within reach of a spot, one bit each.
fn lying(land: &Land, home: usize) -> u32 {
    near(home)
        .flat_map(|i| land.lies(i))
        .filter_map(|name| nature::ALL.iter().position(|n| n.0 == name))
        .fold(0, |all, n| all | 1 << n)
}

impl Tribe {
    fn new(home: usize) -> Self {
        Self {
            swept: None,
            home: middle(home),
            place: Place {
                fire: false,
                ..Place::new(Ways::earth(), &[])
            },
            seen: 0,
            have: [0; KINDS],
            prizes: super::stars::WONDERS,
            best: vec![0.0; DOINGS],
            record: Record::default(),
            met: None,
            spent: vec![0.0; DOINGS],
            spots: vec![],
            shuns: vec![],
            rift: Rift::default(),
            kept: false,
            legacy: vec![],
            fare: super::fare::Fare::default(),
            voice: None,
            taught: vec![None; DOINGS],
            customs: vec![],
            creed: None,
            watch: Default::default(),
        }
    }
    /// A people that left another. It remembers what it saw and did there, and has its own story from here on.
    pub(super) fn from(home: [f32; 2], old: &Tribe) -> Self {
        Self {
            seen: old.seen,
            kept: old.kept,
            voice: None,
            taught: old.taught.clone(),
            customs: old.customs.clone(),
            creed: None,
            watch: old.watch.clone(),
            best: old.best.clone(),
            spent: old.spent.clone(),
            spots: old.spots.clone(),
            place: Place { fire: false, ..old.place.clone() },
            ..Self::new(cell(home))
        }
    }
    pub fn digest(&self, digest: &mut Digest) {
        self.home.iter().chain(&self.best).for_each(|x| digest.real(*x));
        digest.number(u64::from(self.seen));
        self.watch.digest(digest);
        self.have.iter().for_each(|n| digest.number(u64::from(*n)));
        digest.real(self.prizes);
        digest.number(self.place.around.iter().fold(0, |all, k| all | u64::from(k.from)));
        digest.number(self.met.map_or(0, |m| m + 1));
        digest.number(self.swept.map_or(0, |s| s + 1));
        digest.number(u64::from(self.kept));
        self.taught.iter().flatten().flatten().for_each(|t| digest.number(*t));
        self.rift.digest(digest);
        self.customs.iter().for_each(|c| c.digest(digest));
    }
}

impl People {
    /// A tribe where most lack something moves on in the morning, like a herd: of a few spots it can walk to, the one that
    /// offers most of it, if that is clearly better than here. What stands there counts too, whoever built it: a people is slow to leave
    /// what it has built, and an empty old home draws those who pass. Nobody moves next to strangers.
    pub(super) fn move_on(&mut self, step: u64, land: &Land) {
        for t in 0..self.tribes.len() {
            let own: Vec<&Body> = self.bodies.iter().filter(|b| b.tribe as usize == t).collect();
            let lack = |need: usize| own.iter().filter(|b| b.wants[need] > 0.75).count();
            let need = usize::from(lack(1) > lack(0));
            if own.is_empty() || lack(need) * 2 < own.len() {
                continue;
            }
            let offers = |home: usize| -> f32 { near(home).map(|i| self.ground.gives(land, i, [0, RAW][need])).sum::<f32>() + HOLDS * land.marks.around(middle(home), BUILT) };
            let here = cell(self.tribes[t].home);
            let mut best = (here, offers(here) * 1.2 + 1.0);
            for _ in 0..16 {
                let to = [0, 1].map(|k| self.tribes[t].home[k] + self.luck.between(-WANDER, WANDER));
                let there = cell(to);
                let strangers = self.tribes.iter().enumerate().any(|(o, other)| o != t && far(other.home, to) < APART * 0.6);
                if !strangers && land.reaches(here, there) && land.island.is_land(there) && land.island.pool[there] < 0.05 && offers(there) > best.1 {
                    best = (there, offers(there));
                }
            }
            if best.0 != here {
                self.tribes[t].home = middle(best.0);
                self.tell(step, t as u8, What::Moved { lack: need as u8 });
            }
        }
    }

    /// See what lies around each home today.
    pub(super) fn look_around(&mut self, land: &Land) {
        for tribe in &mut self.tribes {
            let lies = lying(land, cell(tribe.home));
            tribe.seen |= lies;
            tribe.place.around = kinds().iter().filter(|k| k.from & lies != 0).cloned().collect();
            tribe.reach();
        }
    }

    /// Choose where the first people wake up: spots where something grows and water is near, as unlike each other as the land allows.
    pub(super) fn settle(&mut self, step: u64, land: &Land) {
        let good = |i: usize| {
            let l = &land.island;
            // Dry and level if the land has such a spot today. It always finds one, also after a flood.
            let dry = 1.0 - (l.pool[i] * 2.0).min(1.0) + if l.down(i).is_none_or(|(_, drop)| drop < 1.0) { 0.5 } else { 0.0 };
            let room = near(i).filter(|j| l.is_land(*j) && l.pool[*j] < 0.5).count() as f32 / near(i).count() as f32;
            // What bare hands can pick here. The first people know nothing else, so this has to carry them until they do.
            let grows: f32 = near(i).map(|j| self.ground.gives(land, j, RAW)).sum();
            let wet: f32 = near(i).map(|j| self.ground.gives(land, j, 0)).sum();
            (l.is_land(i) && !l.beyond(i) && l.lava[i] < 0.01).then(|| dry + room.min(0.7) * 3.0 + (grows / 40.0).min(1.0) * 3.0 + (wet / 20.0).min(1.0) * 2.0)
        };
        // What a spot is like: which stuffs lie there and how much each doing gives.
        let like = |i: usize| -> Vec<f32> {
            let lies = lying(land, i);
            let gives = |doing| near(i).map(|j| self.ground.gives(land, j, doing)).sum::<f32>() / near(i).count() as f32;
            (0..19).map(|n| (lies >> n & 1) as f32).chain([0, 2, 3, 5].map(|d| gives(d) * 6.0)).collect()
        };
        let mut spots: Vec<(usize, f32)> = (0..SIDE * SIDE).filter_map(|i| Some((i, good(i)?))).collect();
        spots.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        spots.truncate((spots.len() / 4).max(TRIBES));
        let mut spots: Vec<(usize, f32, Vec<f32>)> = spots.into_iter().map(|(i, good)| (i, good, like(i))).collect();
        let mut homes: Vec<(usize, f32, Vec<f32>)> = vec![];
        while homes.len() < TRIBES && !spots.is_empty() {
            let unlike = |s: &(usize, f32, Vec<f32>)| {
                let apart = |h: &(usize, f32, Vec<f32>)| {
                    let away = far(middle(s.0), middle(h.0));
                    (away / APART).min(1.0) * 20.0 + s.2.iter().zip(&h.2).map(|(a, b)| (a - b).abs()).sum::<f32>()
                };
                homes.iter().map(apart).fold(1e6, f32::min) + s.1
            };
            let (mut at, mut most) = (0, f32::MIN);
            for (n, s) in spots.iter().enumerate() {
                let much = unlike(s);
                if much > most {
                    (at, most) = (n, much);
                }
            }
            homes.push(spots.swap_remove(at));
        }
        let first = self.tribes.len();
        self.tribes.extend(homes.iter().map(|h| Tribe::new(h.0)));
        self.look_around(land);
        for t in first..self.tribes.len() {
            // Each people comes from somewhere: it is like itself, and has its own small likes and dislikes.
            let like = Nature::default().near(0.8, &mut self.luck);
            let tastes: [f32; DOINGS] = std::array::from_fn(|_| self.luck.between(-TASTES, TASTES));
            for _ in 0..PEOPLE {
                let home = self.tribes[t].home;
                let at = [0, 1].map(|k| home[k] + self.luck.between(-1.5, 1.5));
                let hands = Hands {
                    bodies: &mut [],
                    tribes: &[],
                    gives: 0.0,
                    stands: false,
                    skill: 0.0,
                };
                let id = self.minds.birth(step, None, &hands);
                let (nature, own): (_, [f32; DOINGS]) = (like.near(0.3, &mut self.luck), tastes.map(|v| v + self.luck.between(-TASTES, TASTES) / 2.0));
                for p in self.minds.people.iter_mut().filter(|p| p.id == id) {
                    p.nature = nature;
                    p.likes.iter_mut().zip(own).for_each(|(l, v)| l.much = v);
                }
                let days = self.luck.between(GROWN as f32, OLD as f32 * 0.6);
                let build = 1.0 + self.luck.between(-DIFFER, DIFFER);
                self.bodies.push(Body {
                    build,
                    ..Body::new(id, t as u8, step as i64 - (days * DAY_STEPS as f32) as i64, None, at)
                });
            }
        }
    }
}
