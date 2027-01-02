//! Carried off by the wind, and washed up somewhere.
//!
//! Nobody knows that there is another shore, and nobody is told. Whoever fishes from a thing that floats is carried out to sea when the wind
//! blows off the land harder than they can paddle. Out of sight of land only the wind decides. Whoever ends up where they cannot get home makes
//! a home there, and the same way leads back.

use super::{
    body::far,
    bonds::{AT_ONCE, PEOPLES},
    ground::{cell, middle, RAW, WADES},
    life::What,
    names::Topic,
    senses::Sense,
    tribe::near,
    Goal, People, Tribe,
};
use crate::{
    craft::Thing,
    land::{Land, SIDE},
    weather::DAY_STEPS,
};

/// The doing that sets a thing on water and oneself on the thing, by its place in `craft/doings.rs`, and how heavy whoever does it is there.
const FLOATS: usize = 2;
const LOAD: f32 = 4.0;
/// Metres a second that a wind of 1 drives a thing on the water, and that somebody paddles with their hands.
const DRIVES: f32 = 0.5;
const PADDLES: f32 = 0.62;
/// From how far somebody low on the water sees a shore, in metres.
const SEES: f32 = 13.5;
/// The sea runs round the land, the same way for ever, at so many metres a second.
const RUNS: f32 = 0.5;
/// Whoever lies still on the water needs so much of what a body needs.
pub(super) const IDLES: f32 = 0.5;
/// Steps in which others of the same people are taken by the same gust, and for how long nobody goes out in such a wind afterwards.
const TOGETHER: u64 = DAY_STEPS / 30;
const DAUNTED: u64 = DAY_STEPS * 15;
/// How far inland somebody washed up looks for a place to stay.
const INLAND: f32 = 12.0;
/// And how far from the home of anybody who lives there.
const ASIDE: f32 = 12.0;
/// From how far others see somebody being taken.
const FEARED: f32 = 20.0;

const ASLANT: f32 = std::f32::consts::FRAC_1_SQRT_2;
/// Eight ways to look.
const WAYS: [[f32; 2]; 8] = [
    [1.0, 0.0],
    [ASLANT, ASLANT],
    [0.0, 1.0],
    [-ASLANT, ASLANT],
    [-1.0, 0.0],
    [-ASLANT, -ASLANT],
    [0.0, -1.0],
    [ASLANT, -ASLANT],
];

fn sea(land: &Land, [x, z]: [f32; 2]) -> bool {
    land.footing(x, z) < -0.1
}

impl People {
    /// Somebody just fished from `thing` at a spot. True if the wind takes them out.
    pub fn carried_off(&mut self, i: usize, step: u64, doing: usize, thing: &Thing, land: &Land) -> bool {
        let wind = land.island.sky.wind;
        let gust = land.island.sky.gust();
        if doing != FLOATS || gust * DRIVES < PADDLES * 1.05 || !thing.floats(LOAD).is_some_and(|f| f.2 > 0) {
            return false;
        }
        let at = self.bodies[i].at;
        // Once the wind has taken somebody, their people stay off the water for a while when it blows. But those who were out together go together.
        let tribe = self.bodies[i].tribe as usize;
        if self.tribes[tribe].swept.is_some_and(|s| (TOGETHER..DAUNTED).contains(&(step - s))) {
            return false;
        }
        let out = |far: f32| [0, 1].map(|k| at[k] + wind[k] / gust * far);
        if ![3.0, 6.0, 9.0].iter().all(|f| sea(land, out(*f))) {
            return false;
        }
        let b = &mut self.bodies[i];
        (b.at, b.swims) = (out(2.5), false);
        b.goal = Goal::Adrift {
            thing: Box::new(thing.clone()),
            since: step,
            lost: false,
        };
        // They see from the shore how it takes one of them.
        for k in self.company(i, FEARED).into_iter().chain([i]) {
            self.met_with(k, step, Topic::Sea, Some(doing), &[Sense::Water, Sense::Pain]);
        }
        let swept = &mut self.tribes[tribe].swept;
        if swept.is_none_or(|s| step - s >= DAUNTED) {
            *swept = Some(step);
        }
        true
    }

    /// A turn at sea: the wind drives them, and they paddle for the nearest shore they see.
    pub(super) fn drifts(&mut self, i: usize, step: u64, (thing, since, lost): (Box<Thing>, u64, bool), land: &Land, seconds: f32) {
        let at = self.bodies[i].at;
        let shore = (1..=3)
            .map(|n| n as f32 * SEES / 3.0)
            .flat_map(|d| WAYS.map(|w| (w, [0, 1].map(|k| at[k] + w[k] * d))))
            .find(|(_, to)| !sea(land, *to));
        let paddle = shore.map_or([0.0; 2], |(way, _)| way.map(|v| v * PADDLES));
        let edge = Land::reach() - 2.0;
        let wind = land.island.sky.wind;
        // Far out the wind gives way to the great current that runs round every land.
        let round = if land.island.far[0] > land.island.far[1] { 1.0 } else { -1.0 };
        let out = at[0].abs().max(at[1].abs()) / edge;
        let out = out * out * out * out;
        let side = if at[0].abs() > at[1].abs() { [0.0, at[0].signum()] } else { [-at[1].signum(), 0.0] };
        let b = &mut self.bodies[i];
        b.at = [0, 1].map(|k| (at[k] + (wind[k] * DRIVES * (1.0 - out) + paddle[k] + side[k] * RUNS * round * out) * seconds).clamp(-edge, edge));
        if sea(land, b.at) {
            let (who, tribe, out) = (b.id, b.tribe, lost || shore.is_none());
            b.goal = Goal::Adrift { thing, since, lost: out };
            // Out of sight of land: now it is a story.
            if out && !lost {
                self.tell(step, tribe, What::Adrift { who });
            }
        } else {
            b.goal = Goal::Think;
            self.ashore(i, step, land);
        }
    }

    /// Whoever stands on land that no way leads home from stays where they are: with the people they once left, with people who came from the
    /// same home, or else on their own. Where enough peoples live already, they go to whoever lives there.
    pub(super) fn ashore(&mut self, i: usize, step: u64, land: &Land) {
        let (at, old, who, left) = (self.bodies[i].at, self.bodies[i].tribe, self.bodies[i].id, self.bodies[i].left);
        let here = cell(at);
        if sea(land, at) || land.reaches(here, cell(self.home(i))) {
            return;
        }
        let beyond = land.island.beyond(here);
        let alive = |t: usize| self.bodies.iter().any(|b| b.tribe as usize == t);
        let on_this_shore: Vec<usize> = (0..self.tribes.len()).filter(|t| land.reaches(here, cell(self.tribes[*t].home))).collect();
        let (there, gone): (Vec<usize>, Vec<usize>) = on_this_shore.iter().partition(|t| alive(**t));
        let before = !on_this_shore.is_empty() || !beyond || self.crossed;
        let kin = |t: &usize| self.root(*t as u8) == self.root(old);
        let known = there.iter().copied().find(|t| left == Some(*t as u8)).or(there.iter().copied().find(kin));
        let living = (0..self.tribes.len()).filter(|t| alive(*t)).count();
        // The story of a land has room for so many peoples. Once it is full, whoever needs a home of their own goes on under the number of a
        // people that is gone: best their own kin, or else one that lived here.
        let again = gone.iter().copied().find(kin).or_else(|| {
            let free = || (0..self.tribes.len()).filter(|t| !alive(*t));
            (self.tribes.len() >= PEOPLES).then(|| free().find(kin).or(gone.first().copied()).or(free().next())).flatten()
        });
        let own = if living < AT_ONCE || there.is_empty() { self.place(at, &there, land) } else { None };
        let joins = known.or(there.first().copied().filter(|_| own.is_none() || again.is_none() && self.tribes.len() >= PEOPLES));
        let to = match joins {
            Some(t) => t,
            None => {
                let tribe = Tribe::from(own.unwrap_or(middle(here)), &self.tribes[old as usize]);
                match again {
                    Some(t) => {
                        self.tribes[t] = tribe;
                        self.forgotten(t);
                        t
                    }
                    None if self.tribes.len() < PEOPLES => {
                        self.tribes.push(tribe);
                        self.tribes.len() - 1
                    }
                    // Every people there ever was is alive, and none of them here: theirs moves over with them.
                    None => {
                        self.tribes[old as usize].home = tribe.home;
                        old as usize
                    }
                }
            }
        } as u8;
        self.crossed |= beyond;
        let b = &mut self.bodies[i];
        (b.tribe, b.heard, b.goal, b.left) = (to, None, Goal::Think, Some(old));
        // What they hold to, they have from the people they come from.
        b.creed.iter_mut().for_each(|c| c.of = old);
        // A small child goes where it is carried.
        self.bodies.iter_mut().filter(|c| c.parent == Some(who) && Self::is_carried(c, step)).for_each(|c| c.tribe = to);
        if joins.is_none() {
            if to != old {
                self.parted(old, to);
            }
            self.look_around(land);
        }
        self.tell(
            step,
            to,
            What::Ashore {
                who,
                from: old,
                first: joins.is_none(),
                beyond,
                others: there.iter().any(|t| *t != to as usize),
                before,
                back: left == Some(to),
            },
        );
    }

    /// Where somebody washed up makes a home: where most can be had, but not in the yard of whoever lives there. None if there is no such place.
    fn place(&self, at: [f32; 2], there: &[usize], land: &Land) -> Option<[f32; 2]> {
        let offers = |i: usize| -> f32 { near(i).map(|j| self.ground.gives(land, j, RAW) + self.ground.gives(land, j, 0).min(0.5)).sum() };
        let free = |i: usize| there.iter().all(|t| far(self.tribes[*t].home, middle(i)) >= ASIDE);
        let fit = |i: &usize| {
            let dry = land.island.is_land(*i) && land.island.pool[*i] < WADES;
            far(middle(*i), at) < INLAND && land.reaches(cell(at), *i) && dry && free(*i)
        };
        (0..SIDE * SIDE).filter(fit).max_by(|a, b| offers(*a).total_cmp(&offers(*b)).then(b.cmp(a))).map(middle)
    }

    /// Ice melts, and a god puts people down where it likes. Once a day everybody notices whether there is a way home.
    pub(super) fn cut_off(&mut self, step: u64, land: &Land) {
        for i in 0..self.bodies.len() {
            if !matches!(self.bodies[i].goal, Goal::Adrift { .. }) && !Self::is_carried(&self.bodies[i], step) {
                self.ashore(i, step, land);
            }
        }
    }
}

/// How long somebody has been at sea, in days.
pub fn at_sea(goal: &Goal, step: u64) -> Option<f32> {
    match goal {
        Goal::Adrift { since, .. } => Some((step - since) as f32 / DAY_STEPS as f32),
        _ => None,
    }
}
