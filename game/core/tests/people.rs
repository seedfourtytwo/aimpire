//! People on the real island: do they live, stay themselves over a save, and grow apart where their land differs?
//! `lab tribes WORLDS DAYS` shows the same for many lands and longer times.

use aimpire_core::{
    beasts::{Wild, MOMENT},
    deed::Deed,
    fires::{self, Burning},
    land::{Land, SIDE},
    marks::Wear,
    minds::person::{Liking, Source},
    part::{Part, Shared},
    people::{Body, How, People, What},
    save,
    weather::{Dials, Weather, DAY_STEPS},
    world::Replay,
    World,
};

/// People, animals and weather without stones, which is much faster and leads to the same lives.
fn alone(seed: u64, days: u64, mut each_day: impl FnMut(&People, &Land)) -> People {
    let mut land = Land::new(seed, Dials::default());
    let mut people = People::new(seed, &land);
    for day in 0..days {
        for turn in 0..DAY_STEPS / people.every() {
            let step = day * DAY_STEPS + turn * people.every();
            if step.is_multiple_of(Weather.every()) {
                Weather.turn(&mut Shared { step, land: &mut land });
            }
            if step.is_multiple_of(MOMENT) {
                Wild.turn(&mut Shared { step, land: &mut land });
            }
            if step.is_multiple_of(fires::MOMENT) {
                Burning.turn(&mut Shared { step, land: &mut land });
            }
            if step.is_multiple_of(Wear.every()) {
                Wear.turn(&mut Shared { step, land: &mut land });
            }
            people.turn(&mut Shared { step, land: &mut land });
        }
        each_day(&people, &land);
    }
    people
}

#[test]
fn tribes_live_have_children_and_keep_to_their_own_land() {
    let life = |seed: u64| {
        let mut born = 0;
        let people = alone(seed, 24, |people, land| {
            born = born.max(people.bodies.iter().filter(|b| b.parent.is_some()).count());
            for b in &people.bodies {
                // Only who found no other way home may be out there, or whom the wind took, with the child on their arm.
                let out = |b: &aimpire_core::people::Body| b.swims || matches!(b.goal, aimpire_core::people::Goal::Adrift { .. });
                let taken = out(b) || people.bodies.iter().any(|p| Some(p.id) == b.parent && p.at == b.at && out(p));
                assert!(taken || land.height(b.at[0], b.at[1]) > -0.6, "somebody walked into the sea at {:?}", b.at);
                let seen = people.tribes[b.tribe as usize].seen;
                for k in people.minds.person(b.id).expect("a body has a mind").known.iter().flatten() {
                    let thing = &people.minds.works[&k.work].thing;
                    assert!(thing.kinds.iter().all(|k| k.from & !seen == 0), "they have something their land can't make");
                }
            }
            assert_eq!(people.bodies.len(), people.minds.people.len());
        });
        let alive = (0..people.tribes.len()).filter(|t| people.bodies.iter().any(|b| b.tribe as usize == *t)).count();
        let made = people.tribes.iter().map(|t| t.best.iter().filter(|b| **b > 0.7).count()).max().unwrap_or(0);
        println!("land {seed}: {alive} tribes, {} people, {born} children at once, good at {made} doings", people.bodies.len());
        (alive, born, made)
    };
    let lands: Vec<_> = std::thread::scope(|s| {
        let hands: Vec<_> = (1..=4).map(|seed| s.spawn(move || life(seed))).collect();
        hands.into_iter().map(|h| h.join().expect("a land crashed")).collect()
    });
    assert!(lands.iter().map(|l| l.0).sum::<usize>() >= 7, "too many tribes died out");
    assert!(lands.iter().all(|l| l.1 > 2 && l.2 >= 3), "no children, or nothing worked out");
}

#[test]
fn the_same_deeds_give_the_same_people_also_after_a_save() {
    let script = |reopen: bool| {
        let mut w = World::new(5);
        for s in 0..4800u64 {
            if reopen && s == 2400 {
                w = save::open(&save::save(&w)).expect("its own save opens");
            }
            if s % 400 == 399 {
                let who = w.people.bodies[(s / 400) as usize % w.people.bodies.len()].id;
                w.act(Deed::Praise {
                    who,
                    much: if s % 800 == 399 { 900 } else { -700 },
                });
            }
            w.pass();
        }
        w
    };
    let (a, b) = (script(false), script(true));
    assert_eq!(a.digest(), b.digest());
    let mut replay = Replay::new(a.seed, a.deeds.clone(), a.step);
    while replay.pass() {}
    assert_eq!(replay.world.digest(), a.digest());
    assert!(a.people.bodies.iter().any(|b| b.last.is_some()), "nobody tried anything in 80 seconds");
    println!("a save with people takes {} KB", save::save(&a).len() / 1024);
}

#[test]
fn praise_and_scolding_reach_the_one_they_are_meant_for() {
    let mut w = World::new(7);
    let tried = |w: &World| w.people.bodies.iter().find_map(|b| b.last.as_ref().map(|l| (b.id, l.0.doing)));
    while tried(&w).is_none() {
        w.pass();
    }
    let (who, doing) = tried(&w).expect("just seen");
    let like = |w: &World| w.people.minds.person(who).expect("alive").likes[doing];
    let before = like(&w).much;
    w.act(Deed::Praise { who, much: 1_000_000 });
    let praised = like(&w);
    assert!(praised.much > before && praised.much <= 1.0 && praised.from == Some(Source::God));
    w.act(Deed::Praise { who, much: -1000 });
    assert!(like(&w).much < praised.much);
    // Nobody has this number. It must not matter.
    w.act(Deed::Praise { who: 9999, much: 1000 });
}

#[test]
fn a_taste_is_credited_to_whoever_gave_it_not_to_whoever_weakened_it() {
    let mut taste = Liking::default();
    taste.drift(1.0, 0.2, Source::God);
    taste.drift(0.0, 0.1, Source::Person(4));
    assert_eq!(taste.from, Some(Source::God));
    taste.drift(-1.0, 0.5, Source::Person(4));
    assert!(taste.much < 0.0 && taste.from == Some(Source::Person(4)));
}

#[test]
fn what_the_god_taught_is_followed_from_elder_to_child() {
    let (mut heard, mut child, mut grandchild, mut own) = (Liking::default(), Liking::default(), Liking::default(), Liking::default());
    (0..40).for_each(|_| heard.drift(0.8, 0.2, Source::God));
    (0..40).for_each(|_| child.take_on(heard, 0.1, 1));
    (0..40).for_each(|_| grandchild.take_on(child, 0.1, 2));
    assert!(grandchild.from == Some(Source::Person(2)) && (grandchild.due - grandchild.much).abs() < 1e-4 && grandchild.due > 0.7);
    // A taste that owes the god nothing stays so, and takes the god's share out of whoever follows it.
    own.much = 0.8;
    (0..40).for_each(|_| grandchild.take_on(own, 0.1, 3));
    assert!(grandchild.much > 0.7 && grandchild.due < 0.02);
    // And nobody owes the god more than they have: a taste that soured is owed to nobody.
    (0..40).for_each(|_| child.sour(-0.8, 0.1));
    assert!(child.much < 0.0 && child.due == 0.0);
}

#[test]
fn a_death_is_told_and_leaves_no_trace_of_a_body() {
    let people = alone(3, 12, |_, _| {});
    for t in &people.tales {
        if let What::Died { who, .. } = t.what {
            assert!(people.body(who).is_none() && people.minds.person(who).is_none());
        }
    }
    assert!(people.tales.iter().any(|t| matches!(t.what, What::Better { .. })), "nothing worth telling in twelve days");
}

/// Praise makes people keep things that somebody else may have forgotten, while others die and are born. Nothing may be missing.
#[test]
fn a_god_who_praises_all_day_never_breaks_a_life() {
    let (mut land, mut touched) = (Land::new(3, Dials::default()), 0);
    let mut people = People::new(3, &land);
    for step in (0..14 * DAY_STEPS).step_by(people.every() as usize) {
        if step % DAY_STEPS == 0 {
            land.pass_day();
        }
        let shared = &mut Shared { step, land: &mut land };
        if step % 600 == 0 && !people.bodies.is_empty() {
            let who = people.bodies[(step / 600) as usize % people.bodies.len()].id;
            let much = if step % 1800 == 0 { -900 } else { 900 };
            people.deed(&Deed::Praise { who, much }, shared);
            touched += 1;
        }
        people.turn(shared);
    }
    assert!(touched > 300 && people.minds.people.iter().any(|p| p.treasure.iter().any(Option::is_some)));
}

/// Parched and starving at once, people once kept climbing a tree that was long picked bare, with water in sight.
#[test]
fn nobody_dies_of_thirst_at_a_bare_tree() {
    let parched = |t: &&aimpire_core::people::Tale| matches!(t.what, What::Died { how: How::Thirst, .. });
    let lost = move |seed: u64| alone(seed, 22, |_, _| ()).tales.iter().filter(parched).count();
    let lost: Vec<usize> = std::thread::scope(|s| [4, 6, 9, 12].map(|seed| s.spawn(move || lost(seed))).map(|h| h.join().unwrap()).to_vec());
    println!("died of thirst: {lost:?}");
    assert!(lost.iter().sum::<usize>() < 8, "{lost:?}");
}

/// Whoever had the sea between them and home stood at the shore until they died.
#[test]
fn nobody_dies_because_a_bay_lies_on_the_way_home() {
    use aimpire_core::people::{
        body::{far, Busy, Goal},
        ground::{cell, middle},
    };
    let mut crossed = 0;
    for seed in 1..=12 {
        let mut w = World::new(seed);
        let home = w.people.tribes[0].home;
        let wet = |p: [f32; 2], w: &World| w.land.height(p[0], p[1]) < -0.2;
        let bay = |from: [f32; 2], w: &World| (1..20).filter(|k| wet([0, 1].map(|n| from[n] + (home[n] - from[n]) * *k as f32 / 20.0), w)).count();
        // Dry ground with water between it and home.
        let there = |i: &usize| w.land.reaches(*i, cell(home));
        let Some(from) = (0..SIDE * SIDE).filter(there).map(middle).find(|p| !wet(*p, &w) && w.land.height(p[0], p[1]) > 0.2 && bay(*p, &w) >= 2) else {
            continue;
        };
        let b = w.people.bodies.iter_mut().find(|b| b.tribe == 0).expect("somebody");
        let who = b.id;
        b.at = from;
        b.goal = Goal::Walk {
            cell: cell(home),
            tries: 3,
            then: Busy::Urge(2),
        };
        let mut nearest = f32::MAX;
        let mut swam = false;
        for _ in 0..480 * 60 {
            w.pass();
            if let Some(b) = w.people.body(who) {
                nearest = nearest.min(far(b.at, home));
                swam |= b.swims;
            }
        }
        // A rock that rolled onto them says nothing about the bay.
        if w.people.tales.iter().any(|t| matches!(t.what, What::Died { who: d, how: How::Struck, .. } if d == who)) {
            continue;
        }
        // Some find a way round, and that is just as good.
        assert!(nearest < 6.0, "land {seed}: swam {swam}, came no nearer than {nearest} m");
        crossed += usize::from(swam);
    }
    println!("{crossed} crossed a bay");
    assert!(crossed >= 2);
}

/// What holds back the larger people on a full land must not hold back the last few on an empty one.
#[test]
fn a_few_survivors_have_children() {
    let born: usize = (1..=6)
        .map(|seed| {
            let mut w = World::new(seed);
            let first = |t: u8, n: usize| -> Vec<u32> { w.people.bodies.iter().filter(|b| b.tribe == t).take(n).map(|b| b.id).collect() };
            let stay = [first(0, 4), first(1, 1)].concat();
            w.people.bodies.retain(|b| stay.contains(&b.id));
            (0..20 * DAY_STEPS).for_each(|_| w.pass());
            w.people.tales.iter().filter(|t| t.tribe == 0 && matches!(t.what, What::Born { .. })).count()
        })
        .sum();
    println!("{born} born on 6 lands");
    assert!(born >= 10, "{born}");
}

/// Fat is what good days leave behind. It is paid for in hunger, and it is all gone before a body gets weaker.
#[test]
fn who_ate_well_lives_longer_without_food() {
    let mild = 20.0;
    let lasts = |plenty: usize| {
        let mut b = Body::new(1, 0, 0, None, [0.0; 2]);
        // Some days of all they want, a quarter of a second at a time as in the world.
        let mut eaten = 0.0;
        for _ in 0..plenty * 960 {
            eaten += b.wants[1];
            b.wants = [0.0; 3];
            b.wear(mild, 0.0, 0.25);
        }
        let mut days = 0.0;
        while b.strength > 0.0 {
            (b.wants[0], b.wants[2]) = (0.0, 0.0);
            b.wear(mild, 0.0, 0.25);
            days += 1.0 / 960.0;
        }
        (days, eaten)
    };
    let ((thin, _), (round, eaten)) = (lasts(0), lasts(30));
    println!("without food {thin:.1} days thin, {round:.1} days after good ones, for {eaten:.1} days of food");
    assert!(round > thin + 2.0 && round < thin + 4.0, "{thin} {round}");
    assert!(eaten > 30.0 * 0.96 + (round - thin) * 0.9, "fat comes from food: {eaten}");
}

/// On four of 300 new lands a stone that was still rolling into place killed somebody before anything had happened.
#[test]
fn nobody_is_crushed_while_a_new_land_settles() {
    for seed in [112, 243, 273, 283] {
        let mut w = World::new(seed);
        (0..600).for_each(|_| w.pass());
        let struck = |t: &&aimpire_core::people::Tale| matches!(t.what, What::Died { how: How::Struck, .. });
        assert_eq!(w.people.tales.iter().filter(struck).count(), 0, "land {seed}");
    }
}
