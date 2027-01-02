//! Does a people that grows apart become two, and does it matter who did what to whom?
//! `lab splits 12 125` says over what they part.

use aimpire_core::{
    beasts::{Wild, MOMENT},
    land::Land,
    part::{Part, Shared},
    people::{People, What},
    save,
    weather::{Dials, DAY_STEPS},
    Deed, World,
};

fn living(people: &People) -> usize {
    (0..people.tribes.len()).filter(|t| people.bodies.iter().any(|b| b.tribe as usize == *t)).count()
}

/// People, animals and weather without stones, which is much faster.
fn live(seed: u64, shuffled: bool, days: u64) -> People {
    let mut land = Land::new(seed, Dials::default());
    let mut people = People::new(seed, &land);
    people.shuffled = shuffled;
    for step in (0..days * DAY_STEPS).step_by(people.every() as usize) {
        if step % DAY_STEPS == 0 {
            land.pass_day();
        }
        if step.is_multiple_of(MOMENT) {
            Wild.turn(&mut Shared { step, land: &mut land });
        }
        people.turn(&mut Shared { step, land: &mut land });
        assert!(people.bodies.iter().all(|b| (b.tribe as usize) < people.tribes.len()) && living(&people) <= 6 && people.bodies.len() <= 52);
    }
    people
}

/// Since people live longer only a quarter of the lands see a split within 60 days, so this gives them 100.
#[test]
fn peoples_split_over_who_did_what_and_live_apart() {
    let all = |shuffled: bool| -> Vec<People> {
        std::thread::scope(|s| {
            let hands: Vec<_> = (1..=16).map(|seed| s.spawn(move || live(seed, shuffled, 100))).collect();
            hands.into_iter().map(|h| h.join().expect("a land crashed")).collect()
        })
    };
    let split = |lands: &[People]| lands.iter().filter(|p| p.tribes.len() > 2).count();
    let (real, anybody) = (all(false), split(&all(true)));
    println!("peoples split on {} of 16 lands, and on {anybody} when likings fall on anybody", split(&real));
    assert!(split(&real) >= anybody + 5);
    for people in &real {
        for t in &people.tales {
            let What::Left { from, many, .. } = t.what else { continue };
            let [a, b] = [t.tribe, from].map(|t| people.tribes[t as usize].home);
            assert!(many >= 3 && t.tribe >= 2 && (a[0] - b[0]).hypot(a[1] - b[1]) > 5.0);
        }
    }
}

#[test]
fn likings_survive_a_save() {
    let mut w = World::new(6);
    for s in 0..DAY_STEPS + 600 {
        if s % 3000 == 0 {
            let [x, z] = w.people.bodies[0].at.map(|v| (v * 1000.0) as i32);
            w.act(Deed::Bolt { at: [x + 4000, 0, z] });
        }
        w.pass();
    }
    assert!(w.people.bodies.iter().any(|b| !b.bonds.is_empty()));
    let mut again = save::open(&save::save(&w)).expect("its own save opens");
    for _ in 0..1200 {
        w.pass();
        again.pass();
    }
    assert_eq!(again.digest(), w.digest());
}
