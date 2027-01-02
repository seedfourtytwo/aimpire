//! The god's hand: what it does to bodies, and what people make of it.

use aimpire_core::{
    meet::Being,
    people::{About, Act, Body, How, What},
    save,
    world::Replay,
    Deed, World,
};

fn pass(w: &mut World, steps: u64) {
    (0..steps).for_each(|_| w.pass());
}
fn mm(at: [f32; 3]) -> [i32; 3] {
    at.map(|v| (v * 1000.0) as i32)
}
/// A world where everybody has done something already.
fn busy(seed: u64) -> World {
    let mut w = World::new(seed);
    pass(&mut w, 1800);
    w
}
/// Lift somebody to so many metres above where they stand.
fn lift(w: &mut World, who: u32, high: f32) {
    let at = w.people.body(who).expect("alive").at;
    w.act(Deed::HoldPerson { who });
    w.act(Deed::Carry {
        to: mm([at[0], w.land.height(at[0], at[1]) + high, at[1]]),
    });
    pass(w, 120);
}

#[test]
fn a_gentle_hand_sets_people_down_unharmed_and_they_go_on() {
    let mut w = busy(5);
    // An animal may have hurt them earlier.
    let (who, before) = (w.people.bodies[0].id, w.people.bodies[0].strength);
    lift(&mut w, who, 3.0);
    let up = w.land.meet.flung(Being::Person(who)).expect("in the hand").at[1];
    let at = w.people.body(who).expect("alive").at;
    assert!(up - w.land.height(at[0], at[1]) > 2.5, "hangs in the air");
    w.act(Deed::Drop);
    pass(&mut w, 240);
    assert!(w.land.meet.flung(Being::Person(who)).is_none(), "back on their feet");
    assert!(w.people.body(who).expect("alive").strength > before - 0.05);
}

#[test]
fn a_fall_from_the_clouds_kills_and_everyone_near_learns_something() {
    // What each of them takes it to be about is a matter of chance, so a few worlds are asked, not one lucky one.
    let differ = [5, 6, 7, 8].into_iter().filter(|seed| a_fall_is_read_differently(*seed)).count();
    assert!(differ >= 2, "they don't all take it the same way, but did in {} of 4 worlds", 4 - differ);
}

/// Somebody falls to their death in this world. Returns whether those who saw it disagree on what it was about.
fn a_fall_is_read_differently(seed: u64) -> bool {
    let mut w = busy(seed);
    // Somebody in company, as this is about those who see it.
    let company = |b: &Body| w.people.bodies.iter().filter(|o| (o.at[0] - b.at[0]).hypot(o.at[1] - b.at[1]) < 6.0).count();
    let who = w.people.bodies.iter().max_by_key(|b| company(b)).expect("people").id;
    lift(&mut w, who, 25.0);
    w.act(Deed::Drop);
    // Looked at the moment it happens: whatever goes well a little later lets them like it again.
    let mut before = vec![];
    for _ in 0..300 {
        before = w.people.minds.people.clone();
        pass(&mut w, 1);
        if w.people.signs.iter().any(|s| s.act == Act::Killed) {
            break;
        }
    }
    assert!(w.people.body(who).is_none());
    assert!(w.people.tales.iter().any(|t| matches!(t.what, What::Died { who: d, how: How::Fell, god: true } if d == who)));
    let sign = w.people.signs.iter().find(|s| s.act == Act::Killed).expect("it was seen");
    assert!(sign.read.len() > 2, "their tribe was near");
    assert!(sign.read.iter().all(|r| r.feels < 0.0));
    let abouts: Vec<_> = sign.read.iter().map(|r| r.about).collect();
    println!("seed {seed}: {abouts:?}");
    for r in sign.read.clone() {
        let mind = w.people.minds.person(r.who).expect("alive");
        if let About::Own(d) | About::Theirs(d) = r.about {
            let liked = before.iter().find(|p| p.id == r.who).expect("alive").likes[d as usize].much;
            assert!(mind.likes[d as usize].much < liked, "they like it less now");
        }
        assert!(w.people.body(r.who).expect("alive").trust < -0.1);
    }
    abouts.iter().any(|a| *a != abouts[0])
}

#[test]
fn a_dropped_stone_kills_by_accident() {
    // Somebody may be called away while it falls, or it bounces off a slope first, so a few worlds are asked.
    let dead = (5..11).filter(|seed| a_stone_kills(*seed)).count();
    assert!(dead >= 3, "a tonne of rock from five metres killed in {dead} of 6 worlds");
}

/// A stone is dropped on somebody who stands still. Returns whether it killed them.
fn a_stone_kills(seed: u64) -> bool {
    let mut w = busy(seed);
    let still = |b: &&Body| matches!(b.goal, aimpire_core::people::Goal::Do { until, .. } if until > w.step + 90);
    // Beside a boulder the stone would land on that.
    let open = |b: &&Body| {
        let away = |n: usize| w.things.body(n).translation();
        (0..w.things.all.len()).all(|n| (away(n).x - b.at[0]).hypot(away(n).z - b.at[1]) > w.things.all[n].wide + 1.0)
    };
    let Some(b) = w.people.bodies.iter().filter(still).find(open) else {
        return false;
    };
    let (who, at) = (b.id, b.at);
    w.act(Deed::Stone {
        at: mm([at[0], w.land.height(at[0], at[1]) + 5.0, at[1]]),
    });
    // Five metres take a second.
    pass(&mut w, 58);
    let away = w.people.body(who).map_or(0.0, |b| (b.at[0] - at[0]).hypot(b.at[1] - at[1]));
    pass(&mut w, 62);
    let struck = w.people.tales.iter().any(|t| matches!(t.what, What::Died { who: d, how: How::Struck, god: true } if d == who));
    let left = w.people.body(who).map_or(0.0, |b| b.strength);
    println!("seed {seed}: {away:.2} m away when it lands, strength left {left:.2}");
    assert!(struck == w.people.body(who).is_none());
    assert!(left < 0.5 || away > 0.3, "it fell right on them and did them little harm");
    struck
}

#[test]
fn healing_makes_well_and_wins_trust() {
    let mut w = busy(5);
    let who = w.people.bodies[1].id;
    w.people.bodies[1].strength = 0.2;
    w.act(Deed::Heal { who });
    let b = w.people.body(who).expect("alive");
    assert!(b.strength > 0.99 && b.trust > 0.1);
}

#[test]
fn those_who_fear_the_hand_run_from_it() {
    // Several lands, because whoever is called by thirst may come by all the same.
    let (mut before, mut after) = (0, 0);
    for seed in 5..11 {
        let mut w = busy(seed);
        let who = w.people.bodies[0].id;
        let near = |w: &World| {
            let at = w.people.body(who).expect("alive").at;
            let far = |b: &aimpire_core::people::Body| aimpire_core::people::body::far(b.at, at);
            w.people.bodies.iter().filter(|b| b.id != who && b.tribe == 0 && far(b) < 6.0).count()
        };
        w.people.bodies.iter_mut().for_each(|b| b.trust = -0.9);
        before += near(&w);
        lift(&mut w, who, 2.0);
        after += near(&w);
    }
    assert!(before > 3 && after * 2 < before, "{before} before, {after} after");
}

#[test]
fn animals_can_be_lifted_and_live_or_die_by_the_fall() {
    for (high, lives) in [(2.0, true), (28.0, false)] {
        let mut w = World::new(5);
        let id = w.land.beasts.all.iter().find(|b| b.kg > 30.0).expect("a big one").id;
        let place = |w: &World| w.land.beasts.all.iter().find(|b| b.id == id).map(|b| [b.x, b.z]);
        let at = place(&w).expect("alive");
        w.act(Deed::HoldBeast { id });
        w.act(Deed::Carry {
            to: mm([at[0], w.land.height(at[0], at[1]) + high, at[1]]),
        });
        pass(&mut w, 150);
        w.act(Deed::Drop);
        pass(&mut w, 300);
        assert_eq!(place(&w).is_some(), lives, "after a fall from {high} m");
        assert!(w.land.meet.flung.is_empty() && w.land.beasts.held.is_empty());
    }
}

#[test]
fn a_carved_stone_teaches_whoever_comes_by() {
    // How many come by within half a day hangs on where they live and what the weather is like, so twelve lands are asked.
    let read: Vec<[usize; 2]> = (5..17).map(carved_and_read).collect();
    println!("read by and taught: {read:?}");
    assert!(read.iter().filter(|r| r[0] > 2 && r[1] > 0).count() >= 6, "read by and taught: {read:?}");
}

/// Carves what somebody made on a stone beside them. Returns how many read it in half a day, and how many of them took it up.
fn carved_and_read(seed: u64) -> [usize; 2] {
    let mut w = busy(seed);
    pass(&mut w, 1200);
    let who = w.people.bodies.iter().find(|b| b.last.as_ref().is_some_and(|l| l.1.cells() > 0)).expect("somebody made something").id;
    let at = w.people.body(who).expect("alive").at;
    w.act(Deed::Stone {
        at: mm([at[0] + 3.0, w.land.height(at[0], at[1]) + 2.0, at[1]]),
    });
    pass(&mut w, 60);
    let stone = w.things.all.len() as u32 - 1;
    w.act(Deed::Carve { stone, who });
    pass(&mut w, 7200);
    let c = &w.people.carvings[0];
    assert!(w.people.minds.works.contains_key(&c.known.work));
    let taught = c.read_by.iter().filter_map(|p| w.people.minds.person(*p)).filter(|p| p.treasure[c.doing].is_some()).count();
    [c.read_by.len(), taught]
}

#[test]
fn a_busy_hand_replays_exactly_and_survives_a_save() {
    let mut w = World::new(9);
    for s in 0..3600u64 {
        let person = w.people.bodies.get((s / 300) as usize % 6).map_or(9999, |b| b.id);
        match s % 300 {
            10 if s % 600 < 300 => w.act(Deed::HoldPerson { who: person }),
            10 => w.act(Deed::HoldBeast { id: (s / 100) as u32 }),
            11..=100 => w.act(Deed::Carry {
                to: [(s % 300) as i32 * 120 - 9000, 9000, 3000],
            }),
            101 => w.act(Deed::Drop),
            200 => w.act(Deed::Heal { who: person }),
            210 => w.act(Deed::Carve { stone: (s / 300) as u32, who: person }),
            220 => w.act(Deed::Carve { stone: 9999, who: 9999 }),
            _ => {}
        }
        if s == 1550 {
            w = save::open(&save::save(&w)).expect("opens with somebody in the hand");
        }
        w.pass();
    }
    let mut again = Replay::new(9, w.deeds.clone(), w.step);
    while again.pass() {}
    assert_eq!(again.world.digest(), w.digest());
}

#[test]
fn whoever_your_lightning_kills_did_not_die_of_hunger() {
    let mut w = busy(5);
    w.people.bodies[0].wants[1] = 1.0;
    w.people.bodies[0].strength = 0.2;
    let (who, at) = (w.people.bodies[0].id, w.people.bodies[0].at);
    w.act(Deed::Bolt { at: mm([at[0], 0.0, at[1]]) });
    pass(&mut w, 120);
    let told = w.people.tales.iter().find_map(|t| match t.what {
        What::Died { who: d, how, god } if d == who => Some((how, god)),
        _ => None,
    });
    assert_eq!(told, Some((How::Struck, true)));
}

#[test]
fn a_new_carving_wears_away_the_oldest_instead_of_failing() {
    let mut w = busy(5);
    let who = w.people.bodies[0].id;
    (0..30).for_each(|stone| w.act(Deed::Carve { stone, who }));
    let stones: Vec<u32> = w.people.carvings.iter().map(|c| c.stone).collect();
    assert_eq!(stones, (6..30).collect::<Vec<u32>>());
}
