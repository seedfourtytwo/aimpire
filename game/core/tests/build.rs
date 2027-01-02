//! Bodies differ, children take after their parents, and hunger and cold treat a big body and a small one differently.

use aimpire_core::{
    people::{body::PLUMP, Body},
    weather::DAY_STEPS,
    World,
};

/// Days somebody of this build lives without a meal in this cold, with water and warmth enough, and how cold they get in a tenth of a day.
fn fasts(build: f32, heat: f32) -> (f32, f32) {
    let mut b = Body::new(1, 0, 0, None, [0.0; 2]);
    b.build = build;
    b.fat = PLUMP * Body::frame(build).1;
    b.wants[2] = 0.0;
    b.wear(heat, 0.0, 24.0);
    let cold = b.wants[2];
    let mut seconds = 0.0;
    while b.strength > 0.0 && seconds < 240.0 * 100.0 {
        (b.wants[0], b.wants[2]) = (0.0, 0.0);
        b.wear(heat, 0.0, 1.0);
        seconds += 1.0;
    }
    (seconds / 240.0, cold)
}

#[test]
fn a_big_body_lasts_longer_and_a_small_one_needs_less() {
    let (small, usual, big) = (fasts(0.8, 2.0), fasts(1.0, 2.0), fasts(1.25, 2.0));
    println!("days without food and cold after a tenth of a day: small {small:?}, usual {usual:?}, big {big:?}");
    assert!(big.1 < usual.1 && usual.1 < small.1, "a small body cools faster");
    let [needs_small, _, needs_big] = [0.8, 1.0, 1.25].map(|b| Body::frame(b).0);
    assert!(needs_small < 0.7 && needs_big > 1.5);
    let lives_on_fat = |b: f32| Body::frame(b).1 / Body::frame(b).0;
    assert!(lives_on_fat(1.25) > 1.1 * lives_on_fat(1.0), "what a big body carries lasts longer");
    assert!(usual.0 > 5.0 && usual.0 < 30.0);
}

#[test]
fn children_take_after_their_parents() {
    let mut pairs = vec![];
    for seed in 600..606 {
        let mut w = World::new(seed);
        // Nobody of the usual build, so that it shows where a child has it from.
        w.people.bodies.iter_mut().enumerate().for_each(|(i, b)| b.build = if i % 2 == 0 { 0.8 } else { 1.2 });
        let mut known: std::collections::BTreeMap<u32, f32> = w.people.bodies.iter().map(|b| (b.id, b.build)).collect();
        for _ in 0..30 * DAY_STEPS {
            w.pass();
            for b in &w.people.bodies {
                if let (false, Some(p)) = (known.contains_key(&b.id), b.parent) {
                    pairs.extend(known.get(&p).map(|p| (*p, b.build)));
                }
            }
            known.extend(w.people.bodies.iter().map(|b| (b.id, b.build)));
        }
    }
    let mean = |v: Vec<f32>| v.iter().sum::<f32>() / v.len() as f32;
    let of = |small: bool| mean(pairs.iter().filter(|p| (p.0 < 1.0) == small).map(|p| p.1).collect());
    println!("{} children, of small parents {:.2}, of big ones {:.2}", pairs.len(), of(true), of(false));
    assert!(pairs.len() > 20 && pairs.iter().all(|p| (p.0 - p.1).abs() < 0.101));
    assert!(of(true) < 0.9 && of(false) > 1.1);
}
