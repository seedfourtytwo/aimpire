//! Who likes whom, and what happens when a people grows apart.
//!
//! A liking runs from -1 to 1 and starts at nothing. It grows between those who help each other, feed each other or agree, and falls
//! between those who believe opposite things or feel opposite things about the same act of the god. People listen to, learn from and
//! answer those they like, so small rifts can widen and can also heal. Nothing here says what they fall out over, or that they must.
//!
//! When two groups inside a people like themselves much more than each other for days, the smaller one leaves for a home of its own.

use super::{
    body::far,
    ground::{cell, middle, RAW},
    life::{What, GROWN},
    tribe::{near, Tribe, APART},
    Body, People,
};
use crate::{digest::Digest, land::Land};
use serde::{Deserialize, Serialize};

/// The most peoples one land ever sees. A people keeps its number, also when it is gone.
pub const PEOPLES: usize = 8;
/// How many can live at once.
pub(super) const AT_ONCE: usize = 4;
/// How much one moment changes a liking.
pub const HELPED: f32 = 0.05;
pub const FED: f32 = 0.08;
const AGREES: f32 = 0.03;
const ARGUES: f32 = 0.12;
/// Feeling the same, or the opposite, about an act of the god.
const MOVED: f32 = 0.06;
const TORN: f32 = 0.15;
/// What is left of a liking after a day.
const KEEPS: f32 = 0.94;
/// How much of what they feel for everybody alike is taken for granted by the next day. What is left are the differences.
const GRANTED: f32 = 0.5;
/// Below this somebody is not listened to, watched or answered.
pub const SHUNS: f32 = -0.25;
/// No group smaller than this lives on its own.
const FEWEST: usize = 3;
/// How far apart two groups have to be in their likings for the rift to end in leaving, if it stays so.
const GAP: f32 = 0.17;
/// How much of the way a rift moves each day to where the likings point.
const WIDENS: f32 = 0.25;
/// How far a group walks at most to a home of its own, in metres.
const TREK: f32 = 60.0;

/// Where a liking comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tie {
    /// Parents and children, and the friends of the parents.
    Kin,
    /// Working side by side, and sharing meat.
    Help,
    /// Agreeing or arguing about what they believe.
    Views,
    /// Feeling the same or the opposite about an act of the god.
    Signs,
}

/// Two groups inside a people that keep apart.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Rift {
    /// The smaller group, in order of birth. Everybody else is the other.
    pub group: Vec<u32>,
    /// How deep it is. At 1 the group leaves.
    pub deep: f32,
}

impl Rift {
    pub fn digest(&self, digest: &mut Digest) {
        digest.real(self.deep);
        self.group.iter().for_each(|w| digest.number(u64::from(*w)));
    }
}

impl Body {
    /// How much they like somebody.
    pub fn likes(&self, who: u32) -> f32 {
        self.bonds.binary_search_by_key(&who, |b| b.0).map_or(0.0, |n| self.bonds[n].1)
    }
    fn warm_to(&mut self, who: u32, much: f32) {
        match self.bonds.binary_search_by_key(&who, |b| b.0) {
            Ok(n) => self.bonds[n].1 = (self.bonds[n].1 + much).clamp(-1.0, 1.0),
            Err(n) => self.bonds.insert(n, (who, much.clamp(-1.0, 1.0))),
        }
    }
}

/// The two groups that like each other least: how much more people like their own group than the other, how much they like the other, and
/// the smaller group. `likes` holds the liking both ways between each two.
fn part(likes: &[Vec<f32>]) -> Option<(f32, f32, Vec<usize>)> {
    let n = likes.len();
    if n < FEWEST * 2 {
        return None;
    }
    let (mut a, mut b) = (0, 1);
    for i in 0..n {
        for j in i + 1..n {
            if likes[i][j] < likes[a][b] {
                (a, b) = (i, j);
            }
        }
    }
    let mut side: Vec<bool> = (0..n).map(|i| i != a && (i == b || likes[i][b] > likes[i][a])).collect();
    let mean = |side: &[bool], i: usize, of: bool| {
        let own: Vec<f32> = (0..n).filter(|j| *j != i && side[*j] == of).map(|j| likes[i][j]).collect();
        own.iter().sum::<f32>() / own.len().max(1) as f32
    };
    for _ in 0..4 {
        for i in 0..n {
            let small = side.iter().filter(|s| **s == side[i]).count() <= FEWEST;
            if !small && mean(&side, i, !side[i]) > mean(&side, i, side[i]) {
                side[i] = !side[i];
            }
        }
    }
    let there = side.iter().filter(|s| **s).count();
    if there < FEWEST || n - there < FEWEST {
        return None;
    }
    let across = (0..n).map(|i| mean(&side, i, !side[i])).sum::<f32>() / n as f32;
    let within = (0..n).map(|i| mean(&side, i, side[i])).sum::<f32>() / n as f32;
    let small = there * 2 < n;
    Some((within - across, across, (0..n).filter(|i| side[*i] == small).collect()))
}

impl People {
    /// Something passed between two people of one tribe, and both like each other more or less for it.
    pub(super) fn bond(&mut self, i: usize, j: usize, tie: Tie, much: f32) {
        if !self.ties[tie as usize] || i == j || self.bodies[i].tribe != self.bodies[j].tribe {
            return;
        }
        for (one, other) in [(i, j), (j, i)] {
            let other = if self.shuffled {
                let own: Vec<usize> = (0..self.bodies.len()).filter(|k| *k != one && self.bodies[*k].tribe == self.bodies[one].tribe).collect();
                own[self.luck.below(own.len())]
            } else {
                other
            };
            let who = self.bodies[other].id;
            self.bodies[one].warm_to(who, much);
        }
    }

    /// `i` says what they believe about a doing and `j` has a view on it. True if `j` listens.
    pub(super) fn compare(&mut self, i: usize, j: usize, said: f32, holds: f32) -> bool {
        if holds.abs() > 0.15 && said.abs() > 0.15 {
            self.bond(i, j, Tie::Views, if holds * said > 0.0 { AGREES } else { -ARGUES });
        }
        self.bodies[j].likes(self.bodies[i].id) > SHUNS
    }

    /// Those who saw the same act of the god see in each other's faces what they made of it.
    pub(super) fn share(&mut self, felt: &[(usize, f32)]) {
        for (n, (i, a)) in felt.iter().enumerate() {
            for (j, b) in &felt[n + 1..] {
                self.bond(*i, *j, Tie::Signs, if a * b > 0.0 { MOVED } else { -TORN });
            }
        }
    }

    /// A child likes its parent, and those its parent likes.
    pub(super) fn raise(&mut self, parent: u32, child: usize) {
        self.takes_after(parent, child);
        let Some(p) = self.bodies.iter().find(|b| b.id == parent).filter(|_| self.ties[Tie::Kin as usize]) else {
            return;
        };
        let friends: Vec<(u32, f32)> = p.bonds.iter().map(|b| (b.0, b.1 * 0.5)).collect();
        let who = self.bodies[child].id;
        self.bodies[child].bonds = friends.clone();
        self.bodies[child].warm_to(parent, 0.6);
        for b in &mut self.bodies {
            if b.id == parent {
                b.warm_to(who, 0.6);
            } else if let Ok(n) = friends.binary_search_by_key(&b.id, |f| f.0) {
                b.warm_to(who, friends[n].1);
            }
        }
    }

    /// Each morning likings fade a little, and every rift widens or heals.
    pub(super) fn drift_apart(&mut self, step: u64, land: &Land) {
        let alive: Vec<u32> = self.bodies.iter().map(|b| b.id).collect();
        for b in &mut self.bodies {
            b.bonds.retain(|o| alive.binary_search(&o.0).is_ok());
            let alike = b.bonds.iter().map(|o| o.1).sum::<f32>() / b.bonds.len().max(1) as f32 * GRANTED;
            b.bonds.iter_mut().for_each(|o| o.1 = (o.1 - alike) * KEEPS);
        }
        for t in 0..self.tribes.len() {
            let living = (0..self.tribes.len()).filter(|t| self.bodies.iter().any(|b| b.tribe as usize == *t)).count();
            let parts = living < AT_ONCE && self.tribes.len() < PEOPLES;
            let grown: Vec<usize> = (0..self.bodies.len()).filter(|i| self.bodies[*i].tribe as usize == t && self.bodies[*i].days(step) >= GROWN).collect();
            let both = |i: &usize, j: &usize| (self.bodies[*i].likes(self.bodies[*j].id) + self.bodies[*j].likes(self.bodies[*i].id)) / 2.0;
            let likes: Vec<Vec<f32>> = grown.iter().map(|i| grown.iter().map(|j| both(i, j)).collect()).collect();
            let (gap, across, group) = part(&likes).unwrap_or_default();
            let group: Vec<u32> = group.into_iter().map(|n| self.bodies[grown[n]].id).collect();
            let rift = &mut self.tribes[t].rift;
            let same = group.iter().filter(|w| rift.group.contains(w)).count() * 2 >= group.len().max(rift.group.len());
            // Groups that still like each other have no reason to part, however much more they like their own.
            let points = if across < 0.0 { gap / GAP } else { 0.0 };
            rift.deep = if same { rift.deep } else { rift.deep * 0.5 };
            rift.deep += (points - rift.deep) * WIDENS;
            rift.group = group;
            if rift.deep >= 1.0 && parts {
                self.leave(t, step, land);
            }
        }
    }

    /// A group leaves with its children, if there is somewhere to go that feeds them and is away from everybody.
    fn leave(&mut self, t: usize, step: u64, land: &Land) {
        let old = self.tribes[t].home;
        let offers = |home: usize| -> f32 { near(home).map(|i| self.ground.gives(land, i, RAW).min(1.0) + self.ground.gives(land, i, 0).min(1.0)).sum() };
        let mut best = (None, offers(cell(old)) * 0.5);
        for _ in 0..48 {
            let to = [0, 1].map(|k| old[k] + self.luck.between(-TREK, TREK));
            if to.iter().any(|v| v.abs() > Land::reach()) || self.tribes.iter().any(|o| far(o.home, to) < APART * 0.6) {
                continue;
            }
            let there = cell(to);
            if land.reaches(cell(old), there) && land.island.is_land(there) && land.island.pool[there] < 0.05 && land.island.lava[there] < 0.01 && offers(there) > best.1 {
                best = (Some(there), offers(there));
            }
        }
        let Some(home) = best.0 else { return };
        let new = self.tribes.len() as u8;
        let group = std::mem::take(&mut self.tribes[t].rift).group;
        let goes = |b: &Body| b.tribe as usize == t && (group.contains(&b.id) || b.days(step) < GROWN && b.parent.is_some_and(|p| group.contains(&p)));
        let mut many = 0;
        for b in self.bodies.iter_mut() {
            if goes(b) {
                (b.tribe, b.heard) = (new, None);
                // What they hold to, they have from the people they leave.
                b.creed.iter_mut().for_each(|c| c.of = t as u8);
                many += 1;
            }
        }
        let tribe = Tribe::from(middle(home), &self.tribes[t]);
        self.tribes.push(tribe);
        self.shares_out(t as u8, new);
        self.parted(t as u8, new);
        self.tell(step, new, What::Left { from: t as u8, who: group[0], many });
    }
}

#[cfg(test)]
mod tests {
    use super::part;

    #[test]
    fn two_groups_are_found_and_friends_are_not_parted() {
        let own = |i: usize, j: usize| i.is_multiple_of(3) == j.is_multiple_of(3);
        let likes = |out: f32| (0..10).map(|i| (0..10).map(|j| if own(i, j) { 0.5 } else { out }).collect()).collect::<Vec<Vec<f32>>>();
        let (gap, across, group) = part(&likes(-0.4)).expect("ten can part");
        assert_eq!(group, [0, 3, 6, 9]);
        assert!((gap - 0.9).abs() < 0.01 && across < 0.0);
        assert!(part(&likes(0.4)).is_none_or(|p| p.1 > 0.0), "they like each other");
        assert!(part(&[vec![0.0; 5], vec![0.0; 5]]).is_none(), "too few to part");
    }
}
