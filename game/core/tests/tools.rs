//! One thing can be worked on with another, if its end is narrow and harder.

use aimpire_core::{
    chance::Chance,
    craft::{doings::outcome, thing::spot, tool, Kind, Thing},
    matter::{nature::*, Lump, Ways},
};

fn made(of: &[(char, Lump)], rows: &[&str]) -> Thing {
    let mut t = Thing::default();
    for (y, row) in rows.iter().rev().enumerate() {
        for (x, c) in row.chars().enumerate().filter(|(_, c)| *c != '.') {
            let k = t.number(&Kind::new(&of.iter().find(|o| o.0 == c).expect("a stuff").1, &Ways::earth()));
            t.set(spot(x, y), k, c as u8);
        }
    }
    t
}

#[test]
fn only_a_narrow_hard_end_cuts() {
    let all = [('w', wood()), ('f', flint()), ('h', hide())];
    let edge = |rows: &[&str]| tool::edge(&made(&all, rows));
    let (stone, blunt, stick) = (edge(&["ff"]), edge(&["ff", "ff", "ff"]), edge(&["www"]));
    println!("a flake {stone:?}, a lump {blunt:?}, a stick {stick:?}, hide {:?}", edge(&["hhh"]));
    assert!(stone.is_some_and(|e| e > 4.0) && blunt.is_none() && stick.is_some_and(|e| e < 2.7) && edge(&["hhh"]).is_none());
}

#[test]
fn a_flake_can_hollow_a_log_that_then_holds_water_and_a_stick_cannot() {
    let all = [('w', wood()), ('f', flint())];
    let (log, flake, stick) = (made(&all, &["wwwwww", "wwwwww", "wwwwww", "wwwwww"]), made(&all, &["ff"]), made(&all, &["www"]));
    let mut luck = Chance::new(7, "test", 0);
    let best = (0..4000).filter_map(|_| {
        let mut o = log.clone();
        tool::shape(&mut o, &flake, &mut luck).then(|| outcome(&o, 0)[0])
    });
    let (best, was) = (best.fold(0.0, f32::max), outcome(&log, 0)[0]);
    println!("water from the log {was}, hollowed {best}");
    assert!(was < 0.3 && best > 0.8);
    assert!((0..200).all(|_| !tool::shape(&mut log.clone(), &stick, &mut luck)));
}
