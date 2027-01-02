//! What two peoples become to each other has to come from what they live through, and the god can sway it.

use aimpire_core::{
    people::{
        strangers::{DRIVES, GRABS, HANDS, LETS},
        Goal, What,
    },
    weather::DAY_STEPS,
    Deed, World,
};

/// Everybody lives close together, so that peoples meet often. The god praises or scolds whoever just did something to a stranger.
fn feel(seed: u64, days: u64, god: impl Fn(usize) -> i32) -> f32 {
    let mut w = World::new(seed);
    for step in 0..days * DAY_STEPS {
        w.pass();
        if step % 300 == 0 {
            let fresh = w.people.bodies.iter().filter_map(|b| Some((b.id, w.people.dealt_just_now(w.step, b.id)?)));
            let act = fresh.filter(|(_, d)| d.step + 300 > w.step).map(|(who, d)| (who, god(d.deed as usize))).find(|a| a.1 != 0);
            if let Some((who, much)) = act {
                w.act(Deed::Praise { who, much });
            }
        }
    }
    let many = w.people.tribes.len() as u8;
    let both = (0..many).flat_map(|a| (0..many).map(move |b| (a, b))).filter(|(a, b)| a != b);
    let all: Vec<f32> = both.filter_map(|(a, b)| w.people.stands(a, b)).collect();
    all.iter().sum::<f32>() / all.len().max(1) as f32
}

#[test]
fn a_god_who_praises_gifts_makes_friends_and_one_who_praises_fights_makes_enemies() {
    let kind = |d: usize| {
        if d == HANDS {
            900
        } else if d == GRABS || d == DRIVES {
            -900
        } else {
            0
        }
    };
    let all: Vec<(f32, f32)> = std::thread::scope(|s| {
        let work: Vec<_> = (1..=6).map(|seed| s.spawn(move || (feel(seed, 30, kind), feel(seed, 30, |d| -kind(d))))).collect();
        work.into_iter().map(|w| w.join().expect("a land")).collect()
    });
    println!("how peoples feel about each other, under a kind and under a cruel god: {all:.2?}");
    let (kind, cruel) = (all.iter().map(|a| a.0).sum::<f32>() / 6.0, all.iter().map(|a| a.1).sum::<f32>() / 6.0);
    assert!(kind > cruel + 0.4, "{kind} against {cruel}");
}

#[test]
fn nobody_starts_out_as_friend_or_enemy_and_letting_be_is_no_deed_to_praise() {
    let w = World::new(3);
    assert!(w.people.bodies.iter().all(|b| b.toward.iter().all(|t| !t.knows && t.warm == 0.0 && t.worth == [0.0; 5])));
    assert_eq!(w.people.stands(0, 1), None);
    assert!(w.people.bodies.iter().all(|b| b.dealt.is_none_or(|d| d.deed as usize != LETS)));
}

#[test]
fn who_tries_to_drive_others_off_and_fails_runs_and_is_not_told_as_the_one_who_did_it() {
    let (mut lost, mut all) = (0, 0);
    for seed in 1..=9 {
        let mut w = World::new(seed);
        for _ in 0..20 * DAY_STEPS {
            w.pass();
            for b in w.people.bodies.iter().filter(|b| b.strength > 0.0) {
                let Some(d) = b.dealt.filter(|d| d.step + 1 == w.step && d.deed as usize == DRIVES) else {
                    continue;
                };
                all += 1;
                if !d.won {
                    lost += 1;
                    assert!(matches!(b.goal, Goal::Flee { .. }), "land {seed}, {} did not run", b.id);
                }
            }
        }
        // Nobody shows or gives in vain.
        let tales = w
            .people
            .tales
            .iter()
            .filter_map(|t| if let What::Dealt { deed, won, .. } = t.what { Some((deed as usize, won)) } else { None });
        assert!(tales.into_iter().all(|(deed, won)| won || deed == GRABS || deed == DRIVES));
    }
    println!("{lost} of {all} who drove others off got the worst of it");
    assert!(lost > 5 && lost < all);
}
