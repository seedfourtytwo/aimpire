//! What happens when people of different peoples meet.
//!
//! One person can do a few plain things to another: let them be, show what they just used, hand over food, grab food, or drive them off. The
//! other answers in the same way. Nobody starts out friendly or hostile. Everybody keeps, for each other people, how they feel about them and what
//! came of each of these things, tells it in the evening, and passes it on to their children. So whether two peoples end as friends, as enemies or
//! hardly knowing each other comes from who met whom, how hungry they were and what they tried first. No rule names peace, trade or war.
//!
//! Built in, as in any animal that lives in groups: food from somebody makes them liked, harm makes them disliked, and it is easier to be kind to
//! whom you like. That is the same law as in `bonds.rs`.

use super::{
    body::{far, STILLS},
    bonds::PEOPLES,
    ground::cell,
    life::{How, What, GROWN},
    names::Topic,
    senses::Sense,
    signs::{Act, Sign},
    stars::STAR,
    stores::{ARMS, SCRAPS},
    Goal, People, SEES,
};
use crate::{digest::Digest, land::Land, meet::Being, minds::person::Known, weather::DAY_STEPS};
use serde::{Deserialize, Serialize};

/// What one can do to another, in the order the page knows them.
pub const DEEDS: usize = 5;
pub const LETS: usize = 0;
pub const SHOWS: usize = 1;
pub const HANDS: usize = 2;
pub const GRABS: usize = 3;
pub const DRIVES: usize = 4;
/// To lose a piece stings as any scuffle, and this much more for what it was worth to them.
const MISSED: f32 = 0.5;
/// How much a people draws others by having more of it than they have, for what it is worth to them.
const DRAWS: f32 = 1.2;
/// Nobody reaches for what is worth less to them.
const TRIFLE: f32 = 0.05;
/// How much easier each comes to whom one likes, and harder to whom one does not.
const KIND: [f32; DEEDS] = [0.0, 0.3, 0.6, -0.6, -0.5];
/// How much of it is a whim of the moment.
const WHIM: f32 = 0.2;
/// A scuffle hurts, and every animal shies from one without a reason.
const SHIES: [f32; DEEDS] = [0.0, 0.0, 0.0, 0.15, 0.2];
/// How much one meeting changes what somebody expects of a deed.
const LEARNS: f32 = 0.3;
/// What is heard in the evening counts this much of what was lived through.
const HEARSAY: f32 = 0.2;
/// How near the teller somebody must be in the evening, in metres.
const HEARD: f32 = 12.0;
/// Nobody deals with strangers again for so many steps.
const RESTS: u64 = DAY_STEPS / 4;
/// How much of a feeling is left after a day, and how much of it children take on.
const LASTS: f32 = 0.96;
const INHERITS: f32 = 0.8;
/// The most food that changes hands at once.
const MEAL: f32 = 1.5;
/// How far from a home its stores lie, in metres.
const YARD: f32 = 8.0;
/// So near a home somebody has arrived.
pub(super) const ARRIVES: f32 = 5.0;
/// Those of their own people so near stand by somebody, in metres.
const BY: f32 = 7.0;
/// What a blow in a scuffle costs, of a strength of 1.
const BRUISE: f32 = 0.04;
/// How often somebody with time on their hands thinks of going to where others live, if nothing draws them and nothing holds them back.
const ROAMS: f32 = 0.012;
/// A spot is picked over if so much of its food is gone, and how much it turns somebody against strangers they see there.
const BARE: f32 = 0.4;
const GRUDGE: f32 = 0.02;
/// So long after a meeting, praise is still about it.
const FRESH: u64 = DAY_STEPS / 2;
/// A meeting of one kind is news again after so many days.
const NEWS: u64 = 6;

/// How somebody stands to one other people.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Toward {
    /// From -1, they fear or hate them, to 1, they are fond of them.
    pub warm: f32,
    /// What came of each deed so far, in units of good.
    pub worth: [f32; DEEDS],
    /// They have met them, or heard of them.
    pub knows: bool,
}

/// The last thing somebody did to a stranger.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Dealt {
    pub step: u64,
    pub other: u8,
    pub deed: u8,
    /// False if they tried to take food or to drive somebody off, and got the worst of it.
    pub won: bool,
    /// It was a piece of a star and no food.
    pub star: bool,
}

/// What somebody has to tell in the evening.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Met {
    who: u32,
    other: u8,
    warmer: f32,
    /// What they did themselves, and what good came of it.
    did: Option<(u8, f32)>,
}

/// What goes on between peoples, for the whole land.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Between {
    /// Lived through today and not yet told.
    today: Vec<Met>,
    /// How often one people did each thing to another, lately: a day counts a tenth less than the next one.
    pub lately: Vec<[f32; DEEDS]>,
    /// And ever.
    pub ever: Vec<[u32; DEEDS]>,
    /// How often two of different peoples helped each other with their work.
    pub beside: u32,
    /// For each people that came from a split: the people it goes back to.
    roots: std::collections::BTreeMap<u8, u8>,
    /// What each people said for each doing yesterday.
    pub(super) said: Vec<Vec<Option<crate::minds::tongue::Sound>>>,
    /// Whether it was a piece of a star that just changed hands.
    star: bool,
    /// How each two stood when it was last told: 1 friends, -1 enemies, 0 neither.
    moods: Vec<i8>,
}

/// From here on two peoples are friends or enemies, and so near to nothing they are neither again.
const SURE: f32 = 0.4;
const UNSURE: f32 = 0.1;

fn pair(a: u8, b: u8) -> usize {
    a as usize * PEOPLES + b as usize
}

impl Between {
    /// Only what came about is counted, not what was tried.
    fn count(&mut self, a: u8, b: u8, deed: usize) {
        self.lately.resize(PEOPLES * PEOPLES, [0.0; DEEDS]);
        self.ever.resize(PEOPLES * PEOPLES, [0; DEEDS]);
        self.lately[pair(a, b)][deed] += 1.0;
        self.ever[pair(a, b)][deed] += 1;
    }
    /// What people `a` did to people `b`, lately and ever.
    pub fn of(&self, a: u8, b: u8) -> ([f32; DEEDS], [u32; DEEDS]) {
        (self.lately.get(pair(a, b)).copied().unwrap_or_default(), self.ever.get(pair(a, b)).copied().unwrap_or_default())
    }
}

impl Toward {
    /// The more they like or dislike somebody already, the less one more meeting of that kind adds.
    pub(super) fn feel(&mut self, much: f32) {
        self.knows = true;
        self.warm = (self.warm + much * if much * self.warm > 0.0 { 1.0 - self.warm.abs() } else { 1.0 }).clamp(-1.0, 1.0);
    }
}

impl People {
    /// How a people feels about another, on average, from -1 to 1. Nothing if nobody has met them.
    pub fn stands(&self, a: u8, b: u8) -> Option<f32> {
        let all: Vec<f32> = self
            .bodies
            .iter()
            .filter(|o| o.tribe == a)
            .filter_map(|o| Some(o.toward.get(b as usize).filter(|t| t.knows)?.warm))
            .collect();
        (!all.is_empty()).then(|| all.iter().sum::<f32>() / all.len() as f32)
    }

    /// Somebody has a stranger before them, or stands at strangers' stores, and does something. True if that was their turn.
    pub(super) fn meets(&mut self, i: usize, step: u64, land: &Land) -> bool {
        let b = &self.bodies[i];
        if !self.mingles || b.dealt.is_some_and(|d| step < d.step + RESTS) || b.days(step) < GROWN || b.strength <= 0.0 {
            return false;
        }
        let free = |o: &super::Body| o.strength > 0.0 && o.days(step) >= GROWN && land.meet.flung(Being::Person(o.id)).is_none();
        let near = |o: &(usize, &super::Body)| o.1.tribe != b.tribe && far(o.1.at, b.at) < SEES && free(o.1);
        let other = self.bodies.iter().enumerate().filter(near).min_by(|x, y| far(x.1.at, b.at).total_cmp(&far(y.1.at, b.at))).map(|o| o.0);
        let yard = || (0..self.tribes.len()).find(|t| *t != b.tribe as usize && far(self.tribes[*t].home, b.at) < YARD).map(|t| t as u8);
        let Some(people) = other.map(|j| self.bodies[j].tribe).or_else(yard) else { return false };
        // A strong need leaves no time for manners, only for food.
        let pressed = b.wants.iter().any(|w| *w > 0.8);
        let food = self.within_grasp(i, other, people);
        let star = !pressed && self.star_near(i, other, people);
        if pressed && (b.wants[1] < 0.8 || food.is_none()) {
            return false;
        }
        if let Some(j) = other {
            let at = self.bodies[j].at;
            self.shouts(i, step, Topic::People(people), at);
        }
        let Some(j) = other else {
            // Nobody is looking.
            if (food.is_some() || star) && self.chooses(i, people, [true, false, false, true, false]) == GRABS {
                let good = self.grab(i, None, people);
                self.done(i, step, people, (GRABS, true), good);
                return true;
            }
            return false;
        };
        let gives = self.can_give(i, j) || self.star_to_give(i, j);
        let can = [!pressed, !pressed && self.has_to_show(i), !pressed && gives, food.is_some() || star, !pressed];
        let deed = self.chooses(i, people, can);
        let before = self.bodies[i].toward[people as usize].warm;
        let (mut good, won) = self.deal(i, j, deed, step);
        let star = std::mem::take(&mut self.between.star);
        // The other answers, unless they run.
        let back = self.bodies[i].tribe;
        if free(&self.bodies[j]) && !matches!(self.bodies[j].goal, Goal::Flee { .. }) && deed != LETS {
            let food = self.within_grasp(j, Some(i), back).is_some() || self.star_near(j, Some(i), back);
            let gives = self.can_give(j, i) || self.star_to_give(j, i);
            let can = [true, self.has_to_show(j), gives, food, true];
            let empty = !self.bodies[i].carries;
            let answer = self.chooses(j, back, can);
            let lacked = self.bodies[i].wants[1];
            let (theirs, won) = self.deal(j, i, answer, step);
            self.done(j, step, back, (answer, won), theirs);
            // What the answer did to them belongs to what came of their own deed.
            good += lacked - self.bodies[i].wants[1];
            good += match answer {
                HANDS if empty && self.bodies[i].carries => self.prizes(i),
                SHOWS => 0.1,
                GRABS => -0.3,
                DRIVES => -0.4,
                _ => 0.0,
            };
        }
        // Being rid of somebody they fear is a relief.
        if deed == DRIVES && matches!(self.bodies[j].goal, Goal::Flee { .. }) {
            good += (-before).max(0.0) * 0.2;
        }
        self.between.star = star;
        self.done(i, step, people, (deed, won), good);
        // Whoever fears them and does nothing goes out of their way.
        if deed == LETS && before < -0.3 {
            let from = self.bodies[j].at;
            self.scare(i, from, step);
            return true;
        }
        deed != LETS
    }

    /// Somebody looks for food and finds the spot picked over, with strangers about. They draw their own conclusion, right or wrong.
    pub(super) fn begrudges(&mut self, i: usize, spot: usize) {
        let taken = self.ground.taken[spot];
        let (tribe, at) = (self.bodies[i].tribe, self.bodies[i].at);
        if taken < BARE || !self.mingles {
            return;
        }
        let Some(other) = self.bodies.iter().find(|b| b.tribe != tribe && far(b.at, at) < SEES * 2.0).map(|b| b.tribe) else {
            return;
        };
        let warmer = -GRUDGE * taken * (0.5 + self.bodies[i].wants[1]);
        self.bodies[i].toward[other as usize].feel(warmer);
        let who = self.bodies[i].id;
        self.between.today.push(Met { who, other, warmer, did: None });
    }

    fn has_to_show(&self, i: usize) -> bool {
        self.bodies[i]
            .last
            .as_ref()
            .is_some_and(|(t, _)| t.gave.iter().sum::<f32>() > 0.3 && self.minds.works.contains_key(&t.work))
    }

    /// How much more food somebody can take, in the belly and in their arms.
    fn takes(&self, i: usize) -> f32 {
        let b = &self.bodies[i];
        b.wants[1] / STILLS + ARMS - b.spare
    }

    fn can_give(&self, i: usize, j: usize) -> bool {
        self.bodies[i].spare > SCRAPS && self.takes(j) > SCRAPS
    }

    /// Food somebody could grab here: what the stranger has in hand, or else a store of that people. The second is its place in `stores`.
    fn within_grasp(&self, i: usize, other: Option<usize>, people: u8) -> Option<Option<usize>> {
        if self.takes(i) <= SCRAPS {
            return None;
        }
        if other.is_some_and(|j| self.bodies[j].spare > SCRAPS) {
            return Some(None);
        }
        let home = self.tribes[people as usize].home;
        let (spot, _) = self.stores.near(home)?;
        (far(super::ground::middle(spot), self.bodies[i].at) < YARD).then(|| self.stores.at(spot)).flatten().map(Some)
    }

    /// Whether somebody could take a piece of a star here: out of the stranger's arms, or from the heap at that people's home.
    fn star_near(&self, i: usize, other: Option<usize>, people: u8) -> bool {
        let (b, t) = (&self.bodies[i], &self.tribes[people as usize]);
        !b.carries && self.prizes(i) > TRIFLE && (other.is_some_and(|j| self.bodies[j].carries) || t.have[STAR] > 0 && far(t.home, b.at) < YARD)
    }

    /// Whether somebody has a piece they could hand over: in their arms, or at home, where there has to be more than one. Nobody gives
    /// any to those who have as much, or whose arms are full.
    fn star_to_give(&self, i: usize, to: usize) -> bool {
        let o = &self.bodies[to];
        let (b, t) = (&self.bodies[i], &self.tribes[self.bodies[i].tribe as usize]);
        let more = t.have[STAR] > self.tribes[o.tribe as usize].have[STAR];
        !o.carries && more && (b.carries || t.have[STAR] > 1 && far(t.home, b.at) < YARD)
    }

    /// A piece goes from somebody's arms, or from that people's heap, into the arms of `to`.
    fn passes_star(&mut self, from: Option<usize>, to: usize, people: u8) {
        let arms = from.is_some_and(|j| std::mem::take(&mut self.bodies[j].carries));
        if arms || self.loses(people) {
            self.bodies[to].carries = true;
            self.between.star = true;
        }
    }

    /// What comes to them: what they expect of it, how they feel about these people, and a whim.
    fn chooses(&mut self, i: usize, people: u8, can: [bool; DEEDS]) -> usize {
        let b = &self.bodies[i];
        let daring = self.minds.person(b.id).map_or(0.0, |p| p.nature.daring);
        let (to, hunger) = (b.toward[people as usize], b.wants[1]);
        let mut best = (f32::MIN, LETS);
        for deed in (0..DEEDS).filter(|d| can[*d]) {
            let worth = to.worth[deed] * if deed == GRABS { 0.4 + hunger } else { 1.0 };
            let pull = worth + KIND[deed] * to.warm - SHIES[deed] * (1.0 - daring) + self.luck.between(-WHIM, WHIM);
            if pull > best.0 {
                best = (pull, deed);
            }
        }
        best.1
    }

    /// The stronger side wins more often. Those of their own who stand near count.
    fn wins(&mut self, i: usize, j: usize) -> bool {
        let side = |k: usize| -> f32 {
            let own = self.bodies.iter().filter(|o| o.tribe == self.bodies[k].tribe && far(o.at, self.bodies[k].at) < BY);
            own.map(|o| o.strength).sum()
        };
        let (a, b) = (side(i), side(j));
        self.luck.unit() * (a + b) < a
    }

    /// `i` does this to `j`. Returns the good that came of it for `i` at once, and whether it came about.
    fn deal(&mut self, i: usize, j: usize, deed: usize, step: u64) -> (f32, bool) {
        let (people, back) = (self.bodies[j].tribe, self.bodies[i].tribe);
        let (mut good, mut came) = (0.0, true);
        let warmer = match deed {
            SHOWS => 0.07 + 0.5 * self.show_to(i, j),
            HANDS if !self.can_give(i, j) => {
                self.passes_star(Some(i), j, back);
                0.1 + self.prizes(j)
            }
            HANDS => {
                let much = self.bodies[i].spare.min(MEAL).min(self.takes(j));
                self.bodies[i].spare -= much;
                let was = self.bodies[j].wants[1];
                self.fed(j, much);
                0.1 + was - self.bodies[j].wants[1]
            }
            GRABS => {
                came = self.wins(i, j);
                if came {
                    good = self.grab(i, Some(j), people);
                    if self.between.star {
                        -0.3 - MISSED * self.prizes(j)
                    } else {
                        -0.3
                    }
                } else {
                    self.hurt(step, i, BRUISE, How::Fought, false);
                    good = -0.3;
                    -0.15
                }
            }
            DRIVES => {
                let (won, at) = (self.wins(i, j), [self.bodies[i].at, self.bodies[j].at]);
                let (loser, from) = if won { (j, at[0]) } else { (i, at[1]) };
                self.hurt(step, loser, BRUISE, How::Fought, false);
                self.scare(loser, from, step);
                let (tribe, at) = (self.bodies[loser].tribe as usize, self.bodies[loser].at);
                self.tribes[tribe].shun(at, -0.5);
                came = won;
                good = if won { 0.0 } else { -0.4 };
                -0.15
            }
            // Whoever does no harm is a little less strange.
            _ => 0.01,
        };
        self.bodies[j].toward[back as usize].feel(warmer);
        self.between.today.push(Met {
            who: self.bodies[j].id,
            other: back,
            warmer,
            did: None,
        });
        (good, came)
    }

    /// Eat what fits and keep the rest in hand.
    fn fed(&mut self, i: usize, food: f32) {
        let fits = food.min(self.bodies[i].wants[1] / STILLS);
        self.bodies[i].feel([0.0, fits, 0.0]);
        self.in_hand(i, food - fits);
    }

    /// Take food from somebody's hand or from a store. Returns how good it was.
    fn grab(&mut self, i: usize, from: Option<usize>, people: u8) -> f32 {
        // Whoever is hungry reaches for food, if there is some. Otherwise what shines comes first.
        if self.star_near(i, from, people) && (self.bodies[i].wants[1] < 0.6 || self.within_grasp(i, from, people).is_none()) {
            self.passes_star(from, i, people);
            return self.prizes(i);
        }
        let most = MEAL.min(self.takes(i));
        let much = match (self.within_grasp(i, from, people), from) {
            (Some(None), Some(j)) => {
                let much = self.bodies[j].spare.min(most);
                self.bodies[j].spare -= much;
                much
            }
            (Some(Some(n)), _) => {
                let store = &mut self.stores.all[n];
                let much = store.food.min(most);
                store.food -= much;
                self.stores.tally[1] += much;
                much
            }
            _ => 0.0,
        };
        let was = self.bodies[i].wants[1];
        self.fed(i, much);
        was - self.bodies[i].wants[1] + 0.05 * much
    }

    /// `j` sees how `i` does something. Returns how much better that is than what they had.
    fn show_to(&mut self, i: usize, j: usize) -> f32 {
        let Some((tried, thing)) = self.bodies[i].last.as_ref() else { return 0.0 };
        let (who, doing) = (self.bodies[j].id, tried.doing);
        if !self.tribes[self.bodies[j].tribe as usize].can(thing) {
            return 0.0;
        }
        let known = Known {
            work: tried.work,
            gave: tried.gave,
            shown_by: Some(self.bodies[i].id),
        };
        self.minds.copies(who, doing, known)
    }

    /// They have done it, and learn from what came of it.
    fn done(&mut self, i: usize, step: u64, other: u8, (deed, won): (usize, bool), good: f32) {
        // Whoever is near, on either side, has met the others like this.
        let senses: &[Sense] = match deed {
            HANDS => &[Sense::Food],
            GRABS => &[Sense::Food, Sense::Pain],
            DRIVES => &[Sense::Pain],
            _ => &[],
        };
        let (at, own) = (self.bodies[i].at, self.bodies[i].tribe);
        let near: Vec<usize> = (0..self.bodies.len()).filter(|k| far(self.bodies[*k].at, at) < SEES).collect();
        let works = |t: u8| near.iter().find(|k| self.bodies[**k].tribe == t).and_then(|k| self.at_work(*k));
        let doing = [works(own), works(other)];
        for k in near {
            let t = self.bodies[k].tribe;
            if t == own {
                self.met_with(k, step, Topic::People(other), doing[1], senses);
            } else if t == other {
                self.met_with(k, step, Topic::People(own), doing[0], senses);
            }
        }
        let star = std::mem::take(&mut self.between.star);
        let b = &mut self.bodies[i];
        b.dealt = Some(Dealt {
            step,
            other,
            deed: deed as u8,
            won,
            star,
        });
        let to = &mut b.toward[other as usize];
        to.knows = true;
        to.worth[deed] += (good.clamp(-1.0, 1.0) - to.worth[deed]) * LEARNS;
        let (who, tribe) = (b.id, b.tribe);
        if won {
            self.between.count(tribe, other, deed);
        }
        self.between.today.push(Met {
            who,
            other,
            warmer: 0.0,
            did: Some((deed as u8, good)),
        });
        let told = |t: &super::Tale| {
            t.tribe == tribe && t.step + NEWS * DAY_STEPS > step && matches!(t.what, What::Dealt { deed: d, other: o, won: w, star: s, .. } if d as usize == deed && (o, w, s) == (other, won, star))
        };
        if deed != LETS && !self.tales.iter().rev().any(told) {
            self.tell(
                step,
                tribe,
                What::Dealt {
                    who,
                    other,
                    deed: deed as u8,
                    won,
                    star,
                },
            );
        }
    }

    /// Somebody with time on their hands, or with an empty belly and a memory of easy food, sets out for where others live.
    pub(super) fn visits(&mut self, i: usize, step: u64, land: &Land) -> bool {
        let b = &self.bodies[i];
        if !self.mingles || b.days(step) < GROWN || b.wants[0] > 0.5 || b.wants[2] > 0.6 || b.strength < 0.5 {
            return false;
        }
        let Some(nature) = self.minds.person(b.id).map(|p| p.nature) else { return false };
        // Everybody has heard where there is more of what fell from the sky.
        let own = self.tribes[b.tribe as usize].have[STAR];
        let shines = |t: usize| if self.tribes[t].have[STAR] > own && b.toward[t].knows { DRAWS * self.prizes(i) } else { 0.0 };
        let draw = |t: &Toward| (t.warm + 2.0 * t.worth.iter().skip(1).copied().fold(0.0, f32::max) * if b.wants[1] > 0.6 { 1.5 } else { 1.0 }).max(0.0);
        let living = |t: &usize| *t != b.tribe as usize && land.reaches(cell(b.at), cell(self.tribes[*t].home)) && self.bodies.iter().any(|o| o.tribe as usize == *t);
        // Whoever fears them stays away.
        let pulls: Vec<(usize, f32)> = (0..self.tribes.len())
            .filter(living)
            .map(|t| (t, &b.toward[t], shines(t)))
            .map(|(t, to, star)| {
                (
                    t,
                    ROAMS * (1.0 + 0.7 * nature.curious + 0.3 * nature.daring) * if to.warm < -0.2 && draw(to) + star < 0.1 { 0.2 } else { 1.0 + 6.0 * (draw(to) + star) },
                )
            })
            .collect();
        let mut luck = self.luck.unit();
        let Some(to) = pulls.iter().find(|p| {
            luck -= p.1;
            luck < 0.0
        }) else {
            return false;
        };
        self.bodies[i].goal = Goal::Visit {
            cell: cell(self.tribes[to.0].home),
            until: step + DAY_STEPS / 2,
        };
        true
    }

    /// In the evening everybody near hears what happened with the others today. Feelings fade a little overnight.
    pub(super) fn tell_of_strangers(&mut self, step: u64) {
        for met in std::mem::take(&mut self.between.today) {
            let Some((tribe, at)) = self.body(met.who).map(|b| (b.tribe, b.at)) else { continue };
            for b in self.bodies.iter_mut().filter(|b| b.tribe == tribe && b.id != met.who && far(b.at, at) < HEARD) {
                // Whoever goes by the one who tells it takes more of it to heart.
                let hearsay = HEARSAY * (1.0 + 3.0 * b.heeds(met.who));
                let to = &mut b.toward[met.other as usize];
                to.feel(met.warmer * hearsay);
                if let Some((deed, good)) = met.did {
                    let worth = &mut to.worth[deed as usize];
                    *worth += (good.clamp(-1.0, 1.0) - *worth) * LEARNS * hearsay;
                }
            }
        }
        self.bodies.iter_mut().flat_map(|b| &mut b.toward).for_each(|t| t.warm *= LASTS);
        self.between.lately.iter_mut().flatten().for_each(|n| *n *= 0.9);
        self.between.moods.resize(PEOPLES * PEOPLES, 0);
        for (a, b) in (0..self.tribes.len() as u8).flat_map(|b| (0..b).map(move |a| (a, b))) {
            let (Some(x), Some(y)) = (self.stands(a, b), self.stands(b, a)) else { continue };
            let (low, high, had) = (x.min(y), x.max(y), self.between.moods[pair(a, b)]);
            let now = match (low + high) / 2.0 {
                m if m > SURE && low > 0.0 => 1,
                m if m < -SURE && high < 0.0 => -1,
                m if m.abs() < UNSURE => 0,
                m if m * f32::from(had) < 0.0 => 0,
                _ => had,
            };
            if now != had {
                self.between.moods[pair(a, b)] = now;
                self.tell(step, a, What::Mood { other: b, was: had, now });
            }
        }
    }

    /// A child takes on how its parent feels about others.
    pub(super) fn takes_after(&mut self, parent: u32, child: usize) {
        if let Some(mut all) = self.body(parent).map(|p| p.toward) {
            all.iter_mut().for_each(|t| {
                t.warm *= INHERITS;
                t.worth.iter_mut().for_each(|w| *w *= INHERITS);
            });
            self.bodies[child].toward = all;
        }
    }

    /// The first of the peoples that this one comes from.
    pub fn root(&self, tribe: u8) -> u8 {
        self.between.roots.get(&tribe).copied().unwrap_or(tribe)
    }

    /// The number of a people that is gone goes to another one: what anybody felt about the old one, or did to it, is not about them.
    pub(super) fn forgotten(&mut self, t: usize) {
        for b in &mut self.bodies {
            b.toward[t] = Toward::default();
            b.naming.known.retain(|k| k.topic != Topic::People(t as u8));
        }
        let about = |k: usize| k / PEOPLES == t || k % PEOPLES == t;
        let m = &mut self.between;
        m.lately.iter_mut().enumerate().filter(|(k, _)| about(*k)).for_each(|(_, v)| *v = [0.0; DEEDS]);
        m.ever.iter_mut().enumerate().filter(|(k, _)| about(*k)).for_each(|(_, v)| *v = [0; DEEDS]);
        m.moods.iter_mut().enumerate().filter(|(k, _)| about(*k)).for_each(|(_, v)| *v = 0);
    }

    /// Those who leave and those who stay feel about each other as they did when they parted.
    pub(super) fn parted(&mut self, old: u8, new: u8) {
        self.between.roots.insert(new, self.root(old));
        let of = |t: u8| -> Vec<u32> { self.bodies.iter().filter(|b| b.tribe == t).map(|b| b.id).collect() };
        let (stay, left) = (of(old), of(new));
        for b in self.bodies.iter_mut().filter(|b| b.tribe == old || b.tribe == new) {
            let (others, to) = if b.tribe == old { (&left, new) } else { (&stay, old) };
            let warm = others.iter().map(|o| b.likes(*o)).sum::<f32>() / others.len().max(1) as f32;
            b.toward[to as usize] = Toward {
                warm,
                knows: true,
                ..Toward::default()
            };
        }
    }

    /// How many of their own people are near enough to hear what the god thinks of somebody.
    pub fn hearers(&self, who: u32) -> usize {
        let Some(b) = self.body(who) else { return 0 };
        self.bodies.iter().filter(|o| o.id != who && o.tribe == b.tribe && far(o.at, b.at) < HEARD).count()
    }

    /// What somebody did to a stranger, if nothing they did since is fresher in mind.
    pub fn dealt_just_now(&self, step: u64, who: u32) -> Option<Dealt> {
        let b = self.body(who)?;
        let d = b.dealt.filter(|d| step < d.step + FRESH && d.deed as usize != LETS)?;
        b.last.as_ref().is_none_or(|l| l.0.step <= d.step).then_some(d)
    }

    /// The god praises or scolds somebody who just did something to a stranger. Then it is about that. True if so.
    pub(super) fn sways(&mut self, step: u64, who: u32, much: f32) -> bool {
        let (Some(b), Some(d)) = (self.body(who), self.dealt_just_now(step, who)) else {
            return false;
        };
        let (tribe, at) = (b.tribe, b.at);
        for o in self.bodies.iter_mut().filter(|o| o.tribe == tribe && far(o.at, at) < HEARD) {
            let share = if o.id == who { 1.0 } else { 0.5 };
            let to = &mut o.toward[d.other as usize];
            let worth = &mut to.worth[d.deed as usize];
            *worth = (*worth + much * share * 0.5).clamp(-1.5, 1.5);
            to.warm = (to.warm + much * share * KIND[d.deed as usize] * 0.4).clamp(-1.0, 1.0);
            o.trust = (o.trust + much * share * if much > 0.0 { 0.12 } else { 0.2 }).clamp(-1.0, 1.0);
        }
        let act = if much > 0.0 { Act::Praised } else { Act::Scolded };
        self.signs.push(Sign {
            step,
            act,
            at,
            on: Some((who, tribe)),
            doing: None,
            read: vec![],
        });
        true
    }

    pub(super) fn digest_strangers(&self, digest: &mut Digest) {
        for b in &self.bodies {
            for t in &b.toward {
                t.worth.iter().chain([&t.warm]).for_each(|v| digest.real(*v));
                digest.number(t.knows.into());
            }
            digest.number(
                b.dealt
                    .map_or(0, |d| (d.step << 16) + (u64::from(d.other) << 8) + u64::from(d.deed) * 4 + u64::from(d.star) * 2 + u64::from(d.won) + 1),
            );
        }
        let all = &self.between;
        all.lately.iter().flatten().for_each(|n| digest.real(*n));
        all.roots.iter().for_each(|(t, root)| digest.number(u64::from(*t) << 8 | u64::from(*root)));
        all.ever.iter().flatten().for_each(|n| digest.number((*n).into()));
        digest.number(all.beside.into());
        all.moods.iter().for_each(|m| digest.number((*m + 1) as u64));
        for m in &all.today {
            digest.number(u64::from(m.who) << 8 | u64::from(m.other));
            digest.real(m.warmer);
            if let Some((deed, good)) = m.did {
                digest.number(deed.into());
                digest.real(good);
            }
        }
    }
}
