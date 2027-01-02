//! What somebody has understood, read from their brain and held against the world.
//!
//! Both are asked about the same changes: a hundred or so that this person could make where they live. The brain says what it expects of each and
//! the real doing says what it would give. Whatever makes the brain hope for more is a rule they live by, whether it is so or not. Looking changes
//! nothing, and draws no luck from the world.

use super::People;
use crate::{
    chance::Chance,
    craft::{change, outcome, sense, Thing},
    minds::{thought::UNIT, Known},
};

/// What a rule can be about, in the order the page names them.
pub const ABOUT: usize = 12;
/// How many changes are asked about.
const ASKED: usize = 220;
/// A rule needs this many changes on either side.
const ENOUGH: usize = 12;
/// A difference smaller than this many times its own spread says nothing.
const CLEAR: f32 = 2.5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rule {
    /// 0 to 7: what is put on is harder, heavier, lets more water through, grips more, is stronger when pulled, burns better, is better food,
    /// bends more. 8 it is put on at an end, 9 it is put on top, 10 something is taken away, 11 much is put on at once.
    pub about: usize,
    /// How much more the brain expects of such a change than of others, in units of good.
    pub thinks: f32,
    /// How much more it really gives, or 0 if that could be chance.
    pub is: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Insight {
    /// The clearest first.
    pub rules: Vec<Rule>,
    /// Shown two changes, how often they expect more of the better one: 0.5 is guessing. None if nothing they could do here matters.
    pub judges: Option<f32>,
    /// How many rules there are to find about what they have now, whether they found them or not.
    pub there: usize,
}

struct Asked {
    senses: Vec<f32>,
    thinks: f32,
    is: f32,
}

/// The value a rule is about, or nothing if the change does not fit the question.
fn about(senses: &[f32], rule: usize) -> Option<f32> {
    let (put, gone) = (senses[0] > 0.0, senses[1] > 0.0);
    match rule {
        0..=7 => (put && !gone).then(|| senses[8 + rule]),
        8 => (put && !gone).then(|| senses[4] + senses[5]),
        9 => (put && !gone).then(|| senses[6]),
        10 => Some(f32::from(u8::from(gone && !put))),
        _ => (put && !gone).then(|| senses[0]),
    }
}

fn spread(v: &[f32]) -> (f32, f32) {
    let many = v.len() as f32;
    let mean = v.iter().sum::<f32>() / many;
    (mean, v.iter().map(|x| (x - mean) * (x - mean)).sum::<f32>() / (many - 1.0).max(1.0) / many)
}

/// How much more the upper ones have than the lower ones, or 0 if that could be chance.
fn more(high: &[f32], low: &[f32]) -> f32 {
    let ((a, x), (b, y)) = (spread(high), spread(low));
    let (much, off) = (a - b, crate::maths::sqrt(x + y));
    if much.abs() > CLEAR * off && much.abs() > 0.01 {
        much
    } else {
        0.0
    }
}

/// A rule that is going round among a people.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Held {
    pub about: usize,
    /// How many of those asked expect more of such a change, and how many less.
    pub helps: u32,
    pub spoils: u32,
    /// The same for what it really gives to those who hold it.
    pub is_helps: u32,
    pub is_spoils: u32,
}

/// So many of a people are asked, the eldest first. Asking takes time.
const WISE: usize = 4;

impl People {
    /// What a people holds to be so about one doing, and how many were asked who know anything about it.
    pub fn science(&self, tribe: u8, doing: usize) -> (u32, Vec<Held>) {
        let mut all: Vec<_> = self.bodies.iter().filter(|b| b.tribe == tribe).map(|b| (b.born, b.id)).collect();
        all.sort_unstable();
        let known: Vec<Insight> = all.iter().filter_map(|b| self.insight(b.1, doing)).take(WISE).collect();
        let held = (0..ABOUT).map(|about| {
            let of = || known.iter().filter_map(move |i| i.rules.iter().find(|r| r.about == about));
            let many = |is: fn(&Rule) -> bool| of().filter(|r| is(r)).count() as u32;
            Held {
                about,
                helps: many(|r| r.thinks > 0.0),
                spoils: many(|r| r.thinks < 0.0),
                is_helps: many(|r| r.is > 0.0),
                is_spoils: many(|r| r.is < 0.0),
            }
        });
        (known.len() as u32, held.filter(|h| h.helps + h.spoils > 0).collect())
    }

    /// What they know about one doing. Nothing if they never had anything for it, or if it only shows its worth later.
    pub fn insight(&self, who: u32, doing: usize) -> Option<Insight> {
        let (body, mind) = (self.body(who)?, self.minds.person(who)?);
        if mind.later[doing] {
            return None;
        }
        let place = &self.tribes[body.tribe as usize].place;
        let mut luck = Chance::new(u64::from(who), "insight", doing as u64);
        let things: Vec<&Thing> = mind.known.iter().flatten().filter_map(|k| Some(&self.minds.works.get(&k.work)?.thing)).collect();
        let own: Vec<&Thing> = mind.known[doing].iter().filter_map(|k: &Known| Some(&self.minds.works.get(&k.work)?.thing)).collect();
        if own.is_empty() {
            return None;
        }
        let mut asked: Vec<Asked> = vec![];
        for n in 0..ASKED {
            let from = own[n % own.len()];
            let mut to = from.clone();
            change::change(&mut to, Some(things[luck.below(things.len())]), place, &mut luck);
            if to.cells() == 0 || crate::craft::looks(&to) == crate::craft::looks(from) {
                continue;
            }
            let mut senses = vec![0.0; sense::SENSES + 1];
            sense::sense(from, &to, &mut senses[..sense::SENSES]);
            let gives: f32 = outcome(&to, doing, 1.0).iter().sum::<f32>() - outcome(from, doing, 1.0).iter().sum::<f32>();
            asked.push(Asked {
                thinks: mind.brain.guess(doing, &senses) / UNIT,
                is: gives.clamp(-2.0, 2.0),
                senses,
            });
        }
        let mut rules: Vec<Rule> = (0..ABOUT).filter_map(|rule| Self::rule(&asked, rule)).collect();
        let there = rules.iter().filter(|r| r.is != 0.0).count();
        rules.retain(|r| r.thinks != 0.0);
        rules.sort_by(|a, b| b.thinks.abs().total_cmp(&a.thinks.abs()).then(a.about.cmp(&b.about)));
        let (mut right, mut all) = (0.0f32, 0.0f32);
        for (n, a) in asked.iter().enumerate() {
            for b in asked[..n].iter().filter(|b| (a.is - b.is).abs() > 0.05) {
                all += 1.0;
                right += f32::from(u8::from((a.is > b.is) == (a.thinks > b.thinks)));
            }
        }
        Some(Insight {
            rules,
            there,
            judges: (all >= 300.0).then(|| right / all),
        })
    }

    fn rule(asked: &[Asked], rule: usize) -> Option<Rule> {
        let mut fit: Vec<(f32, &Asked)> = asked.iter().filter_map(|a| Some((about(&a.senses, rule)?, a))).collect();
        fit.sort_by(|a, b| a.0.total_cmp(&b.0));
        let middle = fit.get(fit.len() / 2)?.0;
        // Yes or no where it is one; otherwise the upper half against the lower.
        let yes_no = rule >= 8 && rule != 11;
        let side = |up: bool| {
            fit.iter().filter(move |f| {
                if yes_no {
                    (f.0 > 0.5) == up
                } else if up {
                    f.0 > middle
                } else {
                    f.0 <= middle
                }
            })
        };
        if side(true).count() < ENOUGH || side(false).count() < ENOUGH {
            return None;
        }
        let of = |up: bool, what: fn(&Asked) -> f32| side(up).map(|f| what(f.1)).collect::<Vec<f32>>();
        let thinks = more(&of(true, |a| a.thinks), &of(false, |a| a.thinks));
        Some(Rule {
            about: rule,
            thinks,
            is: more(&of(true, |a| a.is), &of(false, |a| a.is)),
        })
    }
}
