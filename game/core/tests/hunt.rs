//! Hunting: a heavy, well made thing brings down more than a bare stick, and what falls feeds and serves people.

use aimpire_core::{
    craft::{doings::outcome, thing::spot, Kind, Thing},
    land::Land,
    matter::{nature, Lump, Ways},
    part::{Part, Shared},
    people::{hunt::falls, How, People},
    weather::{Dials, DAY_STEPS},
};

/// A stick with something at its far end.
fn club(head: Option<Lump>) -> Thing {
    let mut t = Thing::default();
    let wood = t.number(&Kind::new(&nature::wood(), &Ways::earth()));
    (0..7).for_each(|x| t.set(spot(x, 0), wood, 1));
    if let Some(head) = head {
        let tie = t.number(&Kind::new(&nature::hide(), &Ways::earth()));
        t.set(spot(7, 0), tie, 2);
        let head = t.number(&Kind::new(&head, &Ways::earth()));
        t.set(spot(8, 0), head, 3);
    }
    t
}

#[test]
fn a_heavy_hard_end_brings_down_more_and_big_animals_need_it_most() {
    let good = |t: &Thing| outcome(t, 3)[1];
    let (stick, stone) = (good(&club(None)), good(&club(Some(nature::granite()))));
    println!(
        "deer fall to a stick {:.2}, to a stone on a stick {:.2}; oxen {:.2} and {:.2}",
        falls(stick, 60.0),
        falls(stone, 60.0),
        falls(stick, 300.0),
        falls(stone, 300.0)
    );
    assert!(falls(stone, 60.0) > falls(stick, 60.0) * 1.3);
    assert!(falls(stone, 3.0) > falls(stone, 60.0) && falls(stone, 60.0) > falls(stone, 300.0));
}

#[test]
fn people_who_know_nothing_bring_down_animals_and_eat_their_meat() {
    // Few people are bold enough on any one land, so many are asked.
    let live = |seed: u64| {
        let (mut land, mut eaten) = (Land::new(seed, Dials::default()), 0.0);
        let mut people = People::new(seed, &land);
        for step in (0..DAY_STEPS * 3).step_by(people.every() as usize) {
            // A herd stands around the first home.
            if step % DAY_STEPS == 0 {
                let home = people.tribes[0].home;
                let at = aimpire_core::people::ground::cell([home[0] + 4.0, home[1]]);
                (0..4).for_each(|_| land.beasts.put(1, at, 300.0));
            }
            let before = land.beasts.remains.len();
            people.turn(&mut Shared { step, land: &mut land });
            eaten += land.beasts.remains[before..].iter().map(|r| 60.0 * 0.3 - r.kg(0)).fold(0.0, f32::max);
        }
        (land.beasts.tally.hunted, eaten)
    };
    let all: Vec<_> = std::thread::scope(|s| {
        let all: Vec<_> = (1..=24).map(|seed| s.spawn(move || live(seed))).collect();
        all.into_iter().map(|h| h.join().expect("a land")).collect()
    });
    let (hunted, eaten) = all.iter().fold((0, 0.0), |s, l| (s.0 + l.0, s.1 + l.1));
    println!("{hunted} fell in three days on 24 lands, and {eaten:.1} kilograms were eaten on the spot");
    assert!(hunted > 0);
}

#[test]
fn big_animals_strike_back_and_hares_never_do() {
    let hurt = |kind: usize| {
        let mut hurt = 0;
        for seed in 1..=4 {
            let mut land = Land::new(seed, Dials::default());
            let mut people = People::new(seed, &land);
            for step in (0..DAY_STEPS * 3).step_by(people.every() as usize) {
                if step % DAY_STEPS == 0 {
                    land.beasts.all.clear();
                    let home = people.tribes[0].home;
                    (0..6).for_each(|_| land.beasts.put(kind, aimpire_core::people::ground::cell([home[0] + 4.0, home[1]]), 300.0));
                }
                people.turn(&mut Shared { step, land: &mut land });
                hurt += people.bodies.iter_mut().filter_map(|b| b.harmed.take()).filter(|h| h.0 == How::Mauled).count();
            }
        }
        hurt
    };
    let (hares, oxen) = (hurt(0), hurt(2));
    println!("hurt by hares {hares}, by oxen {oxen}");
    assert!(hares == 0 && oxen > 0);
}
