//! Birth, growing up, and death.

use super::{body::far, ground::cell, hands::Hands, Body, People, SECONDS, TURN};
use crate::{land::Land, weather::DAY_STEPS, STEPS_PER_SECOND};
use serde::{Deserialize, Serialize};

/// Days until a child walks by itself, until it can have children, and until it grows old.
pub const WALKS: i64 = 4;
pub const GROWN: i64 = 10;
pub const OLD: i64 = 105;
/// From then on, each day brings so much more chance to die: half of them see a little more than one whole year.
const FADES: f32 = 0.004;
/// The most people a land can have, whatever people they belong to. Every mind costs time, and a phone has to keep up.
pub const MOST: usize = 40;
/// And on the small shore across the sea.
const BEYOND: usize = 12;
/// Where so many times as many live as in the other peoples on average, nobody has children.
const CROWDED: f32 = 2.5;
/// Crowding counts from this share of `MOST` on, and in full when the land is full. On a land with few people there is room for everybody.
const ROOMY: f32 = 0.6;
/// How many degrees colder it feels to stand in deep water.
const CHILLS: f32 = 10.0;
/// A strong grown-up has a child about once in this many days, if nothing is lacking and it has this much fat. Lean ones have fewer, but
/// never less than `LEAST` of that, so that the last few of a people are not lost. So whoever lives well becomes many.
const BETWEEN: f32 = 14.0;
const WELL_FED: f32 = 1.5;
const LEAST: f32 = 0.15;
/// How small and how big people can be, how far the first ones are from the usual build at most, and a child from its parent.
const BUILDS: [f32; 2] = [0.7, 1.35];
pub(super) const DIFFER: f32 = 0.2;
const CHANGES: f32 = 0.1;
/// How many tales are kept: years of them, because the chronicle says who was first.
const TOLD: usize = 6000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum How {
    Thirst,
    Hunger,
    Cold,
    Age,
    /// Hit by a stone or by lightning.
    Struck,
    Fell,
    /// By the teeth, hooves or horns of an animal.
    Mauled,
    /// In a scuffle with people of another tribe.
    Fought,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum What {
    Born {
        who: u32,
        parent: u32,
    },
    Died {
        who: u32,
        how: How,
        /// The god's hand was behind it.
        god: bool,
    },
    /// Nobody in the tribe ever got this much from this doing.
    Better {
        who: u32,
        doing: u8,
        work: u32,
    },
    /// They did something in sight of strangers, for the first time in days.
    Met {
        other: u8,
    },
    /// Too many went without water (0) or food (1), and they moved their home.
    Moved {
        lack: u8,
    },
    /// The last one of a tribe is gone.
    Gone,
    /// A fire burns at a home where none was, rubbed from wood or brought from elsewhere. And the last one there went out.
    Lit {
        who: u32,
        rubbed: bool,
    },
    Dark,
    /// An animal fell to somebody's blow. `kind` is its place in `beasts::KINDS`.
    Caught {
        who: u32,
        kind: u8,
    },
    /// This people is new: so many left another, after days of keeping apart. `who` is the eldest of them.
    Left {
        from: u8,
        who: u32,
        many: u8,
    },
    /// Somebody took a piece of a star that fell, and so many are left there.
    Fetched {
        who: u32,
        left: u8,
    },
    /// Somebody did something to people of another tribe, as listed in `strangers.rs`, for the first time in days.
    Dealt {
        who: u32,
        other: u8,
        deed: u8,
        /// Food was really taken, or they really ran. Always so for the peaceful deeds.
        won: bool,
        /// It was a piece of a star and no food.
        star: bool,
    },
    /// From now on a people goes by what this one says and does.
    Voice {
        who: u32,
    },
    /// Most of a people now say what another people said first.
    Loan {
        other: u8,
        doing: u8,
        sound: crate::minds::tongue::Sound,
    },
    /// By now two peoples are friends (1), enemies (-1) or neither again (0).
    Mood {
        other: u8,
        was: i8,
        now: i8,
    },
    /// For the first time somebody here ate what was put by, and who had left it there.
    Kept {
        who: u32,
        maker: u32,
    },
    /// Half of this people makes the same moves against a lack, and believes in them. `who` began it.
    Custom {
        who: u32,
        lack: u8,
        moves: [u8; 3],
    },
    /// Half of this people now holds to a spot and what `who` once did there, and `name` is their word for it. They may have it from others.
    Creed {
        who: u32,
        name: crate::minds::tongue::Sound,
        from: Option<u8>,
    },
    /// What they held to is given up, and whether the god had done harm there just before.
    Lapsed {
        name: crate::minds::tongue::Sound,
        god: bool,
    },
    /// This people now counts on the god: when this goes on, that comes, as `guess.rs` lists them. `who` is the surest of it. And no longer so.
    Reckons {
        who: u32,
        cue: u8,
        kind: u8,
    },
    Doubts {
        cue: u8,
        kind: u8,
    },
    /// Half of this people tells of something the god did that nobody alive has seen: what it was, to whom, and on which day.
    Legend {
        act: super::Act,
        on: Option<u32>,
        day: u32,
    },
    /// New peoples woke up on a land that was empty, this one among them.
    Woke,
    /// The sun went dark, and this is what they say it was about: `many` of the `of` grown ones. `who` said it first.
    Omen {
        who: u32,
        cause: super::omens::Cause,
        good: bool,
        many: u8,
        of: u8,
    },
    /// Half of this people now has the same name for something that had no word.
    Named {
        topic: super::names::Topic,
        name: crate::minds::coin::Name,
    },
    /// The wind carried somebody out to sea on a thing that floats.
    Adrift {
        who: u32,
    },
    /// Somebody of another people came to a shore from which no way leads home, and stays.
    Ashore {
        who: u32,
        from: u8,
        /// They make a home of their own, and did not join anybody.
        first: bool,
        /// It is the shore across the sea, and not the home land.
        beyond: bool,
        /// Another people than the one they belong to now lives on that shore.
        others: bool,
        /// Somebody had lived there before.
        before: bool,
        /// They belong again to the people they once left that way.
        back: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tale {
    pub step: u64,
    pub tribe: u8,
    pub what: What,
}

/// How often in a day somebody who ate fruit leaves seeds, and what share of what grows there comes from them.
const DROPS: f32 = 4.0;
const TAKES: f32 = 0.05;

impl People {
    /// Whoever ate fruit leaves the seeds wherever they are, for a day. Nobody means to.
    pub(super) fn sow(&mut self, land: &mut Land) {
        let second = STEPS_PER_SECOND as f32 / DAY_STEPS as f32;
        for body in self.bodies.iter_mut().filter(|b| b.seeds > 0.0) {
            body.seeds -= second;
            if self.luck.unit() < DROPS * second {
                land.island.sow(super::ground::cell(body.at), TAKES);
            }
        }
    }

    pub(super) fn tell(&mut self, step: u64, tribe: u8, what: What) {
        self.tales.push(Tale { step, tribe, what });
        if self.tales.len() > TOLD {
            self.tales.remove(0);
        }
    }

    /// A small child is carried and fed by whoever raises it, and sees everything they do. True if this one is.
    pub(super) fn carried(&mut self, i: usize, step: u64) -> bool {
        let child = &self.bodies[i];
        if !Self::is_carried(child, step) {
            return false;
        }
        let holder = child.parent.and_then(|p| self.bodies.iter().find(|b| b.id == p)).map(|b| (b.id, b.at, b.wants));
        // If the parent died, the nearest of the tribe takes it.
        let holder = holder.or_else(|| {
            let others = self.bodies.iter().filter(|b| b.tribe == child.tribe && b.days(step) >= GROWN);
            others.min_by(|a, b| far(a.at, child.at).total_cmp(&far(b.at, child.at))).map(|b| (b.id, b.at, b.wants))
        });
        let Some((id, at, wants)) = holder else { return false };
        let child = &mut self.bodies[i];
        (child.parent, child.at, child.wants) = (Some(id), at, wants);
        true
    }

    /// How easily a people has children, 0 to 1. A home where many live is crowded, measured by the other peoples of the land. Without
    /// this the land fills up with whoever was a little luckier, and the others can never grow again.
    /// Only those on the same side of the sea count, and across it there is room for fewer.
    fn room(&self, tribe: u8, land: &Land) -> f32 {
        let (home, far_side) = (cell(self.tribes[tribe as usize].home), |t: usize| land.island.beyond(cell(self.tribes[t].home)));
        let (own_side, most) = (far_side(tribe as usize), if land.island.beyond(home) { BEYOND } else { MOST });
        let near = |t: usize| far_side(t) == own_side;
        // Those washed up beyond the sea leave room at home, so there is also a limit to both together.
        if self.bodies.len() >= MOST + BEYOND || self.bodies.iter().filter(|b| near(b.tribe as usize)).count() >= most {
            return 0.0;
        }
        let size = |t: u8| self.bodies.iter().filter(|b| b.tribe == t).count();
        let peoples = (0..self.tribes.len()).filter(|t| size(*t as u8) > 0 && near(*t)).count();
        if peoples < 2 {
            return 1.0;
        }
        let all = self.bodies.iter().filter(|b| near(b.tribe as usize)).count() as f32;
        let usual = all / peoples as f32;
        let full = ((all / most as f32 - ROOMY) / (1.0 - ROOMY)).clamp(0.0, 1.0);
        let crowd = ((size(tribe) as f32 - (CROWDED - 1.0) * usual) / usual).clamp(0.0, 1.0);
        1.0 - crowd * full
    }

    /// Bodies wear, the weak and the old die, and the strong have children.
    pub(super) fn age(&mut self, step: u64, land: &mut Land) {
        let heat = land.heat();
        let turns_a_day = (DAY_STEPS / TURN) as f32;
        let mut gone: Vec<(u32, How, bool)> = vec![];
        let mut parents: Vec<usize> = vec![];
        for (i, b) in self.bodies.iter_mut().enumerate() {
            let struck = b.strength <= 0.0; // by a blow or a fall, just now
            let chill = if b.swims || land.island.pool[super::ground::cell(b.at)] > super::ground::WADES {
                CHILLS
            } else {
                0.0
            };
            b.wear(
                heat - chill + land.fires.warmth(b.at[0], b.at[1]),
                land.marks.lee(b.at),
                if matches!(b.goal, super::Goal::Adrift { .. }) { SECONDS * super::adrift::IDLES } else { SECONDS },
            );
            let days = b.days(step);
            if b.strength <= 0.0 {
                let worst = (0..3).fold(0, |w, n| if b.wants[n] > b.wants[w] { n } else { w });
                let (how, god) = b.harmed.filter(|_| struck || b.wants[worst] < 0.97).unwrap_or(([How::Thirst, How::Hunger, How::Cold][worst], false));
                gone.push((b.id, how, god));
            } else if days > OLD && self.luck.unit() < (days - OLD) as f32 * FADES / turns_a_day {
                gone.push((b.id, How::Age, false));
            } else if (GROWN..OLD).contains(&days) && b.strength > 0.9 && self.luck.unit() < (b.fat / WELL_FED).clamp(LEAST, 1.0) / (BETWEEN * turns_a_day) {
                parents.push(i);
            }
        }
        for i in parents {
            let (parent, tribe, at) = (self.bodies[i].id, self.bodies[i].tribe, self.bodies[i].at);
            let room = self.room(tribe, land);
            if room < 1.0 && self.luck.unit() > room {
                continue;
            }
            let hands = Hands {
                bodies: &mut self.bodies,
                tribes: &self.tribes,
                gives: 0.0,
                stands: false,
                skill: 0.0,
            };
            let who = self.minds.birth(step, Some(parent), &hands);
            let build = (self.bodies[i].build + self.luck.between(-CHANGES, CHANGES)).clamp(BUILDS[0], BUILDS[1]);
            self.bodies.push(Body::new(who, tribe, step as i64, Some(parent), at));
            self.bodies.last_mut().expect("just born").build = build;
            self.hand_down(parent, self.bodies.len() - 1);
            self.raise(parent, self.bodies.len() - 1);
            self.brought_up(parent, self.bodies.len() - 1);
            self.told_of_god(parent, self.bodies.len() - 1);
            self.cradle(parent, self.bodies.len() - 1);
            self.taught_names(parent, self.bodies.len() - 1);
            self.tell(step, tribe, What::Born { who, parent });
        }
        for (who, how, god) in gone {
            let Some(i) = self.bodies.iter().position(|b| b.id == who) else { continue };
            self.lets_fall(i, land);
            let tribe = self.bodies.remove(i).tribe;
            if !self.bodies.iter().any(|b| b.tribe == tribe) {
                self.bequeaths(tribe, who);
            }
            self.minds.death(who);
            self.tell(step, tribe, What::Died { who, how, god });
            if !self.bodies.iter().any(|b| b.tribe == tribe) {
                self.leaves_behind(tribe, land);
                self.tell(step, tribe, What::Gone);
            }
        }
    }

    /// Is this one still so small that somebody carries it? The first people never were.
    pub fn is_carried(b: &Body, step: u64) -> bool {
        b.parent.is_some() && b.days(step) < WALKS
    }
}
