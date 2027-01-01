//! What people leave on the land: trails that feet wear and that grow over again, and heaps of what they ate that outlast them.

use aimpire_core::{
    marks::{metre, METRES},
    people::body::far,
    weather::DAY_STEPS,
    World,
};

fn days(w: &mut World, n: u64) {
    (0..n * DAY_STEPS).for_each(|_| {
        w.pass();
    });
}

/// Square metres worn to bare earth this far or further from every home.
fn trail(w: &World, from: f32) -> usize {
    let at = |i: usize| [i % METRES, i / METRES].map(|v| v as f32 + 0.5 - METRES as f32 / 2.0);
    let away = |i: &usize| w.people.tribes.iter().all(|t| far(t.home, at(*i)) > from);
    (0..METRES * METRES).filter(|i| w.land.marks.worn[*i] > 0.4).filter(away).count()
}

#[test]
fn trails_and_heaps_grow_while_people_live_and_outlast_them() {
    let live = |seed: u64| {
        let mut w = World::new(seed);
        days(&mut w, 15);
        let eaten = |w: &World| w.people.heaps.all.iter().map(|h| h.much).sum::<f32>();
        let (early, few) = (trail(&w, 6.0), eaten(&w));
        days(&mut w, 35);
        let (late, much) = (trail(&w, 6.0), eaten(&w));
        // Nobody walks or eats here any more.
        w.people.minds.people.clear();
        w.people.bodies.clear();
        let heaps = w.people.heaps.all.len();
        days(&mut w, 25);
        let (gone, left) = (trail(&w, 6.0), w.people.heaps.all.len());
        days(&mut w, 300);
        (early, late, gone, few, much, heaps, left, w.people.heaps.all.len())
    };
    let live = &live;
    let lands: Vec<_> = std::thread::scope(|s| {
        let hands: Vec<_> = (1..=8).map(|seed| s.spawn(move || live(seed))).collect();
        hands.into_iter().map(|h| h.join().expect("a land")).collect()
    });
    println!("bare metres on day 15, 50 and 25 days after the last one; food behind the heaps on day 15 and 50; heaps then, and 25 and 325 days later");
    lands.iter().for_each(|l| println!("{l:?}"));
    let on = |good: &dyn Fn(&(usize, usize, usize, f32, f32, usize, usize, usize)) -> bool| lands.iter().filter(|l| good(l)).count();
    assert!(on(&|l| l.1 > l.0 && l.1 >= 20) >= 7, "feet wear trails");
    assert!(on(&|l| l.2 * 10 <= l.1) == 8, "nobody walks there, so they grow over");
    // Over all lands, not on each: a people that turns from fish to fruit has scraps that rot within weeks.
    let sum = |of: &dyn Fn(&(usize, usize, usize, f32, f32, usize, usize, usize)) -> f32| lands.iter().map(of).sum::<f32>();
    assert!(sum(&|l| l.4) > sum(&|l| l.3) * 1.3, "heaps grow");
    assert!(on(&|l| l.6 >= 3) >= 7, "the large heaps stay when people are gone, the small ones rot");
    assert!(on(&|l| l.7 <= 2) == 8, "but not for ever");
}

#[test]
fn whoever_walks_past_a_trail_takes_it() {
    // Two rows of feet, 3 metres apart: nobody would walk the middle line of a trail by chance for most of its length.
    let mut w = World::new(3);
    let home = w.people.tribes[0].home;
    let dry = |w: &World, p: [f32; 2]| w.land.height(p[0], p[1]) > 0.3 && w.land.island.pool[aimpire_core::people::ground::cell(p)] < 0.05;
    let ways = [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]];
    let at = |way: [f32; 2], along: f32, off: f32| [home[0] + way[0] * along - way[1] * off, home[1] + way[1] * along + way[0] * off];
    let way = *ways
        .iter()
        .find(|way| (0..14).all(|k| dry(&w, at(**way, k as f32, 0.0)) && dry(&w, at(**way, k as f32, 1.5))))
        .expect("dry land to one side");
    w.land.marks.worn.fill(0.0);
    (0..28).for_each(|k| w.land.marks.worn[metre(at(way, k as f32 / 2.0, 1.5))] = 1.0);
    let mut b = w.people.bodies[0].clone();
    let mut on = [0, 0];
    for (n, trodden) in [true, false].into_iter().enumerate() {
        if !trodden {
            w.land.marks.worn.fill(0.0);
        }
        b.at = at(way, 0.0, 0.0);
        for _ in 0..400 {
            assert!(b.walk(at(way, 13.0, 0.0), &w.land, 0.1));
            let side = (b.at[0] - home[0]) * -way[1] + (b.at[1] - home[1]) * way[0];
            on[n] += usize::from(side > 0.8);
        }
        assert!(b.there(at(way, 13.0, 0.0)), "they still get where they want to go");
    }
    println!("turns on the trail {}, without a trail {}", on[0], on[1]);
    assert!(on[0] > 20 && on[1] == 0);
}
