//! Minds. Everybody starts with a blank brain and learns for as long as they live.
//!
//! A person guesses one thing: *how much better than my best would this change be?* That question is the whole trick.
//! Brains that guess what a thing will do turn timid, and invent worse than blind luck (see `prototypes/open-workshop`).
//!
//! Minds never see the world itself, only what [`body::Body`] lets through. They give back [`Tried`] notes, which
//! hold the reason, the earlier thing and the example or praise behind every try, so the game can always show why.

pub mod body;
pub mod brain;
pub mod choose;
pub mod coin;
pub mod memory;
pub mod nature;
pub mod person;
pub mod thought;
pub mod tongue;

use crate::digest::Digest;
use body::{Body, NEEDS};
use choose::{Ideas, Why};
pub use person::Known;
use person::{Last, Person, Source};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thought::{Head, Thought};

/// How far praise and scolding pull a liking, for praise of size one.
const TASTE: f32 = 2.0;

/// Something somebody made that at least one person keeps, or that a kept thing grew from.
#[derive(Clone, Serialize, Deserialize)]
pub struct Work<T> {
    pub thing: T,
    pub doing: usize,
    pub maker: u32,
    /// The earlier work it was changed from.
    pub from: Option<u32>,
    /// The work it was shaped with.
    pub with: Option<u32>,
    pub gave: [f32; NEEDS],
    pub step: u64,
    /// What the god did with it: any of `PRAISED`, `SCOLDED` and `CARVED` added up. For whoever follows a thing back to its beginnings.
    pub touched: u8,
}

pub const PRAISED: u8 = 1;
pub const SCOLDED: u8 = 2;
pub const CARVED: u8 = 4;
/// It came to its maker in a dream.
pub const DREAMT: u8 = 16;

/// A thing the god put before somebody's mind.
#[derive(Clone, Serialize, Deserialize)]
pub struct Dream<T> {
    pub doing: usize,
    pub thing: T,
    /// How many more times it comes to mind when they look for something better for that doing.
    pub left: u8,
}

/// How often a dream comes back before it fades.
const COMES_BACK: u8 = 4;
pub const GIVEN: u8 = 8;
/// And this: it was found, left by a people that is gone. Its maker is whoever first made something of it.
pub const FOUND: u8 = 32;
/// The maker of what the god shaped.
pub const GOD: u32 = u32::MAX;
/// The maker of a thing that was found, as long as nobody made anything of it. So far from `GOD` that they differ as 32 bit reals too.
pub const LOST: u32 = u32::MAX - (1 << 16);

/// A note of one try, for the log, the drawings and the "why" view.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tried {
    pub step: u64,
    pub who: u32,
    pub doing: usize,
    /// The work that was used or made. It is only in [`Minds::works`] if somebody kept it.
    pub work: u32,
    /// False if they used a thing just as it was.
    pub changed: bool,
    /// The earlier work this one was changed from.
    pub from: Option<u32>,
    /// Whose example that earlier work was.
    pub shown_by: Option<u32>,
    /// They went on from it, or used it, because the god had praised it.
    pub treasured: bool,
    pub why: Why,
    /// Who gave them their liking for this doing.
    pub liking_from: Option<Source>,
    pub gave: [f32; NEEDS],
    /// How much better it was than anything this person had. Zero or less if it was not.
    pub better: f32,
}

/// What somebody is on their way to do, and with what.
#[derive(Clone, Serialize, Deserialize)]
pub struct Plan<T> {
    pub doing: usize,
    pub why: Why,
    pub liking_from: Option<Source>,
    pub thing: T,
    /// What they use, or what they changed to get it.
    pub from: Option<Known>,
    /// The god had praised that thing before they planned this.
    pub treasured: bool,
    /// What the thing they changed gave before.
    pub had: f32,
    /// The god sent it in a dream.
    pub dreamt: bool,
    /// What they shaped it with.
    pub with: Option<u32>,
    /// How the change felt, or what they see in a thing they found. Empty if they use something they know.
    pub senses: Vec<f32>,
    /// They found it as it is and wonder what it is good for.
    pub found: bool,
}

impl<T> Plan<T> {
    pub fn changed(&self) -> bool {
        !self.senses.is_empty() && !self.found
    }
}

/// Settings that tests change to see what matters. The game uses the defaults.
#[derive(Clone, Serialize, Deserialize)]
pub struct Habits {
    /// Changes are picked by chance instead of by the brain.
    pub blind: bool,
    /// How many tries somebody remembers.
    pub remembers: usize,
    /// Elders tell others what they lived through.
    pub tells: bool,
}

impl Default for Habits {
    fn default() -> Self {
        Self {
            blind: false,
            remembers: 1000,
            tells: true,
        }
    }
}

/// On ground worse than this, a poor result says nothing about the thing in their hands.
const FAIR: f32 = 0.7;
/// On ground worse than this nobody can tell anything.
const POOR: f32 = 0.3;
/// How much chance there is in what somebody takes an unknown thing to be for.
const WILD: f32 = 0.3;
/// How likely one look is enough to do as somebody else does. At 1 a whole people knows whatever one of them found within days, and nobody
/// needs a teacher.
const COPIES: f32 = 0.02;
/// How far a leap makes somebody like what led to it.
const DELIGHTS: f32 = 0.15;

/// How a dream ended.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum End {
    /// It came to mind a few times, and each time they expected more of something else.
    Faded,
    /// They tried it, and it gave this much more than the best they had.
    Tried(f32),
    /// They tried it, and what it is good for shows only later.
    Waits,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Dreamt {
    /// Counts up, so whoever reads this knows what is new.
    pub number: u32,
    pub who: u32,
    pub doing: usize,
    pub end: End,
}

/// How many ended dreams are remembered.
const ENDED: usize = 24;

#[derive(Serialize, Deserialize)]
#[serde(bound(serialize = "T: Serialize", deserialize = "T: serde::de::DeserializeOwned"))]
pub struct Minds<T> {
    seed: u64,
    pub habits: Habits,
    /// In order of birth.
    pub people: Vec<Person>,
    /// Kept works by number. A sorted map, so walking it is the same everywhere.
    pub works: BTreeMap<u32, Work<T>>,
    /// What each person used or made last, by person, even if nobody keeps it: the god may still praise it.
    pub last_had: BTreeMap<u32, Work<T>>,
    /// Works that are carved in stone. They are never forgotten.
    pub carved: Vec<u32>,
    /// What the god sent them in a dream and they have not tried yet, by person.
    pub dreams: BTreeMap<u32, Dream<T>>,
    /// What became of the last dreams, for the page. Nothing steers by it.
    pub dreamt: Vec<Dreamt>,
    next_person: u32,
    next_work: u32,
    #[serde(skip)]
    ideas: Ideas<T>,
    /// What went through each head lately, for whoever looks in.
    #[serde(skip)]
    pub heads: BTreeMap<u32, Head<T>>,
}

impl<T: Clone> Minds<T> {
    pub fn new(seed: u64, habits: Habits) -> Self {
        Self {
            seed,
            habits,
            people: vec![],
            works: BTreeMap::new(),
            last_had: BTreeMap::new(),
            carved: vec![],
            dreams: BTreeMap::new(),
            dreamt: vec![],
            next_person: 0,
            next_work: 1,
            ideas: Ideas::default(),
            heads: BTreeMap::new(),
        }
    }

    fn at(&self, id: u32) -> Option<usize> {
        self.people.binary_search_by_key(&id, |p| p.id).ok()
    }

    pub fn person(&self, id: u32) -> Option<&Person> {
        self.at(id).map(|i| &self.people[i])
    }

    /// A child with a blank brain. If somebody raises it, it is shown some of the best things they have.
    pub fn birth<B: Body<Thing = T>>(&mut self, step: u64, raised_by: Option<u32>, body: &B) -> u32 {
        let id = self.next_person;
        self.next_person += 1;
        let mut child = Person::new(self.seed, id, step, body.doings(), body.senses(), self.habits.remembers);
        child.later = (0..body.doings()).map(|d| body.waits(d)).collect();
        child.nature = raised_by.and_then(|e| self.person(e)).map_or(child.nature, |e| e.nature.child(&mut child.luck));
        if let Some(elder) = raised_by.and_then(|e| self.person(e)) {
            for (doing, row) in elder.known.iter().enumerate() {
                if let Some(best) = row.first().filter(|_| child.luck.unit() < 0.6) {
                    child.keep(
                        doing,
                        Known {
                            shown_by: Some(elder.id),
                            ..best.clone()
                        },
                    );
                }
            }
            for (doing, treasure) in elder.treasure.iter().enumerate() {
                if let Some(known) = treasure.as_ref().filter(|_| child.luck.unit() < 0.6) {
                    child.treasure[doing] = Some(Known {
                        shown_by: Some(elder.id),
                        ..known.clone()
                    });
                }
            }
        }
        self.people.push(child);
        id
    }

    /// Somebody dies. What only they knew is lost, unless a thing others keep grew from it.
    pub fn death(&mut self, id: u32) {
        if let Some(i) = self.at(id) {
            self.people.remove(i);
            self.last_had.remove(&id);
            self.heads.remove(&id);
            self.dreams.remove(&id);
            self.forget();
        }
    }

    /// They can no longer make some of what they know.
    pub fn keep_only(&mut self, who: u32, can: impl Fn(&T) -> bool) {
        let Some(i) = self.at(who) else { return };
        let (person, works) = (&mut self.people[i], &self.works);
        let may = |k: &Known| works.get(&k.work).is_none_or(|w| can(&w.thing));
        person.known.iter_mut().for_each(|row| row.retain(may));
        person.treasure.iter_mut().filter(|t| t.as_ref().is_some_and(|k| !may(k))).for_each(|t| *t = None);
    }

    /// Drop works that nobody keeps and that no kept work grew from.
    fn forget(&mut self) {
        let (mut keep, mut tools) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
        // Whoever praises somebody's last thing should still be able to see what it grew from.
        let last = self.last_had.values().filter_map(|w| w.from);
        let have = self.people.iter().flat_map(|p| p.known.iter().flatten().chain(p.treasure.iter().flatten())).map(|k| k.work);
        for work in have.chain(last).chain(self.carved.iter().copied()) {
            let mut next = Some(work);
            // What a tool once grew from may be forgotten already when somebody takes that tool up as a thing of its own.
            while let Some(work) = next.filter(|w| self.works.contains_key(w) && keep.insert(*w)) {
                next = self.works[&work].from;
                // What it was shaped with is kept too, but not where that came from.
                tools.extend(self.works[&work].with);
            }
        }
        self.works.retain(|work, _| keep.contains(work) || tools.contains(work));
    }

    /// One person decides, does it, feels it and learns, all at once. Those who watch learn too.
    /// `watchers` is up to the world: who is near and looking.
    pub fn act<B: Body<Thing = T>>(&mut self, step: u64, who: u32, watchers: &[u32], body: &mut B) -> Option<Tried> {
        let plan = self.plan(who, body)?;
        self.carry_out(step, who, plan, watchers, body)
    }

    /// One person decides what to do and with what. The world may let them walk somewhere before they [`Self::carry_out`] it.
    pub fn plan<B: Body<Thing = T>>(&mut self, who: u32, body: &B) -> Option<Plan<T>> {
        let i = self.at(who)?;
        let person = &mut self.people[i];
        let (doing, why) = choose::doing(person, &body.wants(who));
        self.plan_for(i, doing, why, body)
    }

    /// Somebody called them to a doing. If it tempts them at all, they come with the best they have for it, or think of something.
    pub fn answer<B: Body<Thing = T>>(&mut self, who: u32, doing: usize, eager: f32, body: &B) -> Option<Plan<T>> {
        let i = self.at(who)?;
        let why = choose::tempted(&self.people[i], &body.wants(who), doing, eager)?;
        self.proven(i, doing, why).or_else(|| self.plan_for(i, doing, why, body))
    }

    /// In dire need nobody experiments: they use what gave them the most of it, if that is more than `bare` hands bring here now.
    /// `place` says how much a doing gives around here, from 0 to 1.
    pub fn rely(&self, who: u32, need: usize, bare: f32, place: impl Fn(usize) -> f32) -> Option<Plan<T>> {
        let i = self.at(who)?;
        let mut best: Option<(f32, usize, &Known)> = None;
        for (doing, known) in self.people[i].known.iter().enumerate() {
            let Some(k) = known.iter().max_by(|a, b| a.gave[need].total_cmp(&b.gave[need])) else { continue };
            let gets = nature::gets(self.people[i].skill[doing]);
            let least = best.map_or(bare, |b| b.0);
            // Looking around takes a while, so only for what could be better at all.
            let good = if k.gave[need] * gets > least {
                k.gave[need] * gets * place(doing).min(self.people[i].lately[doing])
            } else {
                0.0
            };
            if good > least {
                best = Some((good, doing, k));
            }
        }
        let (_, doing, used) = best?;
        Some(self.with(i, doing, Why { need: 1.0, ..Why::default() }, used.clone()))
    }

    /// Use the best they have for it, just as it is.
    fn proven(&self, i: usize, doing: usize, why: Why) -> Option<Plan<T>> {
        let used = self.people[i].known[doing].first()?.clone();
        Some(self.with(i, doing, why, used))
    }

    fn with(&self, i: usize, doing: usize, why: Why, used: Known) -> Plan<T> {
        let person = &self.people[i];
        Plan {
            doing,
            why,
            liking_from: person.likes[doing].from.filter(|_| why.liking != 0.0),
            thing: self.works[&used.work].thing.clone(),
            treasured: person.treasures(doing, Some(&used)),
            from: Some(used),
            senses: vec![],
            found: false,
            had: 0.0,
            dreamt: false,
            with: None,
        }
    }

    /// What the god praised or carved, and they have never made themselves, they first make just as they saw it. Only then can they tell
    /// whether it is any good here, and go on from it.
    fn copied<B: Body<Thing = T>>(&mut self, i: usize, doing: usize, why: Why, body: &B) -> Option<Plan<T>> {
        let person = &mut self.people[i];
        let shown = person.treasure[doing].clone().filter(|t| person.known[doing].iter().all(|k| k.work != t.work))?;
        let looks = body.looks(&self.works.get(&shown.work)?.thing);
        if !person.tried.insert((doing as u8, looks)) {
            return None;
        }
        Some(self.with(i, doing, why, shown))
    }

    /// `i` is their place in `people`.
    fn plan_for<B: Body<Thing = T>>(&mut self, i: usize, doing: usize, why: Why, body: &B) -> Option<Plan<T>> {
        if let Some(plan) = self.copied(i, doing, why, body) {
            return Some(plan);
        }
        let person = &mut self.people[i];
        let who = person.id;
        let liking_from = person.likes[doing].from.filter(|_| why.liking != 0.0);
        // Often what they have is good enough, and they just use it.
        // What they only get back later they gamble with less, the better what they have has proved.
        let sure = if person.later[doing] { 0.2 + 0.7 * (person.best(doing) / 2.0).min(1.0) } else { 0.2 };
        let sure = person.nature.sure(sure);
        if !person.known[doing].is_empty() && person.luck.unit() < sure {
            return self.proven(i, doing, why);
        }
        let dream = self.dreams.get(&person.id).filter(|d| d.doing == doing).map(|d| d.thing.clone());
        let at = choose::change(person, doing, body, &self.works, &mut self.ideas, dream.as_ref(), self.habits.blind)?;
        let dreamt = self.ideas.0[at].dreamt;
        if dream.is_some() {
            self.fade(who, dreamt);
        }
        let person = &self.people[i];
        let idea = &self.ideas.0[at];
        let from = idea.from.as_ref().and_then(|k| Some(self.works.get(&k.work)?.thing.clone()));
        let thought = Thought::new(doing, from, &self.ideas, at, person.best(doing));
        self.heads.entry(person.id).or_default().thinks(thought);
        Some(Plan {
            doing,
            why,
            liking_from,
            thing: idea.thing.clone(),
            treasured: person.treasures(doing, idea.from.as_ref()),
            from: idea.from.clone(),
            senses: idea.senses.clone(),
            had: idea.had,
            dreamt,
            with: idea.with,
            found: false,
        })
    }

    /// A dream came to mind: it fades a little, or is done with once they try it.
    fn fade(&mut self, who: u32, tried: bool) {
        if let Some(d) = self.dreams.get_mut(&who) {
            d.left -= 1;
            let (doing, over) = (d.doing, d.left == 0);
            if tried || over {
                self.dreams.remove(&who);
            }
            if over && !tried {
                self.ended(who, doing, End::Faded);
            }
        }
    }

    fn ended(&mut self, who: u32, doing: usize, end: End) {
        let number = self.dreamt.last().map_or(1, |d| d.number + 1);
        if self.dreamt.len() == ENDED {
            self.dreamt.remove(0);
        }
        self.dreamt.push(Dreamt { number, who, doing, end });
    }

    /// The god puts a thing before somebody's mind, for some doing. It becomes one of the changes they imagine the next few times they look for
    /// something better for it, and their own brain decides whether to try. False if nobody hears, or if they have no such stuff where they live.
    pub fn inspire<B: Body<Thing = T>>(&mut self, who: u32, doing: usize, thing: &T, body: &B) -> bool {
        if self.at(who).is_none() || doing >= body.doings() || !body.within_reach(who, thing) {
            return false;
        }
        self.dreams.insert(
            who,
            Dream {
                doing,
                thing: thing.clone(),
                left: COMES_BACK,
            },
        );
        true
    }

    /// They do what they planned, feel it and learn. Those who watch learn too.
    pub fn carry_out<B: Body<Thing = T>>(&mut self, step: u64, who: u32, plan: Plan<T>, watchers: &[u32], body: &mut B) -> Option<Tried> {
        let i = self.at(who)?;
        let person = &mut self.people[i];
        let (doing, changed) = (plan.doing, plan.changed());
        person.has_done(doing);
        let mut note = Tried {
            step,
            who,
            doing,
            work: 0,
            changed,
            from: None,
            shown_by: plan.from.as_ref().and_then(|k| k.shown_by),
            treasured: plan.treasured,
            why: plan.why,
            liking_from: plan.liking_from,
            gave: body.attempt(who, &plan.thing, doing),
            better: 0.0,
        };
        let gave = note.gave;
        let mut last = Last {
            doing,
            known: Known {
                work: 0,
                gave: note.gave,
                shown_by: None,
            },
            could_make: watchers.iter().copied().filter(|w| body.within_reach(*w, &plan.thing)).collect(),
            senses: vec![],
            truth: 0.0,
            watched_by: watchers.to_vec(),
        };
        let work = |thing: &T, from| Work {
            thing: thing.clone(),
            doing,
            maker: who,
            from,
            with: plan.with.filter(|_| changed),
            gave,
            step,
            touched: 0,
        };
        if !changed {
            let had = plan.from?;
            if !body.waits(doing) {
                person.went_lately(doing, note.gave.iter().sum::<f32>() / had.worth().max(0.1));
            }
            // On poor ground a thing does less than it can. They blame the ground, or everything they know would be lost in one winter.
            let poor = body.waits(doing) || body.place() < FAIR && note.gave.iter().sum::<f32>() < had.worth();
            let used = Known {
                gave: if poor { had.gave } else { note.gave },
                ..had
            };
            note.work = used.work;
            person.felt(doing, used.work, used.gave);
            // They made what a carving showed for the first time.
            if !body.waits(doing) {
                person.keep(doing, used.clone());
                // Whoever remembered it may have died since they planned it. Now somebody does again.
                if person.known[doing].iter().any(|k| k.work == used.work) {
                    self.works.entry(used.work).or_insert_with(|| work(&plan.thing, None));
                }
            }
            last.known = used.clone();
            // A thing they made nothing of before is a lesson, whoever shaped it: what it gives, against having nothing.
            if !plan.senses.is_empty() && !body.waits(doing) && body.place() > POOR {
                last.truth = person.learn(&plan.senses, doing, note.gave.iter().sum::<f32>() / body.place(), (who, step), 10);
                last.senses.clone_from(&plan.senses);
            }
            person.last = Some(last);
            let had = self.works.get(&used.work).cloned().unwrap_or_else(|| work(&plan.thing, None));
            self.last_had.insert(who, had);
            // Somebody may have died since they planned it, and the last memory of it with them.
            if self.works.contains_key(&used.work) {
                self.show((who, step), watchers, doing, &used, &plan.thing, None, body);
            }
            return Some(note);
        }
        note.from = plan.from.map(|k| k.work).filter(|w| self.works.contains_key(w));
        note.work = self.next_work;
        self.next_work += 1;
        let made = Known {
            work: note.work,
            gave: note.gave,
            shown_by: None,
        };
        note.better = made.worth() - person.best(doing);
        // They allow for the ground: what gives little on bare ground may be a good thing. Where there is nearly nothing they learn nothing.
        let gained = (body.place() > POOR).then(|| made.worth() / body.place() - plan.had);
        if !body.waits(doing) {
            self.heads.entry(who).or_default().learns(doing, &plan.senses, gained);
        }
        if note.better > 0.25 {
            person.likes[doing].delight(TASTE, DELIGHTS * note.better.min(1.0));
        }
        if !body.waits(doing) {
            last.truth = gained.map_or(0.0, |g| person.learn(&plan.senses, doing, g, (who, step), 10));
        }
        last.senses.clone_from(&plan.senses);
        last.known = made.clone();
        person.last = Some(last);
        person.keep(doing, made.clone());
        // What only shows its worth later is judged then, in `proved`.
        if plan.treasured && !body.waits(doing) {
            person.went_on(doing, &made);
        }
        let lesson = gained.filter(|_| !body.waits(doing)).map(|g| (&plan.senses[..], g));
        self.show((who, step), watchers, doing, &made, &plan.thing, lesson, body);
        let mut made_now = work(&plan.thing, note.from);
        if plan.dreamt {
            made_now.touched |= DREAMT;
            self.ended(who, doing, if body.waits(doing) { End::Waits } else { End::Tried(note.better) });
        }
        if self.people.iter().any(|p| p.known[doing].iter().chain(&p.treasure[doing]).any(|k| k.work == note.work)) {
            self.works.insert(note.work, made_now.clone());
        }
        self.last_had.insert(who, made_now);
        Some(note)
    }

    /// Others watch: they learn from it, may take it over, and the younger ones pick up the elder's taste.
    #[allow(clippy::too_many_arguments)]
    fn show<B: Body<Thing = T>>(&mut self, lived: (u32, u64), watchers: &[u32], doing: usize, known: &Known, thing: &T, lesson: Option<(&[f32], f32)>, body: &B) {
        let who = lived.0;
        let Some(i) = self.at(who) else { return };
        let (born, taste) = (self.people[i].born, self.people[i].likes[doing]);
        for w in watchers.iter().filter(|w| **w != who) {
            let Some(j) = self.at(*w) else { continue };
            let watcher = &mut self.people[j];
            if let Some((senses, gained)) = lesson {
                watcher.learn(senses, doing, gained, lived, 3);
            }
            if watcher.born > born {
                watcher.likes[doing].take_on(taste, watcher.nature.takes_after(), who);
            }
            if body.within_reach(*w, thing) && watcher.luck.unit() < COPIES {
                watcher.keep(doing, Known { shown_by: Some(who), ..known.clone() });
            }
        }
    }

    /// The god praises (above zero) or scolds (below zero) what somebody did last. Those who watched it take some of it in.
    ///
    /// Praise does two things: they come to like the doing, and they treasure the thing and go on from it, even if it does no good yet.
    /// That is how a god helps with things that only work once several steps are right.
    ///
    /// Praise only says something if it singles something out (see [`Person::heed`]). Without that, whatever people do most is
    /// praised most, they do it even more, and they forget the rest.
    pub fn praise(&mut self, step: u64, who: u32, much: f32) {
        let Some(i) = self.at(who) else { return };
        let person = &mut self.people[i];
        let Some(last) = person.last.clone() else { return };
        let clear = person.heed(last.doing, much);
        person.likes[last.doing].drift(much * TASTE * clear, 0.2, Source::God);
        if !last.senses.is_empty() {
            person.brain.learn(last.doing, &last.senses, last.truth + much * clear);
            person.memory.add(last.doing, &last.senses, last.truth + much * clear, (who, step));
        }
        person.treasure(last.doing, &last.known, much, clear);
        for w in last.watched_by.iter().filter(|w| **w != who) {
            if let Some(j) = self.at(*w) {
                let clear = self.people[j].heed(last.doing, much);
                self.people[j].likes[last.doing].drift(much * TASTE * clear, 0.1, Source::God);
                if last.could_make.contains(w) {
                    let known = Known {
                        shown_by: Some(who),
                        ..last.known.clone()
                    };
                    self.people[j].treasure(last.doing, &known, much, clear);
                }
            }
        }
        if much > 0.0 && !self.works.contains_key(&last.known.work) {
            self.works.insert(last.known.work, self.last_had[&who].clone());
        }
        self.touch(who, last.known.work, if much > 0.0 { PRAISED } else { SCOLDED });
    }

    fn touch(&mut self, who: u32, work: u32, how: u8) {
        self.works.get_mut(&work).into_iter().chain(self.last_had.get_mut(&who)).for_each(|w| w.touched |= how);
    }

    /// A piece of work and what it grew from, newest first, as far as anybody remembers.
    pub fn line(&self, work: u32) -> Vec<(u32, &Work<T>)> {
        let mut next = Some(work);
        std::iter::from_fn(|| {
            let at = next?;
            let w = self.works.get(&at)?;
            next = w.from;
            Some((at, w))
        })
        .collect()
    }

    /// Something happened that they take to be about a doing: from -1, a punishment for it, to 1, a reward.
    pub fn omen(&mut self, who: u32, doing: usize, feels: f32) {
        if let Some(i) = self.at(who) {
            self.people[i].likes[doing].drift(feels * TASTE, 0.12, Source::God);
        }
    }

    /// Something done long ago turned out to be good for this much, when `lack` was how badly it was needed. Whoever sees that likes the
    /// doing more, and has the thing at hand from now on. `of` is the work, its maker, and the work it came from.
    #[allow(clippy::too_many_arguments)]
    pub fn proved(&mut self, step: u64, who: u32, doing: usize, of: (u32, u32, Option<u32>), thing: &T, gave: [f32; NEEDS], lack: f32) {
        let Some(i) = self.at(who) else { return };
        let (work, maker, from) = of;
        let known = Known {
            work,
            gave,
            shown_by: (maker != who).then_some(maker),
        };
        let person = &mut self.people[i];
        // Their own try at what the god praised has now shown what it is good for.
        if maker == who && from.is_some() && person.treasure[doing].as_ref().map(|t| t.work) == from {
            person.went_on(doing, &known);
        }
        let like = &mut person.likes[doing];
        if like.much < TASTE {
            like.much += (TASTE - like.much) * 0.1 * lack * (gave.iter().sum::<f32>()).clamp(0.0, 1.0);
        }
        if person.known[doing].iter().any(|k| k.work == work) {
            let best = person.known[doing]
                .iter()
                .find(|k| k.work == work)
                .map_or(gave, |k| if k.worth() > known.worth() { k.gave } else { gave });
            person.felt(doing, work, best);
        } else {
            person.keep(doing, known);
        }
        let holds = person.known[doing].iter().chain(&person.treasure[doing]).any(|k| k.work == work);
        if holds && !self.works.contains_key(&work) {
            let from = from.filter(|w| self.works.contains_key(w));
            self.works.insert(
                work,
                Work {
                    thing: thing.clone(),
                    doing,
                    maker,
                    from,
                    with: None,
                    gave,
                    step,
                    touched: 0,
                },
            );
        }
    }

    /// Somebody tells another of so many tries that stuck in their mind, their own or ones they were told of themselves. What is understood
    /// can outlive whoever understood it.
    pub fn tell(&mut self, teller: u32, listener: u32, many: usize) {
        let (Some(t), Some(l)) = (self.at(teller), self.at(listener)) else { return };
        if t == l || !self.habits.tells {
            return;
        }
        for _ in 0..many {
            let luck = &mut self.people[l].luck.clone();
            let Some((doing, senses, truth, lived)) = self.people[t].memory.story(luck) else { return };
            let senses = senses.to_vec();
            self.people[l].luck = luck.clone();
            self.people[l].hears(doing, &senses, truth, lived);
        }
    }

    /// While they sleep, tries they remember go through their head again. What they lived through or heard by day settles then.
    pub fn sleep(&mut self, who: u32, times: usize) {
        if let Some(i) = self.at(who) {
            let Person { memory, brain, luck, .. } = &mut self.people[i];
            memory.go_over(times, brain, luck);
        }
    }

    /// All that will ever come of something they once tried has come of it.
    pub fn came_of(&mut self, step: u64, who: u32, doing: usize, senses: &[f32], worth: f32) {
        if let Some(i) = self.at(who) {
            let better = worth - self.people[i].best(doing);
            self.heads.entry(who).or_default().learns(doing, senses, Some(better));
            self.people[i].learn(senses, doing, better, (who, step), 10);
        }
    }

    /// It hurt to do this.
    pub fn pain(&mut self, who: u32, doing: usize) {
        if let Some(i) = self.at(who) {
            self.people[i].likes[doing].sour(-TASTE, 0.1);
        }
    }

    /// They did this, and what they need most is as bad as before. Whatever taste they have for it, from whomever, wears off a little.
    pub fn pinch(&mut self, who: u32, doing: usize, share: f32) {
        if let Some(i) = self.at(who) {
            let like = &mut self.people[i].likes[doing];
            if like.much > 0.0 {
                like.sour(0.0, share);
            }
        }
    }

    /// What they believe about each doing in the circumstances they are in.
    pub fn lean(&mut self, who: u32, leans: Vec<f32>) {
        if let Some(i) = self.at(who) {
            self.people[i].leans = leans;
        }
    }

    /// What somebody made or used last, to keep for good, with what it was for.
    pub fn keepsake(&mut self, who: u32) -> Option<(Known, T, usize)> {
        let last = self.person(who)?.last.as_ref()?;
        let (known, doing) = (last.known.clone(), last.doing);
        let work = self.last_had.get(&who)?.clone();
        let thing = work.thing.clone();
        self.works.entry(known.work).or_insert(work);
        self.touch(who, known.work, CARVED);
        Some((known, thing, doing))
    }

    /// They see a thing the god carved in stone. If they could make it where they live, they will make it, and may go on from it.
    /// It shows them how, and not that they should love doing it: peoples who did spent half their days on one thing and starved.
    pub fn shown(&mut self, who: u32, doing: usize, known: &Known, could_make: bool) {
        if let Some(i) = self.at(who).filter(|_| could_make) {
            self.people[i].treasure(doing, known, 1.0, 1.0);
        }
    }

    /// A stranger holds out what they use and lets them see how. Returns how much better it is than what they had, or 0.
    pub fn copies(&mut self, who: u32, doing: usize, known: Known) -> f32 {
        let Some(i) = self.at(who).filter(|_| self.works.contains_key(&known.work)) else { return 0.0 };
        let better = known.worth() - self.people[i].best(doing);
        if better > 0.02 {
            self.people[i].keep(doing, known);
        }
        better.clamp(0.0, 1.0)
    }

    /// The god made this. It belongs to nobody until somebody finds out what it is good for.
    pub fn given(&mut self, step: u64, thing: T) -> u32 {
        let number = self.next_work;
        self.next_work += 1;
        self.works.insert(
            number,
            Work {
                thing,
                doing: 0,
                maker: GOD,
                from: None,
                gave: [0.0; NEEDS],
                step,
                touched: GIVEN,
                with: None,
            },
        );
        number
    }

    /// A thing that outlasted the people who made it, and what it was for is forgotten with them. What it grew from is kept for the player.
    pub fn left_over(&mut self, step: u64, old: u32) -> Option<u32> {
        let thing = self.works.get(&old)?.thing.clone();
        let number = self.given(step, thing);
        let w = self.works.get_mut(&number)?;
        (w.maker, w.touched, w.from) = (LOST, FOUND, Some(old));
        Some(number)
    }

    /// The best somebody knows for each doing that does them any good: the work, the doing, and how much good. The best first.
    pub fn treasures(&self, who: u32) -> Vec<(u32, u8, f32)> {
        let Some(i) = self.at(who) else { return vec![] };
        let good = |k: &Known| k.gave.iter().sum::<f32>();
        let best = |(doing, row): (usize, &Vec<Known>)| {
            let k = row.iter().max_by(|a, b| good(a).total_cmp(&good(b)))?;
            (good(k) > 0.0).then(|| (k.work, doing as u8, good(k)))
        };
        let mut all: Vec<_> = self.people[i].known.iter().enumerate().filter_map(best).collect();
        all.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.1.cmp(&b.1)));
        all
    }

    /// The god's wish no longer weighs on somebody in this doing. What they like of their own stays.
    pub fn let_go(&mut self, who: u32, doing: usize) {
        if let Some(i) = self.at(who) {
            self.people[i].likes[doing].let_go();
            self.people[i].treasure[doing] = None;
        }
    }

    /// Somebody found what it does.
    pub fn found_use(&mut self, step: u64, who: u32, number: u32, doing: usize, gave: [f32; NEEDS]) {
        if let Some(w) = self.works.get_mut(&number) {
            if w.touched & FOUND != 0 {
                (w.maker, w.step) = (who, step);
            }
            (w.doing, w.gave) = (doing, gave);
        }
    }

    /// Somebody looks at a thing nobody explained, and asks their brain what it could be good for. Blank brains guess wildly.
    /// What they need and like comes to mind more easily. Nothing if they have tried everything that `may` be tried.
    pub fn wonder<B: Body<Thing = T>>(&mut self, who: u32, number: u32, may: impl Fn(usize) -> bool, body: &B) -> Option<Plan<T>> {
        let i = self.at(who)?;
        let thing = &self.works.get(&number)?.thing;
        let (looks, wants, doings) = (body.looks(thing), body.wants(who), body.doings());
        let person = &mut self.people[i];
        let mut senses = vec![0.0; body.senses() + 1];
        body.sense(&body.nothing(), thing, &mut senses[..body.senses()]);
        senses[body.senses()] = 1.0;
        let mut best: Option<(f32, usize)> = None;
        for doing in (0..doings).filter(|d| may(*d)) {
            if person.tried.contains(&(doing as u8, looks)) {
                continue;
            }
            let (gain, doubt) = person.brain.weigh(doing, &senses);
            let hope = (gain + doubt) / thought::UNIT + choose::why(person, &wants, doing).pull() + person.luck.unit() * WILD;
            if best.is_none_or(|b| hope > b.0) {
                best = Some((hope, doing));
            }
        }
        let (_, doing) = best?;
        person.tried.insert((doing as u8, looks));
        let known = Known {
            work: number,
            gave: [0.0; NEEDS],
            shown_by: None,
        };
        let why = choose::why(person, &wants, doing);
        // What they see in it goes along, so that trying it teaches them something.
        Some(Plan {
            senses,
            found: true,
            ..self.with(i, doing, why, known)
        })
    }

    /// Everything that makes these minds what they are, for the world's fingerprint.
    pub fn digest(&self, digest: &mut Digest) {
        digest.number(u64::from(self.next_work));
        for person in &self.people {
            person.digest(digest);
        }
        for (who, d) in &self.dreams {
            digest.number(u64::from(*who) << 16 | (d.doing as u64) << 8 | u64::from(d.left));
        }
        for (number, work) in &self.works {
            digest.number(u64::from(*number));
            digest.number(u64::from(work.from.unwrap_or(0)));
            work.gave.iter().for_each(|x| digest.real(*x));
        }
    }
}
