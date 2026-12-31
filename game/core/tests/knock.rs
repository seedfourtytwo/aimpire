//! Do levers, springs, bows and hammers come out of push, touch and joints? None of those words exist in `src/knock`.
//! The same questions, with the same sizes, are asked of the prototype in `world-lab/forces-check.js`; its answers are in brackets.

use aimpire_core::{
    chance::Chance,
    craft::{thing::spot, Kind, Thing},
    knock::{
        bend, strike,
        stuff::Stuff,
        yard::{Push, Put, Yard},
    },
    matter::{
        hands::{heat, mix, Fire},
        nature::*,
        Lump, Ways,
    },
};

/// The prototype's cells are three centimetres wide.
const SIDE: f64 = 0.03;

fn pot() -> Lump {
    heat(&clay(), Fire::CAMP, &Ways::earth()).0
}
fn copper() -> Lump {
    let coal = heat(&wood(), Fire::CAMP.shut(), &Ways::earth()).0;
    heat(&mix(&greenstone(), &coal), Fire::FURNACE.shut(), &Ways::earth()).1.expect("metal runs out")
}
fn stuff(t: &Lump) -> Stuff {
    Stuff::new(&Kind::new(t, &Ways::earth()), SIDE, &Ways::earth())
}
/// Rows written top first; a letter picks a stuff ('a' is the first) and each letter is a piece of its own.
fn grid(rows: &[&str], of: &[Stuff]) -> Vec<Put> {
    let mut put = vec![];
    for (y, row) in rows.iter().rev().enumerate() {
        for (x, c) in row.bytes().enumerate().filter(|(_, c)| *c != b'.') {
            put.push((x as i32, y as i32, of[(c - b'a') as usize % of.len()], c));
        }
    }
    put
}
fn bar(long: usize, thick: usize, of: Stuff) -> Vec<Put> {
    grid(&vec!["a".repeat(long).as_str(); thick], &[of])
}
fn fix(yard: &mut Yard, cells: impl IntoIterator<Item = usize>) {
    cells.into_iter().for_each(|c| yard.cells[c].fixed = true);
}
fn floor(yard: &mut Yard) -> f64 {
    let n = yard.cells.len();
    yard.add(&bar(11, 1, stuff(&granite())), -0.12, 0.0);
    fix(yard, n..n + 11);
    SIDE
}

#[test]
fn a_dropped_stone_falls_as_on_earth() {
    let mut y = Yard::new(SIDE);
    y.add(&bar(2, 2, stuff(&granite())), 0.0, 1.0);
    let from = y.cells[0].y;
    y.run(0.4);
    assert!((from - y.cells[0].y - 0.785).abs() < 0.01, "{}", from - y.cells[0].y);
}

#[test]
fn a_block_stays_put_until_pushed_harder_than_it_rubs() {
    let go = |share: f64| {
        let mut y = Yard::new(SIDE);
        y.add(&bar(4, 4, stuff(&granite())), 0.0, 0.0);
        let kg: f64 = y.cells.iter().map(|c| c.stuff.mass).sum();
        y.pushes.push(Push {
            cell: 0,
            fx: share * kg * 9.81,
            fy: 0.0,
        });
        let from = y.cells[0].x;
        y.run(0.4);
        y.cells[0].x - from
    };
    println!("pushed gently {:.5} m, hard {:.3} m (0.00001, 0.275)", go(0.35), go(0.9));
    assert!(go(0.35).abs() < 0.003 && go(0.9) > 0.05);
}

/// Clamp the left end of a bar and press the far end harder and harder. Newtons and metres when it breaks.
fn press(of: &Lump, long: usize, thick: usize) -> (f64, f64) {
    let mut y = Yard::new(SIDE);
    y.add(&bar(long, thick, stuff(of)), 0.0, 0.5);
    // Rows are added top to bottom of the list, each from left to right.
    let (end, rate) = (long - 1, 900.0);
    fix(&mut y, (0..thick).map(|t| t * long));
    y.run(0.01);
    let from = y.cells[end].y;
    let mut force = 0.0;
    while y.snaps.is_empty() && force < 3000.0 {
        force += rate * y.step_time();
        y.pushes = vec![Push { cell: end, fx: 0.0, fy: -force }];
        y.step();
    }
    (force, from - y.cells[end].y)
}

#[test]
fn bars_bend_and_snap_as_their_stuff_and_shape_say() {
    let (short, long, thick) = (press(&granite(), 5, 1), press(&granite(), 9, 1), press(&granite(), 9, 2));
    let (stick, fired) = (press(&wood(), 9, 1), press(&pot(), 9, 1));
    println!("granite short {short:.3?} long {long:.3?} thick {thick:.3?}; wood {stick:.3?}, fired clay {fired:.3?} (157, 69.8, 146; 98.4, 18.9)");
    assert!(short.0 / long.0 > 1.5 && short.0 / long.0 < 3.0 && thick.0 / long.0 > 1.8);
    assert!(stick.1 > long.1 * 4.0, "wood bends far before it breaks");
    assert!(fired.0 < long.0 && long.0 < stick.0);
}

#[test]
fn bent_wood_springs_back_and_bent_metal_stays_bent() {
    let go = |of: &Lump, share: f64| {
        let force = press(of, 9, 1).0 * share;
        let mut y = Yard::new(SIDE);
        y.add(&bar(9, 1, stuff(of)), 0.0, 0.5);
        fix(&mut y, [0]);
        y.run(0.05);
        let from = y.cells[8].y;
        let mut f = 0.0;
        while f < force {
            f += 1500.0 * y.step_time();
            y.pushes = vec![Push { cell: 8, fx: 0.0, fy: -f }];
            y.step();
        }
        let bent = from - y.cells[8].y;
        y.pushes.clear();
        y.run(0.25);
        let mut sum = 0.0;
        for _ in 0..1000 {
            y.step();
            sum += y.cells[8].y / 1000.0;
        }
        (bent, from - sum)
    };
    let (stick, metal) = (go(&wood(), 0.6), go(&copper(), 0.8));
    println!("bent, and left over: wood {stick:.4?}, copper {metal:.4?} (0.0706 0.0031, 0.0819 0.0754)");
    assert!(stick.1 < stick.0 * 0.15 && metal.1 > metal.0 * 0.4);
}

#[test]
fn a_plank_over_a_stone_lifts_a_weight_only_when_the_stone_is_near_the_weight() {
    let go = |arm: f64| {
        let mut y = Yard::new(SIDE);
        y.add(&grid(&["a", "a"], &[stuff(&granite())]), arm * SIDE, 0.0);
        fix(&mut y, [0, 1]);
        let plank = y.add(&bar(11, 1, stuff(&wood())), 0.0, 2.0 * SIDE + 0.0002);
        let big = y.add(&bar(2, 3, stuff(&granite())), 0.0, 3.0 * SIDE + 0.0004);
        let from = y.cells[big].y;
        y.pushes.push(Push { cell: plank + 10, fx: 0.0, fy: -5.0 });
        y.run(0.3);
        y.cells[big].y - from
    };
    println!("stone near {:.4}, far {:.4} (0.0174, -0.053)", go(2.0), go(6.0));
    assert!(go(2.0) > 0.01 && go(6.0) < 0.003);
}

#[test]
fn a_bent_stick_throws_a_pebble_and_never_with_more_than_the_hand_put_in() {
    let mut y = Yard::new(SIDE);
    y.add(&bar(10, 1, stuff(&wood())), 0.0, 0.3);
    fix(&mut y, [0, 1]);
    let pebble = y.add(&bar(1, 1, stuff(&granite())), 9.0 * SIDE, 0.3 + SIDE);
    let from = y.energy();
    let mut f = 0.0;
    while f < 60.0 {
        f += 200.0 * y.step_time();
        y.pushes = vec![Push { cell: 9, fx: 0.0, fy: -f }];
        y.step();
    }
    let (work, stored) = (y.work, y.energy() - from);
    y.pushes.clear();
    let mut fast: f64 = 0.0;
    for _ in 0..2000 {
        y.step();
        fast = fast.max(y.cells[pebble].vy);
    }
    let moving = 0.5 * y.cells[pebble].stuff.mass * fast * fast;
    println!("pebble leaves at {fast:.2} m/s with {moving:.3} J; {work:.3} J put in, {stored:.3} J stored (3.23; 0.373, 0.909)");
    assert!(fast > 1.5 && y.snaps.is_empty() && moving < work && stored < work * 1.02);
}

#[test]
fn a_dropped_pot_breaks_and_a_wooden_or_metal_one_holds() {
    let drop = |of: &Lump, high: f64| {
        let mut y = Yard::new(SIDE);
        let top = floor(&mut y);
        y.add(&grid(&["a...a", "a...a", "aaaaa"], &[stuff(of)]), 0.0, high + top);
        y.run((2.0 * high / 9.81).sqrt() + 0.1);
        y.snaps.len()
    };
    let all = [drop(&pot(), 1.6), drop(&pot(), 0.04), drop(&wood(), 1.6), drop(&copper(), 1.6)];
    println!("breaks: pot {}, set down {}, wood {}, copper {} (7, 0, 0, 0)", all[0], all[1], all[2], all[3]);
    assert!(all[0] > 0 && all[1..] == [0, 0, 0]);
}

#[test]
fn a_falling_stone_cracks_a_shell_and_falling_meat_does_not() {
    let hit = |top: &Lump| {
        let mut y = Yard::new(SIDE);
        let up = floor(&mut y);
        let under = y.add(&bar(3, 1, stuff(&shell())), 0.0, up);
        y.add(&grid(&["aaa", "aaa", ".a."], &[stuff(top)]), 0.0, 0.6);
        y.run(0.45);
        y.snaps.iter().filter(|s| (under..under + 3).contains(&s.a)).count() as f64 + y.cells[under..under + 3].iter().map(|c| c.hurt).sum::<f64>()
    };
    println!("harm to the shell: stone {:.2}, meat {:.2} (2.38, 0)", hit(&granite()), hit(&meat()));
    assert!(hit(&granite()) > 0.5 && hit(&meat()) < 0.1);
}

#[test]
fn a_glued_stick_comes_apart_at_the_glue_and_pieces_without_glue_do_not_hold() {
    let coal = heat(&wood(), Fire::CAMP.shut(), &Ways::earth()).0;
    let glue = stuff(&mix(&resin(), &coal.scale(0.3 / coal.dry())));
    let mut y = Yard::new(SIDE);
    y.add(&grid(&["aaabccc"], &[stuff(&wood()), glue, stuff(&wood())]), 0.0, 0.5);
    fix(&mut y, [0]);
    let mut f = 0.0;
    while y.snaps.is_empty() && f < 5000.0 {
        f += 3000.0 * y.step_time();
        y.pushes = vec![Push { cell: 6, fx: f, fy: 0.0 }];
        y.step();
    }
    println!("comes apart at {f:.0} N (122): {:?}", y.snaps);
    assert!(f > 20.0 && !y.snaps[0].broke);
    let mut y = Yard::new(SIDE);
    y.add(&grid(&["aaaabbbb"], &[stuff(&granite()), stuff(&granite())]), 0.0, 0.5);
    assert_eq!(y.joints.len(), 6);
}

#[test]
fn random_heaps_never_make_energy_or_fly_apart() {
    let all = [granite(), flint(), wood(), reed(), clay(), pot(), copper(), meat(), shell()].map(|t| stuff(&t));
    let mut luck = Chance::new(5, "heaps", 0);
    for heap in 0..12 {
        let mut y = Yard::new(SIDE);
        for n in 0..3 {
            let of = [0; 3].map(|_| all[luck.below(all.len())]);
            let (mut x, mut h, mut put) = (5i32, 0i32, Vec::<Put>::new());
            for q in 0..14 {
                if !put.iter().any(|p| (p.0, p.1) == (x, h)) {
                    put.push((x, h, of[luck.below(3)], q / 5));
                }
                if luck.unit() < 0.5 {
                    x = (x + if luck.unit() < 0.5 { 1 } else { -1 }).clamp(0, 10);
                } else {
                    h = (h + 1).min(10);
                }
            }
            y.add(&put, f64::from(luck.unit()) * 0.1, f64::from(n) * 0.36 + 0.01);
        }
        let from = y.energy();
        for _ in 0..20 {
            y.run(0.03);
            assert!(y.energy() - from < 0.5, "heap {heap} gained {}", y.energy() - from);
        }
        assert!(y.cells.iter().all(|c| c.vx.abs() + c.vy.abs() < 60.0 && c.x.is_finite()), "heap {heap}");
    }
}

/// The same drawing as a thing people hold, with cells of ten centimetres.
fn thing(of: &Lump, rows: &[&str]) -> Thing {
    let mut t = Thing::default();
    let k = t.number(&Kind::new(of, &Ways::earth()));
    for (y, row) in rows.iter().rev().enumerate() {
        row.bytes().enumerate().filter(|(_, c)| *c != b'.').for_each(|(x, c)| t.set(spot(x, y), k, c));
    }
    t
}
fn draw(t: &Thing) -> String {
    let rows = (0..11)
        .rev()
        .map(|y| (0..11).map(|x| if t.full(spot(x, y)) { (b'a' + t.piece[spot(x, y)] - 1) as char } else { '.' }).collect::<String>());
    rows.filter(|r| r.contains(|c| c != '.')).collect::<Vec<_>>().join("\n")
}

#[test]
fn striking_things_people_hold_gives_back_the_pieces() {
    let ways = Ways::earth();
    let bowl = ["a...a", "a...a", "aaaaa"];
    let stone = thing(&granite(), &["aa", "aa"]);
    let start = std::time::Instant::now();
    let fall = |of: &Lump, speed: f64| strike(&thing(of, &bowl), None, speed, &ways);
    let (clay, slow, wooden) = (fall(&pot(), 5.0), fall(&pot(), 0.3), fall(&wood(), 5.0));
    println!("{:.2} ms for one knock", start.elapsed().as_secs_f64() * 1000.0 / 3.0);
    println!("pot dropped: {} parts, set down {}, wooden {}", clay.it.len(), slow.it.len(), wooden.it.len());
    clay.it.iter().for_each(|t| println!("{}\n", draw(t)));
    assert!(clay.it.len() > 1 && slow.it.len() == 1 && wooden.it.len() == 1);
    assert_eq!(wooden.it[0].cells(), 9);
    let hit = strike(&stone, Some(&thing(&shell(), &["aaaaa"])), 6.0, &ways);
    println!("stone on shell: stone in {}, shell in {}", hit.it.len(), hit.other.len());
    assert!(hit.other.len() > 1 && hit.it.len() == 1);
    // Every part is whole by itself, and nothing appears from nowhere.
    assert!(hit.other.iter().map(Thing::cells).sum::<usize>() <= 5);
}

#[test]
fn metal_bends_into_a_corner_more_easily_when_hot_and_brittle_things_snap() {
    let ways = Ways::earth();
    let ell = |of: &Lump, force: f64| {
        let left = bend(&thing(of, &["aaaaaaaaa"]), 0, 8, force, &ways);
        (left.snaps, draw(&left.it[0]).lines().count() > 1, left.it[0].cells())
    };
    let hot = Lump { heat: 700.0, ..copper() };
    let first = |of: &Lump| (1..=60).map(|f| f64::from(f) * 50.0).find(|f| ell(of, *f).1);
    println!("bends at: cold {:?} N, hot {:?} N; fired clay {:?}", first(&copper()), first(&hot), first(&pot()));
    let (cold, warm) = (first(&copper()).expect("copper bends"), first(&hot).expect("hot copper bends"));
    assert!(warm < cold * 0.8 && first(&pot()).is_none());
    assert_eq!((ell(&copper(), cold).0, ell(&copper(), cold).2), (0, 9), "bent, not broken, and all of it still there");
}
