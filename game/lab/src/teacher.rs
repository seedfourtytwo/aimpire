//! Gods who teach one skill, for the experiments that ask whether teaching works. Each only does what a player can do on the page.

use aimpire_core::{people::Body, weather::DAY_STEPS, Deed, World};

/// From this much a thing counts as good at what it is for.
pub const GOOD: f32 = 0.8;
/// Which of water, food and warmth each doing is for.
pub const NEED: [usize; 11] = [0, 2, 1, 1, 1, 1, 1, 1, 2, 2, 1];
pub const NAMES: [&str; 11] = [
    "carry water",
    "lie under",
    "fish from it",
    "swing",
    "dig",
    "climb",
    "sweep the shallows",
    "eat it",
    "burn",
    "wear",
    "keep food",
];

#[derive(Clone, Copy, PartialEq)]
pub enum God {
    Nothing,
    /// Four times a day in each people: whoever just did it best.
    Praises,
    /// At most once in `every` days on the whole land, from day `from` on: whoever just did it well in the people where fewest can, until
    /// four in five can.
    PraisesOnce {
        from: u64,
        every: u64,
    },
    /// Every ten days in each people: what its best just made, on a stone by its own home.
    Carves,
    /// Every five days, for each people where less than half can: what the best on the land just made, on a stone by that people's home.
    Brings,
}

pub const GODS: [(God, &str); 5] = [
    (God::Nothing, "no god"),
    (God::Praises, "praise, four times a day each"),
    (God::PraisesOnce { from: 0, every: 1 }, "praise, once a day"),
    (God::Carves, "carved at home"),
    (God::Brings, "brought from others"),
];

/// What somebody got from it just now, if that was what they just did.
fn gave(b: &Body, skill: &[usize]) -> f32 {
    b.last.as_ref().filter(|l| skill.contains(&l.0.doing)).map_or(0.0, |l| l.0.gave[NEED[l.0.doing]])
}

/// The share of a people that can do it well, 0 to 1.
pub fn can(w: &World, tribe: usize, skill: &[usize]) -> f32 {
    let own = w.people.bodies.iter().filter(|b| b.tribe as usize == tribe).filter_map(|b| w.people.minds.person(b.id));
    let good = |p: &aimpire_core::minds::person::Person| skill.iter().any(|d| p.known[*d].first().is_some_and(|k| k.gave[NEED[*d]] >= GOOD));
    let (all, can) = own.fold((0, 0), |(n, g), p| (n + 1, g + usize::from(good(p))));
    can as f32 / all.max(1) as f32
}

fn best<'a>(all: impl Iterator<Item = &'a Body>, skill: &[usize], least: f32) -> Option<u32> {
    let all = all.map(|b| (gave(b, skill), b.id)).filter(|b| b.0 >= least);
    all.max_by(|a, b| a.0.total_cmp(&b.0)).map(|b| b.1)
}

/// To be called before every step.
pub fn act(w: &mut World, god: God, skill: &[usize]) {
    if god == God::Nothing || w.step % (DAY_STEPS / 4) != DAY_STEPS / 8 {
        return;
    }
    let day = w.step / DAY_STEPS;
    let peoples = w.people.tribes.len();
    match god {
        God::Nothing => {}
        God::Praises => {
            for t in 0..peoples {
                if let Some(who) = best(w.people.bodies.iter().filter(|b| b.tribe as usize == t), skill, 0.3) {
                    w.act(Deed::Praise { who, much: 800 });
                }
            }
        }
        God::PraisesOnce { from, every } => {
            if day < from || w.deeds.last().is_some_and(|d| d.step / DAY_STEPS + every > day) {
                return;
            }
            let just = w.people.bodies.iter().filter(|b| gave(b, skill) >= GOOD);
            let just = just.map(|b| (can(w, b.tribe as usize, skill), gave(b, skill), b.id)).filter(|j| j.0 < 0.8);
            if let Some((_, _, who)) = just.min_by(|a, b| a.0.total_cmp(&b.0).then(b.1.total_cmp(&a.1))) {
                w.act(Deed::Praise { who, much: 800 });
            }
        }
        God::Carves => {
            for t in 0..peoples {
                if !day.is_multiple_of(10) && w.land.meet.carved.iter().any(|c| c.stone == t as u32) {
                    continue;
                }
                if let Some(who) = best(w.people.bodies.iter().filter(|b| b.tribe as usize == t), skill, 0.3) {
                    w.act(Deed::Carve { stone: t as u32, who });
                }
            }
        }
        God::Brings => {
            let Some(who) = best(w.people.bodies.iter(), skill, GOOD) else { return };
            for t in (0..peoples).filter(|t| day % 5 == *t as u64) {
                if can(w, t, skill) >= 0.5 {
                    continue;
                }
                let (stone, home) = (w.things.all.len() as u32, w.people.tribes[t].home);
                let x = home[0] + 3.0;
                w.act(Deed::Stone {
                    at: [x, w.land.height(x, home[1]) + 1.3, home[1]].map(|v| (v * 1000.0) as i32),
                });
                w.act(Deed::Carve { stone, who });
            }
        }
    }
}
