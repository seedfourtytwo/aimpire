//! Do lands rise differently from the sea, can a people begin on each, and do seldom things happen, but not everywhere?

use aimpire_core::{
    beasts::cell,
    digest::Digest,
    land::Land,
    people::ground::middle,
    weather::{island::around, seldom::CARRIES, watch::EVENTS, Dials, Event, YEAR},
};

fn wild(seed: u64) -> Land {
    Land::wild(seed, Dials::default())
}

#[test]
fn lands_differ_and_the_same_seed_gives_the_same_land() {
    let lands: Vec<Land> = (1..25).map(|k| wild(k * 7919)).collect();
    let spread = |of: &dyn Fn(&Land) -> f32| {
        let v: Vec<f32> = lands.iter().map(of).collect();
        v.iter().copied().fold(f32::MIN, f32::max) - v.iter().copied().fold(f32::MAX, f32::min)
    };
    let size = |l: &Land| (0..l.heights.len()).filter(|i| l.island.is_land(*i)).count() as f32;
    let (warm, rain, sizes) = (spread(&|l| l.island.dials.warmth), spread(&|l| l.island.dials.rain), spread(&size));
    println!("warmth {warm:.1} degrees apart, rain {rain:.2}, size {sizes} cells");
    assert!(warm > 5.0 && rain > 0.6 && sizes > 200.0);
    let print = |l: &Land| {
        let mut d = Digest::new();
        l.digest(&mut d);
        d.end()
    };
    assert_eq!(print(&wild(7919)), print(&lands[0]));
}

#[test]
fn seldom_things_happen_on_some_lands_and_not_on_all() {
    let lands = 32;
    let mut on = [0; EVENTS];
    for k in 0..lands {
        let mut l = wild(k * 7919 + 5);
        let from = l.island.day;
        (0..3 * YEAR).for_each(|_| l.pass_day());
        (0..EVENTS).for_each(|e| on[e] += u64::from(l.island.news.iter().any(|n| n.day > from && n.what as usize == e)));
    }
    println!("of {lands} lands in three years: {on:?}");
    for e in [Event::Blight, Event::SeaIce] {
        let n = on[e as usize];
        assert!(n > 0 && n < lands * 3 / 4, "{e:?} on {n}");
    }
    assert!(on[Event::Veil as usize] < lands / 2);
}

#[test]
fn a_sickness_runs_through_a_thick_wood_and_then_passes() {
    let mut worst = 1.0f32;
    for seed in 1..7 {
        let mut l = Land::new(seed, Dials::default());
        (0..30).for_each(|_| l.pass_day());
        let thick = |l: &Land, i: usize| l.island.plant[i] > 0.5;
        let Some(at) = (0..l.heights.len()).filter(|i| thick(&l, *i)).max_by_key(|i| around(*i).filter(|n| thick(&l, n.0)).count()) else {
            continue;
        };
        let before = l.island.plant[at];
        l.island.ill[at] = 1.0;
        (0..22).for_each(|_| l.pass_day());
        worst = worst.min(l.island.plant[at] / before);
        (0..3 * YEAR).for_each(|_| l.pass_day());
        assert!(l.island.ill.iter().filter(|v| **v > 0.0).count() < 200, "it never ends on land {seed}");
    }
    println!("the worst stand kept {:.0}% of its leaves", worst * 100.0);
    assert!(worst < 0.6);
}

#[test]
fn a_frozen_sea_carries_and_an_open_one_does_not() {
    let mut l = wild(3);
    let sea = (0..l.heights.len()).find(|i| !l.island.is_land(*i) && l.height(middle(*i)[0], middle(*i)[1]) < -0.5).expect("the sea");
    let [x, z] = middle(sea);
    assert_eq!(cell(x, z), sea);
    assert!(l.footing(x, z) < 0.0 && !l.island.carries(sea));
    l.island.ice[sea] = CARRIES * 1.5;
    assert!(l.footing(x, z) == 0.0 && l.island.carries(sea));
}
