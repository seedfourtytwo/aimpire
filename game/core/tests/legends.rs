//! What a god did is told long after, and a child that never saw it thinks of the god as the stories do. Numbers in `legends.txt`.

use aimpire_core::{
    people::legends::{Doer, Hero},
    save,
    weather::DAY_STEPS,
    Deed, World,
};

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

/// A god who heals, praises and scolds, and every evening a look at all stories there are.
#[test]
fn stories_go_wrong_but_not_absurd_and_whoever_saw_it_is_known() {
    let mut w = World::new(5);
    let (mut forgot, mut steps) = (0, 0);
    for day in 0..40u64 {
        let b = &w.people.bodies[(day * 5) as usize % w.people.bodies.len()];
        let who = b.id;
        w.act(match day % 3 {
            0 => Deed::Heal { who },
            1 => Deed::Praise { who, much: 800 },
            _ => Deed::Praise { who, much: -800 },
        });
        let before: Vec<(u32, u32, u16)> = held(&w);
        (0..DAY_STEPS).for_each(|_| w.pass());
        for t in w.people.truths.iter() {
            // Whoever it was done to saw it, whether they still tell it or not.
            if let Some(one) = t.on.and_then(|o| w.people.body(o)) {
                assert!(w.people.saw(t) > 0 && t.saw.contains(&one.id), "{t:?}");
                forgot += u32::from(!one.stories.iter().any(|s| s.of == t.id));
            }
            for s in w.people.bodies.iter().flat_map(|b| &b.stories).filter(|s| s.of == t.id) {
                match (s.doer, s.hero) {
                    (Doer::Somebody(a), Hero::Somebody(b)) => assert_ne!(a, b),
                    (Doer::Strangers(a), Hero::People(b)) => assert_ne!(a, b),
                    _ => {}
                }
            }
        }
        // In one evening a story goes through one more mouth than it had come through in the morning, never through two.
        for (who, of, mouths) in held(&w) {
            let most = before.iter().filter(|h| h.1 == of).map(|h| h.2).max();
            if let Some(most) = most {
                assert!(mouths <= most + 1, "{who} has {of} through {mouths} mouths, {most} before");
                steps += 1;
            }
        }
    }
    println!("those it was done to who no longer tell it, day by day: {forgot}; stories looked at: {steps}");
    assert!(forgot > 0 && steps > 500);
}

fn held(w: &World) -> Vec<(u32, u32, u16)> {
    w.people.bodies.iter().flat_map(|b| b.stories.iter().map(|s| (b.id, s.of, s.mouths))).collect()
}
