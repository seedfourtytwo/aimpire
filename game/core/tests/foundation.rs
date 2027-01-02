//! The promises of step 1. If one of these fails, saves and replays can no longer be trusted.

use aimpire_core::{
    save::{open, save, Trouble},
    weather::DAY_STEPS,
    world::Replay,
    Deed, World,
};

/// A busy minute or so: stones fall, some are thrown, one is carried into others.
fn play(world: &mut World, steps: u64) {
    for _ in 0..steps {
        let s = world.step;
        match s % 90 {
            5 => world.act(Deed::Stone {
                at: [(s as i32 * 37) % 9000, 9000, (s as i32 * 53) % 9000 - 4000],
            }),
            20 => world.act(Deed::Lift { thing: (s / 90 % 16) as u32 }),
            21..=60 => world.act(Deed::Carry {
                to: [(s % 90) as i32 * 180 - 8000, 5000, 1500],
            }),
            61 => world.act(Deed::Drop),
            _ => {}
        }
        world.pass();
    }
}

#[test]
fn a_replay_ends_in_exactly_the_same_world() {
    let mut world = World::new(7);
    play(&mut world, 1800);
    let mut replay = Replay::new(7, world.deeds.clone(), world.step);
    while replay.pass() {}
    assert_eq!(replay.world.digest(), world.digest());
}

#[test]
fn a_reopened_world_goes_on_as_if_never_closed() {
    let mut world = World::new(11);
    play(&mut world, 680);
    assert!(world.things.held().is_some(), "saved in the middle of the bustle, with a stone in the hand");
    let mut again = open(&save(&world)).expect("opens");
    play(&mut world, 900);
    play(&mut again, 900);
    assert_eq!(again.digest(), world.digest());
    let mut replay = Replay::new(11, again.deeds.clone(), again.step);
    while replay.pass() {}
    assert_eq!(replay.world.digest(), again.digest(), "history survives the save too");
}

#[test]
fn every_deed_and_every_seed_matters() {
    let (mut a, mut b, mut c) = (World::new(3), World::new(3), World::new(4));
    b.act(Deed::Stone { at: [0, 9000, 0] });
    for w in [&mut a, &mut b, &mut c] {
        (0..60).for_each(|_| w.pass());
    }
    assert_ne!(a.digest(), b.digest());
    assert_ne!(a.digest(), c.digest());
}

#[test]
fn stones_fall_settle_and_stay_on_the_land() {
    // Now and then one lies in a cleft between others, or still rolls down a long slope.
    let (mut all, mut odd) = (0, vec![]);
    for seed in 1..9 {
        let mut world = World::new(seed);
        play(&mut world, 1800);
        world.act(Deed::Drop);
        (0..1200).for_each(|_| world.pass());
        for i in 0..world.things.all.len() {
            let (p, v) = (world.things.body(i).translation(), world.things.body(i).linvel());
            let deep = world.land.height(p.x, p.z) - p.y;
            assert!(deep < 1.0, "stone {i} on land {seed} sank {deep} m");
            all += 1;
            if deep > 0.3 || v.length() > 0.5 {
                odd.push((seed, i, deep, v.length()));
            }
        }
    }
    assert!(odd.len() * 50 <= all, "{} of {all}: {odd:?}", odd.len());
}

#[test]
fn a_thrown_stone_flies_and_a_held_one_follows() {
    let mut world = World::new(5);
    world.act(Deed::Lift { thing: 0 });
    for i in 0..90 {
        world.act(Deed::Carry { to: [i * 100 - 5000, 7000, 0] });
        world.pass();
    }
    let at = world.things.body(0).translation().x;
    assert!((at - 3.9).abs() < 1.0, "the stone is near the hand: {at}");
    world.act(Deed::Drop);
    (0..30).for_each(|_| world.pass());
    assert!(world.things.body(0).translation().x > at + 1.5, "it keeps its speed when let go");
}

#[test]
fn nonsense_from_outside_does_no_harm() {
    let mut world = World::new(1);
    for deed in [
        Deed::Lift { thing: 9999 },
        Deed::Carry { to: [i32::MAX, i32::MIN, i32::MAX] },
        Deed::Drop,
        Deed::Lift { thing: 0 },
        Deed::Carry { to: [i32::MAX, i32::MIN, i32::MIN] },
    ] {
        world.act(deed);
    }
    (0..600).for_each(|_| world.act(Deed::Stone { at: [i32::MIN, i32::MAX, 0] }));
    (0..60).for_each(|_| world.pass());
    assert!(world.things.all.len() <= aimpire_core::things::MOST);
    let bytes = save(&world);
    assert!(matches!(open(b"hello, this is no save"), Err(Trouble::NotASave)));
    assert!(matches!(open(&bytes[..bytes.len() / 2]), Err(Trouble::Damaged)));
    let mut old = bytes.clone();
    old[4] = 99;
    assert!(matches!(open(&old), Err(Trouble::OtherRules(99))));
    for at in (8..bytes.len()).step_by(bytes.len() / 300) {
        let mut bent = bytes.clone();
        bent[at] ^= 1 << (at % 8);
        assert!(matches!(open(&bent), Err(Trouble::Damaged)), "a changed bit at {at} was not noticed");
    }
}

#[test]
fn weather_passes_while_stones_lie_and_all_of_it_replays() {
    let run = |cut: bool| {
        let mut world = World::new(21);
        let start = world.land.island.day;
        for s in 0..12 * DAY_STEPS {
            if s == 7000 {
                world.act(Deed::Stone { at: [2000, 9000, 1000] });
            }
            if cut && s == 5 * DAY_STEPS + 99 {
                world = open(&save(&world)).expect("opens");
            }
            world.pass();
        }
        assert_eq!(world.land.island.day - start, 12);
        world.digest()
    };
    assert_eq!(run(false), run(true));
}

#[test]
fn an_earthquake_moves_what_lies_about() {
    let at = |w: &World| (0..16).map(|i| w.things.body(i).translation()).collect::<Vec<_>>();
    // Strain this high lets go on about one day in fifty, so one land alone may stay quiet.
    let moved = (5..13).find_map(|seed| {
        let mut world = World::new(seed);
        (0..1200).for_each(|_| world.pass());
        let still = at(&world);
        let mut shook = false;
        for _ in 0..40 * DAY_STEPS {
            world.land.island.below.strain = world.land.island.below.strain.max(3.0);
            world.pass();
            shook |= world.land.island.below.shake > 0.0;
            if shook && world.step % DAY_STEPS == 600 {
                return Some(at(&world).iter().zip(&still).map(|(a, b)| (*a - *b).length()).fold(0.0, f32::max));
            }
        }
        None
    });
    assert!(moved.expect("a quake on one of eight lands") > 0.3);
}
