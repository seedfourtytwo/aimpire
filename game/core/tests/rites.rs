//! Moves against a lack: nobody is told any, chance and what follows decide which a people keeps, and the god can answer.

use aimpire_core::{people::Goal, weather::DAY_STEPS, Deed, World};

/// Lets a land pass, and if `rain` answers every rite for water. Gives the world and how often it answered.
fn live(seed: u64, days: u64, rain: bool) -> (World, u32) {
    let (mut w, mut answers, mut last) = (World::new(seed), 0, 0);
    for step in 0..days * DAY_STEPS {
        w.pass();
        if !rain || step % 30 != 0 || step < last + 2000 {
            continue;
        }
        let begs = w.people.bodies.iter().find_map(|b| b.devout.hope.as_ref().filter(|h| h.lack == 0).map(|_| b.at));
        if let Some(at) = begs {
            (last, answers) = (step, answers + 1);
            w.act(Deed::Rain {
                at: [(at[0] * 1000.0) as i32, 0, (at[1] * 1000.0) as i32],
            });
        }
    }
    (w, answers)
}

#[test]
fn an_answer_makes_a_rite_last_and_lands_differ() {
    let lives: Vec<(f32, f32, Vec<[u8; 3]>)> = std::thread::scope(|s| {
        let all: Vec<_> = (1..=4)
            .map(|seed| {
                s.spawn(move || {
                    let faith = |w: &World| {
                        let all: Vec<f32> = w.people.bodies.iter().map(|b| b.devout.best(0).map_or(0.0, |r| r.faith)).collect();
                        all.iter().sum::<f32>() / all.len().max(1) as f32
                    };
                    let ((with, answers), (without, _)) = (live(seed, 12, true), live(seed, 12, false));
                    let god: u32 = with.people.tribes.iter().flat_map(|t| &t.customs).map(|c| c.god).sum();
                    assert!(answers > 0 && god > 0, "they take the god's rain for an answer");
                    let most = |w: &World| w.people.tribes.iter().filter_map(|t| t.customs.iter().max_by_key(|c| c.times).map(|c| c.moves)).collect();
                    (faith(&with), faith(&without), most(&with))
                })
            })
            .collect();
        all.into_iter().map(|h| h.join().expect("a land")).collect()
    });
    println!("{lives:?}");
    let sum = |of: fn(&(f32, f32, Vec<[u8; 3]>)) -> f32| lives.iter().map(of).sum::<f32>();
    assert!(sum(|l| l.0) > sum(|l| l.1) * 1.3, "who is answered believes more");
    let kinds: std::collections::BTreeSet<_> = lives.iter().flat_map(|l| &l.2).collect();
    assert!(kinds.len() >= 5, "every people has its own moves: {kinds:?}");
}

#[test]
fn they_make_them_together_and_then_go_on() {
    let (mut w, mut most, mut alone) = (World::new(2), 0, 0);
    for _ in 0..6 * DAY_STEPS {
        w.pass();
        let on = w.people.bodies.iter().filter(|b| matches!(b.goal, Goal::Rite { .. })).count();
        most = most.max(on);
        alone += usize::from(on == w.people.bodies.len());
    }
    assert!(most >= 3, "others join in: {most}");
    assert!(alone * 10 < 6 * DAY_STEPS as usize, "and life goes on");
}

#[test]
fn rain_in_the_middle_counts_and_praise_is_no_rain() {
    let (mut rained, mut praised) = (0, 0);
    for seed in 1..=3 {
        for kind in [false, true] {
            let mut w = World::new(seed);
            let begins = |w: &World| {
                w.people
                    .bodies
                    .iter()
                    .find(|b| matches!(b.goal, Goal::Rite { led: true, lack: 0, .. }))
                    .map(|b| (b.id, b.at, b.tribe as usize))
            };
            let found = (0..8 * DAY_STEPS).find_map(|_| {
                w.pass();
                begins(&w)
            });
            let Some((who, at, t)) = found else { continue };
            let at = [(at[0] * 1000.0) as i32, 0, (at[1] * 1000.0) as i32];
            (0..240).for_each(|_| w.pass());
            if !kind {
                w.act(Deed::Rain { at });
            }
            (0..1500).for_each(|_| w.pass());
            if kind {
                w.act(Deed::Praise { who, much: 900 });
            }
            (0..120).for_each(|_| w.pass());
            let sum = w.people.tribes[t].customs.iter().fold((0, 0), |s, c| (s.0 + c.god, s.1 + c.kind));
            if kind {
                assert_eq!(sum.0, 0, "praise is not told as rain");
                praised += sum.1;
            } else {
                rained += sum.0;
            }
        }
    }
    assert!(rained >= 2 && praised >= 1, "rained {rained}, praised {praised}");
}
