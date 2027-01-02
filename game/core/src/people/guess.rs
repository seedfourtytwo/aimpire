//! They learn you. Everybody guesses what the god will do next, from what it did before and what was going on then.
//!
//! Nobody starts with an idea of it. Each person has a very small brain of their own for this: for every kind of act one sum over what is
//! going on among their people, turned into a chance. It learns from every act they see, and from every stretch of time in which nothing came.
//! So a god that always answers a ring comes to be counted on, one that does as it pleases is never read, and what nobody saw teaches nobody.
//!
//! What they expect matters in three places: they ask the sky sooner if asking seems to pay (`rites.rs`), an act they saw coming moves their
//! trust less than one that strikes them out of the blue, and help that was counted on and stayed away costs trust.

use super::{
    signs::Act,
    strangers::{DRIVES, GRABS},
    Goal, People, What,
};
use crate::{digest::Digest, maths::exp, weather::DAY_STEPS, STEPS_PER_SECOND};
use serde::{Deserialize, Serialize};

/// Kinds of acts as the people can tell them apart: water, things that grow, kindness, harm, and the hand that lifts, carves or digs.
pub const KINDS: usize = 5;
pub const WATER: usize = 0;
pub const FOOD: usize = 1;
pub const KIND: usize = 2;
pub const HARM: usize = 3;
pub const HAND: usize = 4;

/// What may be going on: nothing in particular, which is always so, and then in this order.
pub const CUES: usize = 11;
pub const THIRST: usize = 1;
pub const HUNGER: usize = 2;
pub const COLD: usize = 3;
/// Somebody of theirs makes moves for water, or has just done so. Then the same for food, and for warmth or mercy.
pub const ASKS: usize = 4;
/// One of theirs is close to death, or has just died.
pub const DYING: usize = 7;
/// Somebody of theirs just made something better than ever.
pub const MADE: usize = 8;
/// Strangers and they have just robbed or driven off one another.
pub const FOUGHT: usize = 9;
/// The god did something here a moment ago.
pub const AGAIN: usize = 10;

/// How long a stretch of time is in which something may come, and how long a thing counts as having just happened.
const STRETCH: u64 = DAY_STEPS / 8;
/// So long after a ring they still look up. Longer, and somebody would always be looking up, which tells them nothing.
const LOOKS_UP: u64 = 12 * STEPS_PER_SECOND;
/// How much an act changes what they expect. Silence is learnt from every few seconds, in small parts that add up to as much in one stretch:
/// a ring lasts far less than a stretch, and would mostly be missed otherwise.
const LEARNS: f32 = 0.3;
const LOOKS: u64 = STRETCH / 6;
/// What the sums start from: nobody who saw nothing yet expects anything, a chance of 1 in 20.
const BLANK: f32 = -3.0;
/// The furthest a single weight goes.
const MOST: f32 = 4.0;
/// Of what their parent expects, a child takes over so much. And each evening everybody moves so far towards what the people expects together.
const RAISED: f32 = 0.6;
const TALKS: f32 = 0.1;
/// The same kind of act within this time is one and the same.
const SAME: u64 = 5 * STEPS_PER_SECOND;
/// They count on something if the chance is at least this with the cue, and so many times what it is without. And they give that up below this.
const COUNTS: f32 = 0.2;
const TIMES: f32 = 2.5;
const DOUBTS: f32 = 0.1;
/// How much sooner they ask for each part of a chance that asking adds, and the least and the most that comes of it.
const ASKING: f32 = 3.0;
/// A blow in answer weighs so much more than help.
const WORSE: f32 = 2.0;
const ASKED: (f32, f32) = (0.3, 2.5);
/// How much less an act moves trust for having been expected, and how much trust unmet hope costs at most.
const USED_TO: f32 = 0.7;
const LET_DOWN: f32 = 0.25;
/// What came is a big surprise if something else was at least so likely, or if it was this unlikely from a god they know for so many acts.
const ELSE: f32 = 0.25;
const ODD: f32 = 0.03;
const KNOWN: u32 = 8;
/// How much the last act counts in how well they read the god, and where that starts.
const LATELY: f32 = 0.08;
const UNSURE: f32 = 0.5;
/// What is left of an act in living memory after a day.
const FORGETS: f32 = 0.97;
/// How much trust or dread a god that nobody can make out loses in a day on which it did something.
const UNEASY: f32 = 1.0;
/// So long and from so far they stand and stare after a big surprise.
const STARES: u64 = 4 * STEPS_PER_SECOND;
const FROM: f32 = 14.0;

/// What somebody has worked out about the god: for each kind of act, how much each cue adds to the chance of it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Reads(pub [[f32; CUES]; KINDS]);

/// Something the whole people counts on, or did.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reckons {
    pub cue: u8,
    pub kind: u8,
    pub since: u64,
}

/// An act that nobody saw coming, or help that did not come.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Surprise {
    pub step: u64,
    pub at: [f32; 2],
    /// What came. Nothing if they were let down.
    pub came: Option<u8>,
    /// What they thought likeliest, and its chance.
    pub instead: u8,
    pub sure: f32,
}

/// How a people watches the god.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Watch {
    /// What is going on, looked at once a second, so an act never explains itself.
    pub now: [f32; CUES],
    /// How often each kind of act was seen here, how often the likeliest one was the right one, and how often the commonest so far would have been.
    pub seen: [u32; KINDS],
    pub right: u32,
    pub common: u32,
    /// How many of each kind they saw not long ago: a day counts a little less than the next one.
    pub lately: [f32; KINDS],
    /// The share of late acts that they saw coming, 0 to 1.
    pub reads: f32,
    /// The last act and when it came.
    last: Option<(u8, u64)>,
    pub reckons: Vec<Reckons>,
    pub surprise: Option<Surprise>,
    /// How often hope they had good reason for came to nothing.
    pub let_down: u32,
}

impl Default for Watch {
    fn default() -> Self {
        Self {
            now: [0.0; CUES],
            seen: [0; KINDS],
            right: 0,
            common: 0,
            lately: [0.0; KINDS],
            reads: UNSURE,
            last: None,
            reckons: vec![],
            surprise: None,
            let_down: 0,
        }
    }
}

/// What an act looks like from the ground. A falling star looks like nobody's doing.
pub fn kind(act: Act) -> Option<usize> {
    Some(match act {
        Act::Rained => WATER,
        Act::Grown => FOOD,
        Act::Praised | Act::Healed => KIND,
        Act::Scolded | Act::Hurt | Act::Killed | Act::Struck => HARM,
        Act::Lifted | Act::Carved | Act::Moulded => HAND,
        Act::Starred | Act::Darkened => return None,
    })
}

/// The cues as they are if only this one holds, or none.
pub fn only(cue: usize) -> [f32; CUES] {
    let mut all = [0.0; CUES];
    (all[0], all[cue]) = (1.0, 1.0);
    all
}

/// The place of the largest, the first of equals.
pub fn top(of: &[f32; KINDS]) -> usize {
    (0..KINDS).fold(0, |best, k| if of[k] > of[best] { k } else { best })
}

impl Reads {
    /// The chance that this kind of act comes soon, when these things are going on.
    pub fn chance(&self, kind: usize, now: &[f32; CUES]) -> f32 {
        let sum: f32 = self.0[kind].iter().zip(now).map(|(w, x)| w * x).sum();
        1.0 / (1.0 + exp(-BLANK - sum))
    }

    /// This kind of act came, or a few seconds went by without it.
    fn learn(&mut self, kind: usize, now: &[f32; CUES], came: bool) {
        let off = f32::from(u8::from(came)) - self.chance(kind, now);
        let share = LEARNS * if came { 1.0 } else { LOOKS as f32 / STRETCH as f32 };
        for (w, x) in self.0[kind].iter_mut().zip(now) {
            *w = (*w + share * off * x).clamp(-MOST, MOST);
        }
    }

    /// What asking changes for the better, from -1 to 1: more of this kind of act and of any kindness, less harm.
    fn asking(&self, lack: u8, now: &[f32; CUES]) -> f32 {
        let (kind, cue) = (answer(lack), cue(lack));
        let (mut with, mut without) = (*now, *now);
        (with[cue], without[cue]) = (1.0, 0.0);
        let more = |k: usize| self.chance(k, &with) - self.chance(k, &without);
        more(kind).max(more(KIND)) - WORSE * more(HARM)
    }

    fn towards(&mut self, other: &Reads, share: f32) {
        for (a, b) in self.0.iter_mut().flatten().zip(other.0.iter().flatten()) {
            *a += (b - *a) * share;
        }
    }

    pub(super) fn digest(&self, d: &mut Digest) {
        self.0.iter().flatten().for_each(|w| d.real(*w));
    }
}

impl Watch {
    /// Whether they ever saw the god do anything. Nobody is let down by what they never heard of.
    fn knows(&self) -> bool {
        self.seen.iter().any(|n| *n > 0)
    }

    pub(super) fn digest(&self, d: &mut Digest) {
        self.seen.iter().chain([&self.right, &self.common, &self.let_down]).for_each(|n| d.number(u64::from(*n)));
        d.real(self.reads);
        self.now.iter().chain(&self.lately).for_each(|x| d.real(*x));
        d.number(self.last.map_or(0, |l| l.1 * 16 + u64::from(l.0) + 1));
        d.number(self.surprise.as_ref().map_or(0, |s| s.step * 16 + s.came.map_or(0, |k| u64::from(k) + 1)));
        self.reckons.iter().for_each(|r| d.number(r.since << 8 | u64::from(r.cue) << 4 | u64::from(r.kind)));
    }
}

/// What answers each lack best: water, food, warmth or mercy.
fn answer(lack: u8) -> usize {
    [WATER, FOOD, KIND, KIND][lack as usize]
}

/// What goes on when they make moves against a lack.
pub fn cue(lack: u8) -> usize {
    ASKS + usize::from(lack.min(2))
}

impl People {
    /// Once a second: what goes on in each people. And after each stretch of time everybody learns from what did not come.
    pub(super) fn watch_god(&mut self, step: u64) {
        if !self.reads {
            return;
        }
        let mut now = vec![[0.0f32; CUES]; self.tribes.len()];
        let mut many = vec![0.0f32; self.tribes.len()];
        for b in &self.bodies {
            let t = b.tribe as usize;
            many[t] += 1.0;
            (0..3).for_each(|n| now[t][THIRST + n] += b.wants[n]);
            let asks = match (&b.goal, &b.devout.hope) {
                (Goal::Rite { lack, .. }, _) => Some(*lack),
                (_, Some(hope)) if step < hope.since + LOOKS_UP => Some(hope.lack),
                _ => None,
            };
            if let Some(lack) = asks {
                now[t][cue(lack)] = 1.0;
            }
            if b.strength < 0.35 {
                now[t][DYING] = 1.0;
            }
        }
        for tale in self.tales.iter().rev().take_while(|t| t.step + STRETCH > step) {
            let cue = match tale.what {
                What::Died { .. } => DYING,
                What::Better { .. } => MADE,
                What::Dealt { deed, .. } if [GRABS, DRIVES].contains(&(deed as usize)) => FOUGHT,
                _ => continue,
            };
            now[tale.tribe as usize][cue] = 1.0;
        }
        for (t, tribe) in self.tribes.iter_mut().enumerate() {
            now[t][0] = 1.0;
            // A lack is going on once most feel it.
            (THIRST..=COLD).for_each(|c| now[t][c] = ((now[t][c] / many[t].max(1.0) - 0.35) * 4.0).clamp(0.0, 1.0));
            now[t][AGAIN] = f32::from(u8::from(tribe.watch.last.is_some_and(|l| l.1 + STRETCH > step)));
            tribe.watch.now = now[t];
        }
        // Wherever they are, they know that nothing came: they would have heard of it.
        if step.is_multiple_of(LOOKS) {
            for b in &mut self.bodies {
                let now = &self.tribes[b.tribe as usize].watch.now;
                (0..KINDS).for_each(|k| b.reads.learn(k, now, false));
            }
        }
    }

    /// How much more or less than usual an act moves somebody's trust, because of what they expected.
    pub(super) fn struck_by(&self, i: usize, act: Act, feels: f32) -> f32 {
        let Some(k) = kind(act).filter(|_| self.reads) else { return 1.0 };
        let now = &self.tribes[self.bodies[i].tribe as usize].watch.now;
        let chance = |k| self.bodies[i].reads.chance(k, now);
        // Kindness where a blow was expected, and a blow where help was.
        let other = if feels < 0.0 { chance(WATER).max(chance(FOOD)).max(chance(KIND)) } else { chance(HARM) };
        1.0 - USED_TO * chance(k) + if k == HARM || feels >= 0.0 { other } else { 0.0 }
    }

    /// An act came, and these people saw it: was it what they thought? Then they learn from it.
    pub(super) fn guessed(&mut self, step: u64, act: Act, at: [f32; 2], saw: &[usize]) {
        let Some(k) = kind(act).filter(|_| self.reads) else { return };
        for t in 0..self.tribes.len() {
            let here: Vec<usize> = saw.iter().copied().filter(|i| self.bodies[*i].tribe as usize == t).collect();
            let watch = &self.tribes[t].watch;
            if here.is_empty() || watch.last.is_some_and(|l| l.0 as usize == k && l.1 + SAME > step) {
                continue;
            }
            let now = watch.now;
            let mut sum = [0.0; KINDS];
            for i in &here {
                let reads = &mut self.bodies[*i].reads;
                (0..KINDS).for_each(|k| sum[k] += reads.chance(k, &now) / here.len() as f32);
                reads.learn(k, &now, true);
            }
            let watch = &mut self.tribes[t].watch;
            let (known, guess) = (watch.seen.iter().sum::<u32>(), top(&sum));
            if known > 0 {
                watch.right += u32::from(guess == k);
                watch.reads += (f32::from(u8::from(guess == k)) - watch.reads) * LATELY;
                watch.common += u32::from(top(&watch.seen.map(|n| n as f32)) == k);
            }
            if guess != k && sum[guess] > ELSE || known >= KNOWN && sum[k] < ODD {
                watch.surprise = Some(Surprise {
                    step,
                    at,
                    came: Some(k as u8),
                    instead: guess as u8,
                    sure: sum[guess],
                });
            }
            watch.seen[k] += 1;
            watch.lately[k] += 1.0;
            watch.last = Some((k as u8, step));
        }
    }

    /// How much sooner or later than usual somebody asks the sky against a lack.
    pub(super) fn minded_to_ask(&self, i: usize, lack: u8) -> f32 {
        if !self.reads {
            return 1.0;
        }
        let b = &self.bodies[i];
        let watch = &self.tribes[b.tribe as usize].watch;
        if !watch.knows() {
            return 1.0;
        }
        // Why ask somebody nobody can make out?
        let heeds = (0.5 + watch.reads).min(1.0);
        (heeds + ASKING * b.reads.asking(lack, &watch.now)).clamp(ASKED.0, ASKED.1)
    }

    /// Something came out of the blue near them, and they stand and stare.
    pub(super) fn stares(&self, i: usize, step: u64) -> bool {
        let b = &self.bodies[i];
        let fresh = self.tribes[b.tribe as usize].watch.surprise.as_ref().filter(|s| s.came.is_some() && step < s.step + STARES);
        fresh.is_some_and(|s| super::body::far(s.at, b.at) < FROM)
    }

    /// They asked, and nothing came. The surer they were, the harder it is to take.
    pub(super) fn let_down(&mut self, i: usize, step: u64, lack: u8, led: bool) {
        let (k, t) = (answer(lack), self.bodies[i].tribe as usize);
        if !self.reads || !self.tribes[t].watch.knows() {
            return;
        }
        let mut asked = self.tribes[t].watch.now;
        asked[cue(lack)] = 1.0;
        let b = &mut self.bodies[i];
        let sure = b.reads.chance(k, &asked);
        b.trust = (b.trust - LET_DOWN * sure).max(-1.0);
        if led && sure > ELSE {
            let watch = &mut self.tribes[t].watch;
            watch.let_down += 1;
            watch.surprise = Some(Surprise {
                step,
                at: b.at,
                came: None,
                instead: k as u8,
                sure,
            });
        }
    }

    /// A child grows up with part of what its parent expects of the god.
    pub(super) fn told_of_god(&mut self, parent: u32, child: usize) {
        if let Some(held) = self.body(parent).map(|p| p.reads.clone()) {
            self.bodies[child].reads.towards(&held, RAISED);
        }
    }

    /// What a people expects together: the chance of each kind of act with these things going on, on average.
    pub fn expects(&self, tribe: u8, now: &[f32; CUES]) -> [f32; KINDS] {
        let own = self.bodies.iter().filter(|b| b.tribe == tribe);
        let (sum, many) = own.fold(([0.0; KINDS], 0.0f32), |(mut sum, many), b| {
            (0..KINDS).for_each(|k| sum[k] += b.reads.chance(k, now));
            (sum, many + 1.0)
        });
        sum.map(|s| s / many.max(1.0))
    }

    /// Each evening they talk about the god, and now and then a people finds that it counts on something, or no longer does.
    pub(super) fn reckon(&mut self, step: u64) {
        if !self.reads {
            return;
        }
        for t in 0..self.tribes.len() {
            let own: Vec<usize> = (0..self.bodies.len()).filter(|i| self.bodies[*i].tribe as usize == t).collect();
            if own.is_empty() {
                continue;
            }
            let mut mean = Reads::default();
            for (n, i) in own.iter().enumerate() {
                mean.towards(&self.bodies[*i].reads, 1.0 / (n + 1) as f32);
            }
            self.tribes[t].watch.lately.iter_mut().for_each(|n| *n *= FORGETS);
            let watch = &self.tribes[t].watch;
            // On a day without any act nothing unsettles them.
            let acted = watch.last.is_some_and(|l| l.1 + DAY_STEPS > step);
            let keeps = 1.0 - if acted { UNEASY * (1.0 - watch.reads) * (1.0 - watch.reads) } else { 0.0 };
            for i in &own {
                self.bodies[*i].reads.towards(&mean, TALKS);
                self.bodies[*i].trust *= keeps;
            }
            let (plain, tribe) = (self.expects(t as u8, &only(0)), t as u8);
            let mut found: Option<(f32, usize, usize)> = None;
            let mut lost = vec![];
            for cue in 1..CUES {
                let with = self.expects(tribe, &only(cue));
                for k in 0..KINDS {
                    let had = self.tribes[t].watch.reckons.iter().any(|r| r.cue as usize == cue && r.kind as usize == k);
                    if had && with[k] < DOUBTS {
                        lost.push((cue as u8, k as u8));
                    } else if !had && with[k] > COUNTS && with[k] > plain[k] * TIMES && found.is_none_or(|f| f.0 < with[k]) {
                        found = Some((with[k], cue, k));
                    }
                }
            }
            for (cue, kind) in lost {
                self.tribes[t].watch.reckons.retain(|r| (r.cue, r.kind) != (cue, kind));
                self.tell(step, tribe, What::Doubts { cue, kind });
            }
            // One new thought an evening is enough.
            if let Some((_, cue, k)) = found.filter(|_| own.len() >= 4) {
                let sure = |i: &usize| self.bodies[*i].reads.chance(k, &only(cue));
                let first = own.iter().fold(own[0], |best, i| if sure(i) > sure(&best) { *i } else { best });
                let who = self.bodies[first].id;
                let (cue, kind) = (cue as u8, k as u8);
                self.tribes[t].watch.reckons.push(Reckons { cue, kind, since: step });
                self.tell(step, tribe, What::Reckons { who, cue, kind });
            }
        }
    }
}
