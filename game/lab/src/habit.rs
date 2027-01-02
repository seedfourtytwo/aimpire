//! Killing with kindness: a god keeps praising one way to get food. Does that starve people, and do they come to like it less when they go hungry?

use crate::{
    taught::{lands, mean},
    teacher::{act, God, NAMES},
};
use aimpire_core::{
    people::{How, What},
    weather::DAY_STEPS,
    World,
};

/// On the last day: alive, and of each hundred who ever lived how many died of want; on average over the year how much they like the doing, how much
/// of their time goes there, and the same among the hungry.
const ROWS: [&str; 6] = ["alive", "starved of 100", "peoples left", "liking", "% of time", "% of time, hungry"];

fn live(seed: u64, days: u64, god: God, skill: &[usize]) -> [f32; 6] {
    let mut w = World::new(seed);
    let (mut likes, mut all, mut did, mut hungry) = (0.0, 0.0f32, [0.0f32; 2], [0.0f32; 2]);
    for _ in 0..days * DAY_STEPS {
        act(&mut w, god, skill);
        let now = w.step;
        w.pass();
        for b in &w.people.bodies {
            let Some(last) = b.last.as_ref().filter(|l| l.0.step == now) else { continue };
            let on = f32::from(u8::from(skill.contains(&last.0.doing)));
            (did[0], did[1]) = (did[0] + on, did[1] + 1.0);
            if b.wants[1] > 0.8 {
                (hungry[0], hungry[1]) = (hungry[0] + on, hungry[1] + 1.0);
            }
        }
        if w.step.is_multiple_of(DAY_STEPS) {
            for p in &w.people.minds.people {
                likes += skill.iter().map(|d| p.likes[*d].much).sum::<f32>() / skill.len() as f32;
                all += 1.0;
            }
        }
    }
    let want = |t: &&aimpire_core::people::Tale| {
        matches!(
            t.what,
            What::Died {
                how: How::Thirst | How::Hunger | How::Cold,
                god: false,
                ..
            }
        )
    };
    let dead = w.people.tales.iter().filter(|t| matches!(t.what, What::Died { .. })).count() as f32;
    let there = w.people.bodies.len() as f32;
    [
        there,
        100.0 * w.people.tales.iter().filter(want).count() as f32 / (dead + there).max(1.0),
        (0..w.people.tribes.len()).filter(|t| w.people.bodies.iter().any(|b| b.tribe as usize == *t)).count() as f32,
        likes / all.max(1.0),
        100.0 * did[0] / did[1].max(1.0),
        100.0 * hungry[0] / hungry[1].max(1.0),
    ]
}

pub fn run(many: u64, days: u64, skill: usize) {
    println!("{many} lands, {days} days, {}", NAMES[skill]);
    for (god, name) in [(God::Nothing, "no god"), (God::Praises, "praised four times a day")] {
        let all = lands(many, 900, |seed| live(seed, days, god, &[skill]));
        let row: Vec<String> = ROWS
            .iter()
            .enumerate()
            .map(|(n, r)| {
                let (m, off) = mean(&all.iter().map(|a| a[n]).collect::<Vec<_>>());
                format!("{r} {m:.1} +- {off:.1}")
            })
            .collect();
        println!("{name:26}{}", row.join(", "));
    }
}
