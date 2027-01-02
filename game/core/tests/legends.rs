//! What a god did is told long after, and a child that never saw it thinks of the god as the stories do. Numbers in `legends.txt`.

use aimpire_core::{save, weather::DAY_STEPS, Deed, World};

const LANDS: u64 = 4;
/// The god is there for the first days, and by the last one nobody is left who saw it then: nobody gets so old.
const THERE: u64 = 20;
const DAYS: u64 = 150;

/// Kind or hard words once a day, and then nothing for a lifetime. Gives the trust of everybody born after the god had gone.
fn live(seed: u64, much: i32) -> (f32, usize) {
    let mut w = World::new(seed);
    for step in 1..=DAYS * DAY_STEPS {
        if step < THERE * DAY_STEPS && step % DAY_STEPS == 4000 {
            let who = w.people.bodies[(step / DAY_STEPS * 7) as usize % w.people.bodies.len()].id;
            w.act(Deed::Praise { who, much });
        }
        w.pass();
    }
    let young: Vec<f32> = w.people.bodies.iter().filter(|b| b.born > (THERE * DAY_STEPS) as i64).map(|b| b.trust).collect();
    (young.iter().sum::<f32>() / young.len().max(1) as f32, w.people.truths.len())
}

#[test]
fn whoever_never_saw_you_thinks_of_you_as_the_stories_do() {
    let lands: Vec<_> = std::thread::scope(|s| {
        let hands: Vec<_> = (0..LANDS).flat_map(|n| [800, -800].map(|much| s.spawn(move || live((n + 800) * 7919 + 1, much)))).collect();
        hands.into_iter().map(|h| h.join().expect("a land")).collect()
    });
    println!("trust of those born later, and deeds still told, after kindness and after hard words: {lands:?}");
    let mean = |from: usize| lands.iter().skip(from).step_by(2).map(|l| l.0).sum::<f32>() / LANDS as f32;
    assert!(mean(0) > 0.15 && mean(1) < -0.15, "nothing of it came down to them: {} and {}", mean(0), mean(1));
    assert!(lands.iter().filter(|l| l.1 > 0).count() * 4 >= lands.len() * 3, "the stories died out");
}

#[test]
fn stories_are_kept_and_a_land_nobody_touches_has_none() {
    let (mut a, mut b) = (World::new(77), World::new(77));
    b.people.tells = false;
    for _ in 0..12 * DAY_STEPS {
        a.pass();
        b.pass();
    }
    let all = |w: &World| w.people.bodies.iter().map(|b| (b.id, b.at, b.wants, b.trust)).collect::<Vec<_>>();
    assert!(all(&a) == all(&b) && a.people.truths.is_empty(), "stories without a god changed their lives");
    for n in 0..4 {
        let who = a.people.bodies[n].id;
        a.act(Deed::Heal { who });
        (0..DAY_STEPS).for_each(|_| a.pass());
    }
    assert!(
        !a.people.truths.is_empty() && a.people.bodies.iter().any(|b| b.stories.iter().any(|s| s.mouths > 0)),
        "nobody told it on"
    );
    let mut again = save::open(&save::save(&a)).expect("its own save opens");
    for _ in 0..DAY_STEPS + 60 {
        a.pass();
        again.pass();
    }
    assert_eq!(a.digest(), again.digest());
}
