//! Do people come to believe things, true and false ones, do two peoples believe different things, and is the god read through it?
//! `lab beliefs 24 40` shows it for many lands.

use aimpire_core::{
    beasts::{Wild, MOMENT},
    deed::Deed,
    land::Land,
    part::{Part, Shared},
    people::{
        beliefs::{Belief, Cue},
        About, People,
    },
    weather::{Dials, DAY_STEPS},
};
use std::collections::BTreeSet;

fn live(seed: u64, days: u64, mut each: impl FnMut(u64, &mut People, &mut Land)) -> People {
    let mut land = Land::new(seed, Dials::default());
    let mut people = People::new(seed, &land);
    for step in (0..days * DAY_STEPS).step_by(people.every() as usize) {
        if step % DAY_STEPS == 0 {
            land.pass_day();
        }
        if step.is_multiple_of(MOMENT) {
            Wild.turn(&mut Shared { step, land: &mut land });
        }
        people.turn(&mut Shared { step, land: &mut land });
        each(step, &mut people, &mut land);
    }
    people
}

#[test]
fn people_believe_true_and_false_things_and_two_peoples_differ() {
    // On one land in four they share half of it or more, so a few lands are not enough. On average it is about a third.
    let lands: Vec<People> = std::thread::scope(|s| {
        let hands: Vec<_> = (1..=24).map(|seed| s.spawn(move || live(seed, 20, |_, _, _| {}))).collect();
        hands.into_iter().map(|h| h.join().expect("a land crashed")).collect()
    });
    let (mut right, mut not, mut told, mut all, mut shared, mut either) = (0, 0, 0, 0, 0, 0);
    for people in &lands {
        // A people may have split by now. Those who left count for themselves.
        let mut held = vec![BTreeSet::new(); people.tribes.len()];
        for p in &people.bodies {
            for b in p.beliefs.iter().filter(|b| b.how.abs() > 0.2) {
                assert!(b.how.abs() <= 1.0 && !b.god, "nobody has seen the god do anything");
                all += 1;
                told += usize::from(b.from.is_some());
                held[p.tribe as usize].insert((b.cue as u8, b.doing, b.how > 0.0));
                match people.tribes[p.tribe as usize].record.truth(b.cue, b.doing as usize) {
                    Some(t) if t.abs() > 0.05 && t * b.how > 0.0 => right += 1,
                    Some(_) => not += 1,
                    None => {}
                }
            }
        }
        shared += held[0].intersection(&held[1]).count();
        either += held[0].union(&held[1]).count();
    }
    println!("{all} beliefs, {told} heard from others, {right} right, {not} not; {shared} of {either} are found in both tribes of a land");
    assert!(all > 100 && told * 20 > all && right * 5 > all && not * 5 > all);
    assert!(shared * 2 < either);
}

/// The same bolt beside the same people. Those who are sure that the god hates what they do take it to be about that more often.
#[test]
fn an_act_of_the_god_is_read_through_what_they_believe() {
    // What is read on one land hangs together, so six lands are asked: on three the difference came out at anything from 15 to 25 points.
    let land = |sure: bool, seed: u64| {
        let (mut mine, mut all) = (0, 0);
        live(seed, 8, |step, people, land| {
            if step % 1200 != 600 || step < DAY_STEPS {
                return;
            }
            for b in &mut people.bodies {
                let Some(doing) = b.last.as_ref().map(|l| l.0.doing as u8) else { continue };
                b.beliefs.retain(|b| !b.god);
                if sure {
                    b.beliefs.push(Belief {
                        cue: Cue::Always,
                        doing,
                        god: true,
                        how: -1.0,
                        from: None,
                    });
                }
            }
            let Some([x, z]) = people.bodies.first().map(|b| b.at) else { return };
            // Near enough to see and too far to hurt.
            let at = [(x * 1000.0) as i32 + 6000, 0, (z * 1000.0) as i32];
            people.deed(&Deed::Bolt { at }, &mut Shared { step, land });
            for r in people.signs.last().map_or(&vec![], |s| &s.read) {
                all += 1;
                mine += usize::from(matches!(r.about, About::Own(_)));
            }
        });
        (mine, all)
    };
    let own = |sure: bool| {
        let all: Vec<(usize, usize)> = std::thread::scope(|s| {
            let hands: Vec<_> = (1..=6).map(|seed| s.spawn(move || land(sure, seed))).collect();
            hands.into_iter().map(|h| h.join().expect("a land")).collect()
        });
        let (mine, all) = all.iter().fold((0, 0), |sum, a| (sum.0 + a.0, sum.1 + a.1));
        (mine as f32 / all.max(1) as f32, all)
    };
    let ((plain, a), (sure, b)) = (own(false), own(true));
    println!("taken to be about their own doing: {:.0}% of {a} without a belief, {:.0}% of {b} with one", plain * 100.0, sure * 100.0);
    assert!(a > 50 && b > 50 && sure > plain + 0.15);
}

#[test]
fn praise_makes_a_belief_about_the_god_and_children_grow_up_with_it() {
    // One land can lose everybody to bad luck, so four are asked.
    let one = |seed| {
        live(seed, 24, |step, people, land| {
            if step % 300 == 0 {
                let climber = people.bodies.iter().find(|b| b.last.as_ref().is_some_and(|l| l.0.doing == 5 && step < l.0.step + 300)).map(|b| b.id);
                if let Some(who) = climber {
                    people.deed(&Deed::Praise { who, much: 900 }, &mut Shared { step, land });
                }
            }
        })
    };
    let all: Vec<_> = std::thread::scope(|s| {
        (2..6)
            .map(|seed| s.spawn(move || one(seed)))
            .collect::<Vec<_>>()
            .into_iter()
            .flat_map(|h| h.join().expect("a land").bodies)
            .collect()
    });
    let holds = |b: &&aimpire_core::people::Body| b.beliefs.iter().any(|b| b.god && b.doing == 5 && b.how > 0.1);
    let (old, young): (Vec<_>, Vec<_>) = all.iter().partition(|b| b.parent.is_none());
    println!("left {}", all.len());
    println!(
        "{} of {} old and {} of {} young believe the god likes climbing",
        old.iter().filter(|b| holds(b)).count(),
        old.len(),
        young.iter().filter(|b| holds(b)).count(),
        young.len()
    );
    assert!(old.iter().filter(|b| holds(b)).count() * 2 > old.len() && young.iter().any(|b| holds(&b)));
}
