//! Another shore: out of reach for whoever swims, and never known to anybody before somebody is washed up on it.

use aimpire_core::{
    craft::{thing::spot, Kind, Thing},
    land::{Land, GAP, SIDE},
    matter::{nature, Ways},
    people::{
        adrift,
        body::far,
        ground::{cell, middle},
        Goal, What,
    },
    save,
    weather::DAY_STEPS,
    World,
};

fn raft() -> Thing {
    let mut t = Thing::default();
    let k = t.number(&Kind::new(&nature::wood(), &Ways::earth()));
    (0..3).for_each(|y| (0..12).for_each(|x| t.set(spot(x, y), k, y as u8 + 1)));
    t
}
/// Dry land beyond the sea, and the metres of water to the home land.
fn beyond(land: &Land) -> (Vec<usize>, f32) {
    let all: Vec<usize> = (0..SIDE * SIDE).filter(|i| land.island.is_land(*i)).collect();
    let (there, here): (Vec<usize>, Vec<usize>) = all.into_iter().partition(|i| land.island.beyond(*i));
    let off = |a: usize, b: usize| ((a % SIDE) as f32 - (b % SIDE) as f32).hypot((a / SIDE) as f32 - (b / SIDE) as f32) * GAP;
    let water = there.iter().flat_map(|a| here.iter().map(move |b| off(*a, *b))).fold(f32::MAX, f32::min);
    (there, water)
}
/// Somebody grown, at the edge of the sea with deep water behind them, and the way out.
fn at_the_edge(w: &World) -> ([f32; 2], [f32; 2]) {
    let ways = [[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]];
    w.land
        .island
        .order
        .iter()
        .map(|i| *i as usize)
        .filter(|i| !w.land.island.beyond(*i))
        .flat_map(|i| ways.map(|v| (middle(i), v)))
        .find(|(at, v)| (1..8).all(|n| w.land.footing(at[0] + v[0] * n as f32 * 2.0, at[1] + v[1] * n as f32 * 2.0) < -0.1))
        .expect("a shore")
}

#[test]
fn every_land_has_another_shore_that_nobody_can_swim_to() {
    for n in 0..24 {
        let w = World::new(600 + n * 7919);
        let (there, water) = beyond(&w.land);
        assert!(there.len() > 12, "land {n}: only {} cells beyond the sea", there.len());
        assert!(water > 11.0, "land {n}: {water} metres of water");
        for t in &w.people.tribes {
            assert!(!w.land.island.beyond(cell(t.home)), "land {n}: a people begins beyond the sea");
            assert!(there.iter().all(|i| !w.land.reaches(*i, cell(t.home))), "land {n}: there is a way across");
        }
    }
}

#[test]
fn a_strong_wind_off_the_land_takes_whoever_fishes_from_a_raft() {
    let (w, raft) = (World::new(600), raft());
    let kept = save::save(&w);
    let (at, out) = at_the_edge(&w);
    let taken = |strong: f32, doing: usize, thing: &Thing| {
        let mut w = save::open(&kept).expect("it opens");
        w.land.island.sky.wind = out.map(|v| v * strong);
        w.people.bodies[0].at = at;
        w.people.carried_off(0, w.step, doing, thing, &w.land)
    };
    assert!(taken(2.5, 2, &raft), "a storm off the land takes them out");
    assert!(!taken(0.6, 2, &raft), "against a breeze they can paddle");
    assert!(!taken(-2.5, 2, &raft), "a storm from the sea drives them ashore");
    assert!(!taken(2.5, 1, &raft), "who doesn't fish stays on land");
    assert!(!taken(2.5, 2, &Thing::default()), "nobody floats on nothing");
}

#[test]
fn whoever_lands_beyond_the_sea_makes_a_home_there_and_kin_join_them() {
    let mut w = World::new(600);
    let (there, _) = beyond(&w.land);
    let spot = *there.iter().max_by(|a, b| w.land.island.ground(**a).total_cmp(&w.land.island.ground(**b))).unwrap();
    let from = w.people.bodies[0].tribe;
    let grown: Vec<u32> = w.people.bodies.iter().filter(|b| b.tribe == from && b.born < -(20 * DAY_STEPS as i64)).map(|b| b.id).take(2).collect();
    assert_eq!(grown.len(), 2);
    // One drifts the last metres, the other is put there by a god's hand.
    for (n, id) in grown.iter().enumerate() {
        let (step, b) = (w.step, w.people.bodies.iter_mut().find(|b| b.id == *id).unwrap());
        b.at = middle(spot);
        b.goal = if n == 0 {
            Goal::Adrift {
                thing: Box::new(raft()),
                since: step,
                lost: true,
            }
        } else {
            Goal::Think
        };
        let until = w.step + DAY_STEPS + 2;
        while w.step < until {
            w.pass();
        }
    }
    let of = |id: u32| w.people.bodies.iter().find(|b| b.id == id).map(|b| b.tribe);
    let new = grown.iter().find_map(|id| of(*id)).expect("one of them is alive after two days");
    assert_ne!(new, from);
    assert!(grown.iter().all(|id| of(*id).is_none_or(|t| t == new)), "they live together");
    assert!(w.land.island.beyond(cell(w.people.tribes[new as usize].home)));
    assert_eq!(w.people.root(new), w.people.root(from), "still kin");
    let firsts: Vec<bool> = w.people.tales.iter().filter_map(|t| if let What::Ashore { first, .. } = t.what { Some(first) } else { None }).collect();
    assert_eq!(firsts, [true, false]);
}

#[test]
fn a_world_with_somebody_at_sea_is_kept_as_it_is() {
    let mut w = World::new(600);
    let (at, out) = at_the_edge(&w);
    w.land.island.sky.wind = out.map(|v| v * 2.5);
    w.people.bodies[0].at = at;
    assert!(w.people.carried_off(0, w.step, 2, &raft(), &w.land));
    (0..40).for_each(|_| w.pass());
    assert!(adrift::at_sea(&w.people.bodies[0].goal, w.step).is_some_and(|d| d > 0.0), "still at sea");
    let mut again = save::open(&save::save(&w)).expect("it opens");
    assert_eq!(again.digest(), w.digest());
    for _ in 0..600 {
        w.pass();
        again.pass();
    }
    assert_eq!(again.digest(), w.digest());
}

/// A god's hand puts somebody down in the middle of dry land across the sea, or wherever it is, and they live there until next morning.
fn put(w: &mut World, who: usize, spot: usize) -> (u8, What) {
    let id = w.people.bodies[who].id;
    (w.people.bodies[who].at, w.people.bodies[who].goal) = (middle(spot), Goal::Think);
    let told = w.step;
    let morning = (w.step / DAY_STEPS + 1) * DAY_STEPS + 2;
    while w.step < morning {
        w.pass();
    }
    let b = w.people.bodies.iter().find(|b| b.id == id).expect("alive the next day");
    let ashore = |t: &&aimpire_core::people::Tale| t.step >= told && matches!(t.what, What::Ashore { who, .. } if who == id);
    (b.tribe, w.people.tales.iter().rfind(ashore).expect("it is told").what.clone())
}
fn highest(w: &World) -> usize {
    let (there, _) = beyond(&w.land);
    *there.iter().max_by(|a, b| w.land.island.ground(**a).total_cmp(&w.land.island.ground(**b))).unwrap()
}
fn grown(w: &World, tribe: u8) -> Vec<usize> {
    (0..w.people.bodies.len())
        .filter(|i| w.people.bodies[*i].tribe == tribe && w.people.bodies[*i].born < -(20 * DAY_STEPS as i64))
        .collect()
}

#[test]
fn whoever_lands_there_has_a_home_also_when_the_story_is_full_of_peoples() {
    let mut w = World::new(600);
    // Eight peoples there ever were, six of them gone.
    while w.people.tribes.len() < 8 {
        let gone = postcard::from_bytes(&postcard::to_stdvec(&w.people.tribes[1]).expect("it fits")).expect("it opens");
        w.people.tribes.push(gone);
    }
    let (spot, who) = (highest(&w), grown(&w, 0)[0]);
    let (tribe, what) = put(&mut w, who, spot);
    let home = cell(w.people.tribes[tribe as usize].home);
    assert!(w.land.reaches(home, spot), "their home is where they are");
    assert_eq!(w.people.tribes.len(), 8);
    assert_eq!(w.people.root(tribe), w.people.root(0), "and they are still kin to those they left");
    assert!(
        matches!(
            what,
            What::Ashore {
                first: true,
                beyond: true,
                others: false,
                before: false,
                back: false,
                ..
            }
        ),
        "{what:?}"
    );
}

#[test]
fn it_is_told_who_lives_there_and_who_comes_back() {
    let mut w = World::new(600);
    let spot = highest(&w);
    let (a, b) = (grown(&w, 0)[0], grown(&w, 1)[0]);
    let (ida, idb) = (w.people.bodies[a].id, w.people.bodies[b].id);
    let at = |w: &World, id: u32| w.people.bodies.iter().position(|b| b.id == id).expect("alive");
    let (one, _) = put(&mut w, a, spot);
    let who = at(&w, idb);
    let (two, what) = put(&mut w, who, spot);
    let homes = [one, two].map(|t| w.people.tribes[t as usize].home);
    assert!(one == two || far(homes[0], homes[1]) >= 12.0, "two homes are never on one spot: {homes:?}");
    assert!(matches!(what, What::Ashore { before: true, beyond: true, others, .. } if others == (one != two)), "{what:?}");
    let (who, home) = (at(&w, ida), cell(w.people.tribes[0].home));
    let (back, what) = put(&mut w, who, home);
    assert_eq!(back, 0);
    assert!(
        matches!(
            what,
            What::Ashore {
                first: false,
                beyond: false,
                others: true,
                before: true,
                back: true,
                ..
            }
        ),
        "{what:?}"
    );
}

#[test]
fn nothing_about_the_sea_is_left_out_when_worlds_are_compared() {
    let mut w = World::new(600);
    let adrift = |thing: Thing, lost: bool| Goal::Adrift {
        thing: Box::new(thing),
        since: 0,
        lost,
    };
    let mut seen = vec![w.digest()];
    for goal in [adrift(raft(), false), adrift(raft(), true), adrift(Thing::default(), true)] {
        w.people.bodies[0].goal = goal;
        seen.push(w.digest());
    }
    w.land.shores[0] += 1;
    seen.push(w.digest());
    w.land.island.far[2] += 1.0;
    seen.push(w.digest());
    w.people.crossed = true;
    seen.push(w.digest());
    w.people.bodies[0].left = Some(1);
    seen.push(w.digest());
    let all = seen.len();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), all);
}
