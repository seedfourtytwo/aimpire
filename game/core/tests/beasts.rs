//! Do herds and hunters last by themselves, and do they answer to what happens to the land?

use aimpire_core::{
    beasts::{remains::*, Remains, Tally, Wild, KINDS, MOMENT},
    land::Land,
    matter::{feel, Ways},
    part::{Part, Shared},
    weather::{Dials, DAY_STEPS, YEAR},
    Deed, World,
};

/// Only the land and its animals, without stones, so decades are quick.
fn live(land: &mut Land, days: u32, mut each: impl FnMut(&Land)) {
    for _ in 0..days {
        land.pass_day();
        for m in 0..DAY_STEPS / MOMENT {
            Wild.turn(&mut Shared { step: m * MOMENT, land });
        }
        each(land);
    }
}

struct Seen {
    /// The usual number of each kind, and the share of days it was there at all.
    usual: [f32; 4],
    there: [f32; 4],
    tally: Tally,
    plants: f32,
    lost: f32,
}

fn years(seed: u64, dials: Dials, years: u32, change: impl Fn(&mut Land)) -> Seen {
    let mut land = Land::new(seed, dials);
    change(&mut land);
    let soil = land.island.soil.iter().sum::<f32>();
    let days = (years * YEAR) as f32;
    let (mut usual, mut there, mut plants) = ([0.0; 4], [0.0; 4], 0.0);
    live(&mut land, years * YEAR, |l| {
        for k in 0..4 {
            let n = l.beasts.count(k) as f32;
            usual[k] += n / days;
            there[k] += f32::from(u8::from(n > 0.0)) / days;
        }
        plants += l.island.order.iter().map(|i| l.island.plant[*i as usize]).sum::<f32>() / l.island.order.len() as f32 / days;
        assert!(l.beasts.all.iter().all(|b| b.x.is_finite() && b.fat.is_finite() && b.kg > 0.0));
    });
    Seen {
        usual,
        there,
        tally: land.beasts.tally,
        plants,
        lost: 1.0 - land.island.soil.iter().sum::<f32>() / soil,
    }
}

#[test]
fn herds_and_hunters_last_for_decades() {
    let start = std::time::Instant::now();
    let seen: Vec<Seen> = std::thread::scope(|s| {
        let runs: Vec<_> = (0..8).map(|seed| s.spawn(move || years(seed, Dials::default(), 20, |_| {}))).collect();
        runs.into_iter().map(|r| r.join().unwrap()).collect()
    });
    for (i, s) in seen.iter().enumerate() {
        println!(
            "island {i}: usual {:.0?}, there {:.2?}, plants {:.2}, soil lost {:.2}, {:?}",
            s.usual, s.there, s.plants, s.lost, s.tally
        );
    }
    println!("{:.1} s", start.elapsed().as_secs_f32());
    let mean = |k: usize| seen.iter().map(|s| s.there[k]).sum::<f32>() / seen.len() as f32;
    for (k, kind) in KINDS.iter().enumerate() {
        println!("{} there {:.2} of the time", kind.name, mean(k));
        assert!(mean(k) > 0.6, "{} is there {:.2} of the time", kind.name, mean(k));
    }
    let mut lost: Vec<f32> = seen.iter().map(|s| s.lost).collect();
    lost.sort_by(f32::total_cmp);
    assert!(lost[4] < 0.27 && seen.iter().all(|s| s.plants > 0.15), "grazing must not ruin the land");
}

/// The usual numbers over eight islands, when one thing is changed.
fn usual(dials: Dials, span: u32, change: impl Fn(&mut Land) + Sync) -> ([f32; 4], Tally, f32) {
    let seen: Vec<Seen> = std::thread::scope(|s| {
        let runs: Vec<_> = (20..28)
            .map(|seed| {
                s.spawn({
                    let change = &change;
                    move || years(seed, dials, span, change)
                })
            })
            .collect();
        runs.into_iter().map(|r| r.join().unwrap()).collect()
    });
    let n = seen.len() as f32;
    let mut tally = Tally::default();
    seen.iter().for_each(|s| {
        tally.starved += s.tally.starved;
        tally.caught += s.tally.caught;
        tally.burnt += s.tally.burnt;
    });
    (
        std::array::from_fn(|k| seen.iter().map(|s| s.usual[k]).sum::<f32>() / n),
        tally,
        seen.iter().map(|s| s.plants).sum::<f32>() / n,
    )
}

/// They used to eat the land bare within three years, and then the deer were gone.
#[test]
fn grazing_leaves_enough_to_grow_again() {
    let all: Vec<([f32; 2], [usize; 4])> = std::thread::scope(|s| {
        let runs: Vec<_> = (0..16)
            .map(|k| {
                s.spawn(move || {
                    let mut land = Land::new((k + 200) * 7919 + 1, Dials::default());
                    let plants = |l: &Land| l.island.plant.iter().sum::<f32>();
                    // The same day of spring, three years apart.
                    live(&mut land, 20, |_| {});
                    let before = plants(&land);
                    live(&mut land, 3 * YEAR, |_| {});
                    ([before, plants(&land)], std::array::from_fn(|k| land.beasts.count(k)))
                })
            })
            .collect();
        runs.into_iter().map(|r| r.join().unwrap()).collect()
    });
    let [before, after] = [0, 1].map(|n| all.iter().map(|a| a.0[n]).sum::<f32>());
    println!("plants {before:.0}, three years later {after:.0}; animals {:?}", all.iter().map(|a| a.1).collect::<Vec<_>>());
    assert!(after > before * 0.82, "plants went from {before} to {after}");
    for (k, kind) in KINDS.iter().enumerate() {
        let on = all.iter().filter(|a| a.1[k] > 0).count();
        assert!(on >= 12, "{} live on {on} of 16 lands", kind.name);
    }
}

#[test]
fn numbers_answer_to_hunters_drought_and_empty_land() {
    let earth = Dials::default();
    let more_wolves = |l: &mut Land| (0..16).for_each(|n| l.beasts.put(3, l.island.order[n * 25] as usize, 300.0));
    let plain = usual(earth, 6, |_| {});
    let wolves = usual(earth, 6, more_wolves);
    let dry = usual(Dials { rain: 0.45, ..earth }, 6, |_| {});
    let empty = usual(earth, 6, |l| l.beasts.all.clear());
    for (name, u) in [("like Earth", &plain), ("many wolves at first", &wolves), ("dry", &dry), ("no animals at first", &empty)] {
        println!("{name}: {:.1?}, starved {}, caught {}, plants {:.2}", u.0, u.1.starved, u.1.caught, u.2);
    }
    let grazers = |u: &([f32; 4], Tally, f32)| u.0[..3].iter().zip(&KINDS).map(|(n, k)| n * k.kg).sum::<f32>();
    assert!(grazers(&wolves) < grazers(&plain), "more hunters, fewer grazers");
    // For each one alive: with many hunters there are soon few left to catch.
    let risk = |u: &([f32; 4], Tally, f32)| u.1.caught as f32 / u.0[..3].iter().sum::<f32>();
    assert!(risk(&wolves) > risk(&plain), "more hunters, more danger");
    assert!(grazers(&dry) < grazers(&plain), "less rain, fewer grazers");
    assert!(empty.2 > plain.2, "ungrazed land is greener");
    assert!(empty.0.iter().sum::<f32>() > 0.5, "an empty island is found again");
}

#[test]
fn meat_rots_and_bones_stay() {
    let mut land = Land::new(3, Dials::default());
    land.beasts.all.clear();
    let at = land.island.order[400] as usize;
    land.beasts.put(1, at, 300.0);
    let b = land.beasts.all[0].clone();
    assert_eq!(land.beasts.strike(b.x, b.z, 1.0), 1);
    let kg = |r: &Remains| [MEAT, FAT, HIDE, BONE].map(|p| r.kg(p));
    let (fresh, soft) = (kg(&land.beasts.remains[0]), land.beasts.remains[0].of[MEAT]);
    let harm = |l: &Land| feel(&l.beasts.remains[0].of[MEAT], &Ways::earth()).harm;
    println!("fresh {fresh:.1?} kg, harm {:.2}", harm(&land));
    assert!(land.matter_at(aimpire_core::beasts::cell(b.x, b.z)).contains(&soft));
    land.beasts.all.clear();
    for days in [3, 7, 20, 60] {
        live(&mut land, days, |_| {});
        if let Some(r) = land.beasts.remains.first() {
            println!("later {:.1?} kg, harm {:.2}", kg(r), harm(&land));
        }
    }
    let old = kg(land.beasts.remains.first().expect("bones are still there"));
    assert!(old[MEAT] < fresh[MEAT] * 0.35 && old[BONE] > fresh[BONE] * 0.6);
}

#[test]
fn a_falling_stone_kills_what_it_hits() {
    let mut world = World::new(9);
    for _ in 0..40 {
        let Some(b) = world.land.beasts.all.iter().max_by(|a, b| a.kg.total_cmp(&b.kg)).cloned() else {
            break;
        };
        world.act(Deed::Stone {
            at: [(b.x * 1000.0) as i32, (world.land.height(b.x, b.z) * 1000.0) as i32 + 7000, (b.z * 1000.0) as i32],
        });
        (0..120).for_each(|_| world.pass());
        if world.land.beasts.tally.struck > 0 {
            break;
        }
    }
    println!("{:?}", world.land.beasts.tally);
    assert!(world.land.beasts.tally.struck > 0 && !world.land.beasts.remains.is_empty());
}

/// A hunt makes those nearby shy, and after some weeks without one they are calm again.
#[test]
fn animals_learn_whom_to_fear() {
    let mut land = Land::new(3, Dials::default());
    let b = land.beasts.all[30].clone();
    let fear = |l: &Land| l.beasts.all.iter().find(|o| o.id == b.id).map(|o| o.wary);
    land.beasts.alarm(b.x + 200.0, b.z, true);
    assert_eq!(fear(&land), Some(b.wary), "too far off to notice");
    (0..3).for_each(|_| land.beasts.alarm(b.x, b.z, true));
    let shy = fear(&land).expect("alive");
    live(&mut land, 30, |_| {});
    let usual = land.beasts.all.iter().map(|o| o.wary).sum::<f32>() / land.beasts.all.len() as f32;
    println!("{} before, {shy} after hunts, {usual} on average a month later", b.wary);
    assert!(shy > 0.9 && usual < b.wary);
}

/// Every one used to walk right up to the nearest of its kind, so herds stood on one spot.
#[test]
fn a_herd_keeps_some_room() {
    let (mut all, mut touching) = (0, 0);
    for seed in 1..=12 {
        let mut land = Land::new(seed, Dials::default());
        live(&mut land, 10, |_| ());
        let deer: Vec<_> = land.beasts.all.iter().filter(|b| b.kind == 1).collect();
        all += deer.len();
        touching += deer.iter().filter(|b| deer.iter().any(|o| o.id != b.id && (o.x - b.x).hypot(o.z - b.z) < 1.0)).count();
    }
    assert!(touching * 10 < all, "{touching} of {all} deer stand on top of each other");
}

/// Without people all may be well while deer starve wherever somebody lives: people scare them and wear the land short.
#[test]
fn deer_do_not_starve_beside_people() {
    let live = |seed: u64| {
        let mut w = aimpire_core::World::new(seed);
        (0..80 * DAY_STEPS).for_each(|_| w.pass());
        (w.land.beasts.count(1), w.land.beasts.tally.starved)
    };
    let lands: Vec<(usize, u32)> = std::thread::scope(|s| {
        // Some lands rise without deer, so only those that had enough of them from the start can tell.
        let many = |seed: &u64| Land::wild(*seed, Dials::default()).island.nature.animals[1] > 0.9;
        let hands: Vec<_> = (200..).map(|k| k * 7919 + 1).filter(many).take(8).map(|seed| s.spawn(move || live(seed))).collect();
        hands.into_iter().map(|h| h.join().expect("a land")).collect()
    });
    println!("deer left and animals starved, land by land: {lands:?}");
    assert!(lands.iter().filter(|l| l.0 >= 8).count() >= 7);
    // A land may rise with more animals than it can feed, and then some starve at first. That is one land, not all of them.
    assert!(lands.iter().filter(|l| l.1 < 8).count() >= 7);
}
