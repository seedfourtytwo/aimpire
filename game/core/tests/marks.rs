//! What people leave behind has to last, wear and be lost for ordinary reasons.

use aimpire_core::{
    craft::{doings, thing::spot, Kind, Thing},
    land::{Land, GAP, SIDE},
    marks::Wear,
    matter::{nature, Lump, Ways},
    meet::Blow,
    part::{Part, Shared},
    people::{
        body::far,
        ground::{middle, Ground},
    },
    weather::{Dials, DAY_STEPS},
};

const HOME: [f32; 2] = [0.0; 2];

/// Two posts with a roof on them, all of one stuff.
fn shelter(of: Lump) -> Thing {
    let mut t = Thing::default();
    let k = t.number(&Kind::new(&of, &Ways::earth()));
    (0..4).for_each(|y| t.set(spot(2, y), k, 1));
    (0..4).for_each(|y| t.set(spot(8, y), k, 2));
    (1..10).for_each(|x| t.set(spot(x, 4), k, 3));
    t
}
fn land() -> (Land, [f32; 2]) {
    let mut land = Land::new(1, Dials::default());
    land.fires.all.clear();
    let l = &land.island;
    let i = l.order.iter().map(|i| *i as usize).find(|i| l.pool[*i] < 0.02 && l.lava[*i] < 0.1).expect("dry land");
    let at = [i % SIDE, i / SIDE].map(|v| v as f32 * GAP - Land::reach());
    (land, at)
}
/// Days until it is gone, at most so many. The weather is that of the first day, changed by `sky`.
fn stands(of: Lump, most: u64, sky: impl Fn(&mut Land)) -> u64 {
    let (mut land, at) = land();
    sky(&mut land);
    land.marks.leave(at, &shelter(of), 1, HOME, 0, false);
    assert_eq!(land.marks.standing.len(), 1, "it is worth lying under");
    (1..most)
        .find(|d| {
            Wear.turn(&mut Shared { step: d * DAY_STEPS, land: &mut land });
            land.marks.standing.is_empty()
        })
        .unwrap_or(most)
}

#[test]
fn how_long_it_stands_follows_from_stuff_and_weather() {
    let calm = |l: &mut Land| (l.island.sky.wind, l.island.sky.rain, l.island.below.shake) = ([0.3, 0.0], 0.0, 0.0);
    let storm = |l: &mut Land| (l.island.sky.wind, l.island.sky.rain, l.island.below.shake) = ([2.5, 0.0], 0.3, 0.0);
    let wood = stands(nature::wood(), 2000, calm);
    let blown = stands(nature::wood(), 2000, storm);
    println!("wood in calm weather {wood} days, in a lasting storm {blown}");
    assert!(wood > 60 && blown * 3 < wood);
}

#[test]
fn the_better_one_stays_and_rubbish_does_not() {
    let (mut land, at) = land();
    land.marks.leave(at, &shelter(nature::wood()), 1, HOME, 0, false);
    let best = doings::outcome(&shelter(nature::wood()), 1);
    let mut poor = shelter(nature::wood());
    (0..4).for_each(|y| poor.set(spot(8, y), 0, 0));
    land.marks.leave([at[0] + 1.0, at[1]], &poor, 1, HOME, 0, false);
    assert_eq!(land.marks.standing.len(), 1);
    assert_eq!(land.marks.standing[0].gives, best);
    land.marks.leave([at[0] + 20.0, at[1]], &shelter(nature::wood()), 3, HOME, 0, false);
    assert_eq!(land.marks.standing.len(), 1, "what is swung is taken along");
}

#[test]
fn what_many_keep_building_at_grows_and_what_is_given_up_falls() {
    let (mut land, at) = land();
    let mut poor = shelter(nature::wood());
    (0..4).for_each(|y| poor.set(spot(8, y), 0, 0));
    land.marks.leave(at, &shelter(nature::wood()), 1, HOME, 0, false);
    let alone = land.marks.standing[0].gives(2);
    // Whoever builds something worse there still adds to it, and a better one takes the length over.
    (0..200).for_each(|_| {
        land.marks.leave([at[0] + 1.0, at[1]], &poor, 1, HOME, 0, false);
    });
    let some = land.marks.standing[0].long;
    (0..200).for_each(|_| {
        land.marks.leave(at, &shelter(nature::wood()), 1, HOME, 0, false);
    });
    let all = &land.marks.standing;
    assert!(all.len() == 1 && some > 1.5 && all[0].long > some && all[0].long <= 8.0 && all[0].gives(2) > alone);
    let (long, before) = (all[0].long, all[0].thing.cells());
    assert!(all[0].by == [401]);
    // All of it counts: whoever strikes its far end strikes it, and takes a part.
    let end = [0, 1].map(|i| at[i] + all[0].step[i] * (long - 1.0));
    land.meet.blows.push(Blow {
        at: end,
        wide: 1.5,
        force: 1.0,
        speed: [0.0; 3],
        god: true,
    });
    Wear.turn(&mut Shared { step: 6, land: &mut land });
    land.meet.blows.clear();
    let (whole, long) = (long, land.marks.standing[0].long);
    assert!(long < whole - 0.5 && long > 1.5);
    let day = |land: &mut Land, d: u64| {
        land.island.sky.wind = [1.5, 0.0];
        Wear.turn(&mut Shared { step: d * DAY_STEPS, land });
    };
    (1..60).for_each(|d| day(&mut land, d));
    let old = &land.marks.standing[0];
    assert!(old.long < long && (old.long < 1.01 || old.thing.cells() == before), "it gets shorter before it breaks");
    (60..4000).for_each(|d| day(&mut land, d));
    assert!(land.marks.standing.is_empty(), "nobody kept it up");
}

#[test]
fn fire_and_stones_take_it_down() {
    let (mut land, at) = land();
    land.marks.leave(at, &shelter(nature::wood()), 1, HOME, 0, false);
    land.meet.blows.push(Blow {
        at,
        wide: 1.5,
        force: 1.0,
        speed: [0.0; 3],
        god: true,
    });
    Wear.turn(&mut Shared { step: 6, land: &mut land });
    assert!(land.marks.standing.is_empty(), "a big stone flattens it");
    land.meet.blows.clear();
    land.marks.leave(at, &shelter(nature::wood()), 1, HOME, 0, false);
    land.island.fire[aimpire_core::beasts::cell(at[0], at[1])] = 1.0;
    Wear.turn(&mut Shared { step: 120, land: &mut land });
    assert!(land.marks.standing.is_empty() && land.fires.all.len() == 1, "in a burning wood it burns too");
}

/// Put the same thing there so often that it is as long as it gets.
fn long(land: &mut Land, at: [f32; 2], home: [f32; 2]) {
    (0..900).for_each(|_| {
        land.marks.leave(at, &shelter(nature::wood()), 1, home, 0, false);
    });
}

#[test]
fn a_second_roof_begins_beside_a_finished_one_and_no_large_one_is_torn_down_for_a_small_one() {
    let (mut land, at) = land();
    let (home, beside) = ([at[0] - 3.0, at[1]], [at[0], at[1] + 4.0]);
    land.marks.leave(at, &shelter(nature::wood()), 1, home, 0, false);
    land.marks.leave(beside, &shelter(nature::wood()), 1, home, 0, false);
    assert_eq!(land.marks.standing.len(), 1, "while the first is short, they add to it");
    long(&mut land, at, home);
    land.marks.leave(beside, &shelter(nature::wood()), 1, home, 0, false);
    assert_eq!(land.marks.standing.len(), 2);
    let was = land.marks.around(at, 20.0);
    // Something to climb on, in the middle of it all: it has no place there.
    let tall = {
        let mut t = Thing::default();
        let k = t.number(&Kind::new(&nature::wood(), &Ways::earth()));
        (0..10).for_each(|x| (0..(x + 1).min(9)).for_each(|y| t.set(spot(x, y), k, 1)));
        t
    };
    land.marks.leave(at, &tall, 5, home, 0, false);
    assert!(land.marks.around(at, 20.0) >= was && was > 5.0);
}

#[test]
fn what_stands_together_breaks_the_wind() {
    let (mut land, at) = land();
    long(&mut land, at, [at[0] - 3.0, at[1]]);
    Wear.turn(&mut Shared { step: DAY_STEPS, land: &mut land });
    let (near, away) = (land.marks.lee([at[0], at[1] + 1.0]), land.marks.lee([at[0] - 20.0, at[1] + 20.0]));
    println!("wind kept off beside a long roof {near}, far away {away}");
    assert!(near > 0.2 && near < 0.8 && away == 0.0);
}

#[test]
fn an_old_home_lies_on_a_mound_of_carried_earth() {
    let (mut land, _) = land();
    let l = &land.island;
    // Inland, so that there is ground all around to carry from.
    let inland = |i: &usize| (0..SIDE * SIDE).filter(|k| l.is_land(*k) && far(middle(*k), middle(*i)) < 20.0).count();
    let here = (0..SIDE * SIDE).filter(|i| l.is_land(*i)).max_by_key(inland).expect("land");
    let (all, was) = (l.soil.iter().sum::<f32>(), l.soil[here]);
    (0..120).for_each(|_| Ground::heap_up(&mut land, middle(here), 20));
    let (now, soil) = (land.island.soil.iter().sum::<f32>(), land.island.soil[here]);
    println!("twenty people raise it by {} m in a year; all soil {all} and {now}", soil - was);
    assert!((0.3..1.0).contains(&(soil - was)) && (all - now).abs() < 0.05 * (soil - was), "earth is carried, not made");
}
