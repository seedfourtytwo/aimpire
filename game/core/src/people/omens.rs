//! The sun goes dark, and everybody on the land sees it at the same moment.
//!
//! It does nothing to anybody. It means what people make of it. Each of them asks what it was about: what they were at themselves, or the
//! others over there, whom they may already like or dread. Whoever is surest speaks up, and most of their people come to see it that way.
//! So a people may give up what it lives from, throw itself into something, or turn on its neighbours, and nobody can say beforehand which.
//!
//! A god can only do it once many of those born on the land feel strongly about it, in love or in fear, and seldom even then. The first people
//! met the god by chance; it takes children who grew up with it.

use super::{
    signs::{About, Act},
    People, What,
};
use crate::{craft::doings::DOINGS, digest::Digest, land::Land, weather::DAY_STEPS, STEPS_PER_SECOND};
use serde::{Deserialize, Serialize};

/// How long it stays dark, and how long everybody stands and looks before anybody speaks, in steps.
pub const DARK: u64 = 16 * STEPS_PER_SECOND;
const GAZES: u64 = 10 * STEPS_PER_SECOND;
/// Days until it can be done again.
pub const AGAIN: u64 = 30;
/// So much trust or fear is a strong feeling about the god, and this share of all people must have it.
const STRONG: f32 = 0.25;
pub const ENOUGH: f32 = 1.0 / 3.0;
/// Below this much daylight there is no sun to darken.
const DAY: f32 = 0.6;
/// Steps from one look at whether it is earned to the next.
pub(super) const EARNS: u64 = 40;
/// How much more than an everyday act it sways a taste, and how much it can move a feeling about another people.
const DEEP: f32 = 3.0;
const TURNS: f32 = 0.7;
/// The faintest anybody feels about it.
const LEAST: f32 = 0.3;

/// The last time the sun went dark.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Omen {
    pub since: Option<u64>,
    /// Enough of them felt strongly at some time since then. What the god has earned stays until it is used.
    pub earned: bool,
    /// People have said what it was about.
    said: bool,
}

/// What somebody takes it to be about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cause {
    /// A doing of their own.
    Ours(u8),
    /// The people over there.
    Them(u8),
}

#[derive(Clone, Copy)]
struct Take {
    cause: Cause,
    /// From -1, a warning, to 1, a blessing.
    feels: f32,
    sure: f32,
}

impl People {
    /// What share of all people was born here and feels strongly about the god, and how many days until the sun can go dark again.
    pub fn awe(&self, step: u64) -> (f32, f32) {
        let strong = self.bodies.iter().filter(|b| b.parent.is_some() && b.trust.abs() > STRONG).count();
        let left = self.omen.since.map_or(0, |s| (s + AGAIN * DAY_STEPS).saturating_sub(step));
        (strong as f32 / self.bodies.len().max(1) as f32, left as f32 / DAY_STEPS as f32)
    }

    pub fn can_darken(&self, step: u64, land: &Land) -> bool {
        let (strong, left) = self.awe(step);
        !self.bodies.is_empty() && (self.omen.earned || strong >= ENOUGH) && left <= 0.0 && land.light() > DAY
    }

    pub(super) fn darken(&mut self, step: u64, land: &Land) {
        if self.can_darken(step, land) {
            self.omen = Omen {
                since: Some(step),
                earned: false,
                said: false,
            };
        }
    }

    /// Has the god earned it?
    pub(super) fn earns(&mut self, step: u64) {
        let (strong, left) = self.awe(step);
        self.omen.earned |= strong >= ENOUGH && left <= 0.0;
    }

    /// Everybody stands still and looks up.
    pub fn gazes(&self, step: u64) -> bool {
        self.omen.since.is_some_and(|s| step < s + GAZES)
    }

    /// Once they have looked long enough, each people works out what it meant.
    pub(super) fn make_of_it(&mut self, step: u64) {
        if self.omen.said || self.omen.since.is_none_or(|s| step < s + GAZES) {
            return;
        }
        self.omen.said = true;
        for tribe in 0..self.tribes.len() as u8 {
            let mut takes: Vec<(usize, Take)> = vec![];
            for i in 0..self.bodies.len() {
                let b = &self.bodies[i];
                if b.tribe == tribe && b.strength > 0.0 && !Self::is_carried(b, step) {
                    takes.extend(self.takes_it(i).map(|t| (i, t)));
                }
            }
            let Some((first, loud)) = takes.iter().max_by(|a, b| a.1.sure.total_cmp(&b.1.sure)).copied() else {
                continue;
            };
            let speaker = self.bodies[first].id;
            let mut many = 0;
            let mut felt = vec![];
            for (i, own) in takes.iter().copied() {
                let follows = i == first || self.luck.unit() < 0.65 + 0.35 * self.bodies[i].likes(speaker);
                let take = if follows { loud } else { own };
                many += u8::from(take.cause == loud.cause && take.feels * loud.feels > 0.0);
                self.takes_to_heart(i, take);
                let about = match take.cause {
                    Cause::Ours(doing) => Some(About::Own(doing)),
                    Cause::Them(_) => None,
                };
                felt.push((i, take.feels, about));
            }
            let saw: Vec<usize> = felt.iter().map(|f| f.0).collect();
            self.met_you(step, Act::Darkened, &saw, None);
            // Their children will hear of it. Nobody can have missed it.
            let all: Vec<usize> = (0..self.bodies.len()).collect();
            self.struck(self.omen.since.unwrap_or(step), Act::Darkened, self.tribes[tribe as usize].home, None, &felt, &all);
            let (cause, good) = (loud.cause, loud.feels > 0.0);
            let of = takes.len() as u8;
            self.tell(step, tribe, What::Omen { who: speaker, cause, good, many, of });
        }
    }

    /// One looks for a cause where their feelings already are.
    fn takes_it(&mut self, i: usize) -> Option<Take> {
        let b = &self.bodies[i];
        let mut causes: Vec<(Cause, f32, f32)> = vec![];
        // What they were just at, and what they love to do most.
        let likes = |doing: usize| self.minds.person(b.id).map_or(0.0, |p| p.likes[doing].much);
        let dearest = (0..DOINGS).max_by(|x, y| likes(*x).total_cmp(&likes(*y))).filter(|d| likes(*d) > 0.0);
        for doing in b.last.as_ref().map(|l| l.0.doing).into_iter().chain(dearest) {
            causes.push((Cause::Ours(doing as u8), 0.6 + likes(doing).max(0.0), self.holds_god(i, doing) + likes(doing) * 0.3));
        }
        for (t, to) in b
            .toward
            .iter()
            .enumerate()
            .filter(|(t, to)| *t != b.tribe as usize && to.knows && self.bodies.iter().any(|o| o.tribe as usize == *t))
        {
            causes.push((Cause::Them(t as u8), 0.3 + 2.0 * to.warm.abs(), to.warm));
        }
        let trust = b.trust;
        let mut draw = self.luck.unit() * causes.iter().map(|c| c.1).sum::<f32>();
        let (cause, _, leans) = *causes.iter().find(|c| {
            draw -= c.1;
            draw <= 0.0
        })?;
        // Whoever loves the god takes it as a blessing, whoever fears it as a warning, and the rest as it strikes them.
        let felt = trust * 0.7 + leans * 0.5 + self.luck.between(-0.5, 0.5);
        let feels = if felt < 0.0 { felt.clamp(-1.0, -LEAST) } else { felt.clamp(LEAST, 1.0) };
        let sure = feels.abs() * self.luck.between(0.5, 1.5);
        Some(Take { cause, feels, sure })
    }

    fn takes_to_heart(&mut self, i: usize, take: Take) {
        match take.cause {
            Cause::Ours(doing) => {
                self.credit(i, About::Own(doing), take.feels);
                self.minds.omen(self.bodies[i].id, doing as usize, take.feels * DEEP);
            }
            Cause::Them(people) => self.bodies[i].toward[people as usize].feel(take.feels * TURNS),
        }
        let trust = &mut self.bodies[i].trust;
        *trust = (*trust + take.feels * 0.2).clamp(-1.0, 1.0);
    }

    pub(super) fn digest_omen(&self, d: &mut Digest) {
        d.number(self.omen.since.map_or(0, |s| s * 2 + 1 + u64::from(self.omen.said)));
        d.number(u64::from(self.omen.earned));
    }
}
