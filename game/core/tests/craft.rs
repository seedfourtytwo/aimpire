//! Real matter behind the minds' door: does a thing behave, and are brains still worth having in this world?

use aimpire_core::{
    chance::Chance,
    craft::{doings::outcome, thing::spot, Bodies, Kind, Place, Thing},
    matter::{hands, nature::*, Lump, Ways},
    minds::{body::Body, Habits, Minds},
};
use std::fmt::Write;
use std::sync::atomic::{AtomicU64, Ordering};

fn place() -> Place {
    Place::new(Ways::earth(), &[wood(), reed(), granite(), flint(), clay(), bone(), resin(), berry(), chalk(), greenstone()])
}

/// Rows written top first; every letter is a piece of its own, all of the same stuff.
fn made(of: &Lump, rows: &[&str]) -> Thing {
    let mut t = Thing::default();
    let k = t.number(&Kind::new(of, &Ways::earth()));
    for (y, row) in rows.iter().rev().enumerate() {
        row.bytes().enumerate().filter(|(_, c)| *c != b'.').for_each(|(x, c)| t.set(spot(x, y), k, c));
    }
    t
}

#[test]
fn a_fired_pot_carries_water_and_a_mud_pot_falls_apart_in_it() {
    let pot = |of: &Lump| outcome(&made(of, &["a...a", "a...a", "aaaaa"]), 0)[0];
    let fired = hands::heat(&clay(), hands::Fire::CAMP, &Ways::earth()).0;
    let dried = hands::heat(&clay(), hands::Fire::SUN, &Ways::earth()).0;
    println!("water carried: fired {}, sun dried {}, reeds {}", pot(&fired), pot(&dried), pot(&reed()));
    assert!(pot(&fired) > 1.0 && pot(&dried) < 0.35 && pot(&reed()) < 0.35);
}

#[test]
fn a_loose_roof_falls_and_a_carried_one_holds() {
    let warm = |rows: &[&str]| outcome(&made(&wood(), rows), 1)[2];
    let (held, floating) = (warm(&["cccccc", "a....b", "a....b", "a....b"]), warm(&["..cc..", "a....b", "a....b", "a....b"]));
    println!("roof on posts {held}, roof on nothing {floating}");
    assert!(held > 1.0 && held > floating + 0.8);
}

#[test]
fn a_roof_with_all_its_weight_beside_its_only_foot_tips_over() {
    let warm = |rows: &[&str]| outcome(&made(&wood(), rows), 1)[2];
    let (one, two) = (warm(&["aaaaaaaa", "a.......", "a.......", "a......."]), warm(&["aaaaaaaa", "a......a", "a......a", "a......a"]));
    println!("roof on one foot {one}, on two {two}");
    assert!(one == 0.0 && two > 1.0);
}

#[test]
fn a_bigger_trap_or_pot_gives_more_but_never_without_end() {
    let box_of = |side: usize| {
        let mut rows = vec![format!("a{}a", ".".repeat(side)); side];
        rows.push("a".repeat(side + 2));
        rows
    };
    let gives = |of: &Lump, side: usize, doing: usize| {
        let rows = box_of(side);
        outcome(&made(of, &rows.iter().map(String::as_str).collect::<Vec<_>>()), doing).into_iter().fold(0.0, f32::max)
    };
    for (of, doing, most) in [(reed(), 6, 3.12), (wood(), 0, 3.8)] {
        let all: Vec<f32> = [1, 2, 3, 8].iter().map(|side| gives(&of, *side, doing)).collect();
        println!("doing {doing}: {all:?}");
        assert!(all[0] < all[1] && all[1] < all[2] && all[3] < most);
    }
}

#[test]
fn a_hide_around_the_shoulders_keeps_warm_and_stones_or_strips_do_not() {
    let sheet = |of: &Lump| outcome(&made(of, &["aaaa", "aaaa", "aaaa", "aaaa"]), 9)[2];
    let strip = outcome(&made(&hide(), &["aaaaaaaa"]), 9)[2];
    println!(
        "warm: hide {}, reeds {}, wood {}, granite {}, a strip of hide {strip}",
        sheet(&hide()),
        sheet(&reed()),
        sheet(&wood()),
        sheet(&granite())
    );
    assert!(sheet(&hide()) > 1.2 && sheet(&hide()) > sheet(&reed()) * 1.5);
    assert!(sheet(&granite()) < 0.0 && strip < sheet(&hide()) * 0.6);
}

#[test]
fn what_hangs_on_nothing_falls() {
    let mut t = made(&wood(), &["b..c.", "b....", ".....", "aa...", "a...."]);
    t.fall();
    assert_eq!(t, made(&wood(), &[".....", "b....", "b....", "aa...", "a..c."]));
}

#[test]
fn a_heap_of_wood_can_be_climbed_and_a_heap_of_berries_cannot() {
    let up = |of: &Lump| outcome(&made(of, &["...ff", "..def", "abcde"]), 5)[1];
    println!("climbing wood {}, berries {}", up(&wood()), up(&berry()));
    assert!(up(&wood()) > 0.8 && up(&berry()) < 0.3);
}

#[test]
fn a_thing_never_gets_more_stuffs_than_it_can_hold_and_every_cell_has_one() {
    let (place, mut luck) = (place(), Chance::new(3, "test", 0));
    let bodies = Bodies::new(place);
    let mut last = bodies.nothing();
    for _ in 0..300 {
        let mut t = bodies.nothing();
        for _ in 0..40 {
            bodies.change(&mut t, Some(&last), 0, &mut luck);
            assert!((0..121).all(|i| t.full(i) == t.at(i).is_some()), "{:?} {:?}", t.stuff, t.kinds.len());
            assert!(t.kinds.iter().all(|k| k.weight.is_finite() && k.pull.is_finite()));
        }
        last = t;
    }
}

/// The best eight people have after 9,000 tries: one row per tribe, one number per doing.
fn tribes(count: u64, blind: bool) -> Vec<Vec<f32>> {
    let next = AtomicU64::new(0);
    let run = |seed: u64| {
        let mut bodies = Bodies::new(place());
        let mut minds = Minds::new(seed, Habits { blind, ..Habits::default() });
        let mut luck = Chance::new(seed, "tribe", 0);
        (0..8).for_each(|_| {
            minds.birth(0, None, &bodies);
        });
        for step in 1..=9000u64 {
            let mut any = || minds.people[luck.below(minds.people.len())].id;
            let (who, watchers, old, elder) = (any(), [any(), any()], any(), any());
            minds.act(step, who, &watchers, &mut bodies);
            if step % 500 == 0 {
                minds.birth(step, Some(elder), &bodies);
                minds.death(old);
            }
        }
        if std::env::var("SHOW").is_ok_and(|v| v == "all" || seed == 1) {
            print!("{}", show(&minds, &bodies));
        }
        (0..bodies.doings()).map(|d| minds.people.iter().map(|p| p.best(d)).fold(0.0, f32::max)).collect::<Vec<f32>>()
    };
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
    let mut rows: Vec<(u64, Vec<f32>)> = std::thread::scope(|s| {
        let work = || {
            std::iter::repeat_with(|| next.fetch_add(1, Ordering::Relaxed))
                .take_while(|i| *i < count)
                .map(|i| (i, run(i + 1)))
                .collect::<Vec<_>>()
        };
        let hands: Vec<_> = (0..workers).map(|_| s.spawn(work)).collect();
        hands.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    rows.sort_by_key(|r| r.0);
    rows.into_iter().map(|r| r.1).collect()
}

fn show(minds: &Minds<Thing>, bodies: &Bodies) -> String {
    let mut out = String::new();
    for d in 0..bodies.doings() {
        let Some(best) = minds.people.iter().filter_map(|p| p.known[d].first()).max_by(|a, b| a.worth().total_cmp(&b.worth())) else {
            continue;
        };
        let t = &minds.works[&best.work].thing;
        let _ = writeln!(out, "doing {d}, worth {:.2}", best.worth());
        for y in (0..11).rev().filter(|y| (0..11).any(|x| t.full(spot(x, *y)))) {
            let _ = writeln!(
                out,
                "  {}",
                (0..11).map(|x| if t.full(spot(x, y)) { (b'a' + t.stuff[spot(x, y)] - 1) as char } else { '.' }).collect::<String>()
            );
        }
        for (i, k) in t.kinds.iter().enumerate() {
            let near = ALL.iter().min_by(|a, b| off(&a.1(), &k.lump).total_cmp(&off(&b.1(), &k.lump))).unwrap();
            let _ = writeln!(
                out,
                "  {} most like {} (off {:.2}) pull {:.1} hard {:.1} leaks {}",
                (b'a' + i as u8) as char,
                near.0,
                off(&near.1(), &k.lump),
                k.pull,
                k.hard,
                k.leaks
            );
        }
    }
    out
}
fn off(a: &Lump, b: &Lump) -> f64 {
    a.of.iter().zip(&b.of).map(|(x, y)| (x / a.dry().max(1e-9) - y / b.dry().max(1e-9)).abs()).sum()
}

#[test]
fn brains_beat_blind_luck_with_real_matter_too() {
    let mean = |rows: &[Vec<f32>]| rows.iter().flatten().sum::<f32>() / rows.len() as f32;
    let count = std::env::var("TRIBES").ok().and_then(|n| n.parse().ok()).unwrap_or(24);
    let start = std::time::Instant::now();
    let (brains, blind) = (tribes(count, false), tribes(count, true));
    for (name, rows) in [("brains", &brains), ("blind", &blind)] {
        let each: Vec<String> = (0..rows[0].len()).map(|d| format!("{:.2}", rows.iter().map(|r| r[d]).sum::<f32>() / rows.len() as f32)).collect();
        let spread = (rows.iter().map(|r| (r.iter().sum::<f32>() - mean(rows)).powi(2)).sum::<f32>() / (count - 1) as f32 / count as f32).sqrt();
        println!("{name:7} {:.2} give or take {spread:.2} | {}", mean(rows), each.join(" "));
    }
    println!("{:.1} s for all tribes of 9,000 tries", start.elapsed().as_secs_f32());
    // With 48 tribes each (TRIBES=48) it is 12.9 against 11.4, give or take 0.2. The 17.5 against 13.0 of before was partly a mistake
    // of nature: a bigger trap gave more fish without end, and brains found that out sooner.
    assert!(mean(&brains) > mean(&blind), "brains {} blind {}", mean(&brains), mean(&blind));
}
