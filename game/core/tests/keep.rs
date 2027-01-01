//! Keeping food: cold and dryness keep it, and what a thing does for it follows from its cells.

use aimpire_core::{
    craft::{
        keep::{holds, spoils},
        thing::spot,
        Kind, Thing,
    },
    matter::{hands, nature::*, Lump, Ways},
};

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
fn what_keeps_food_depends_on_the_weather_and_the_thing() {
    let clay = hands::heat(&clay(), hands::Fire::CAMP, &Ways::earth()).0;
    let things = [
        ("bare ground", Thing::default()),
        ("a stick", made(&wood(), &["aaaaa"])),
        ("a pot", made(&clay, &["a...a", "a...a", "aaaaa"])),
        ("a pot with a lid", made(&clay, &["bbbbb", "a...a", "a...a", "aaaaa"])),
        ("a rack", made(&wood(), &["aaaaaa", "a....a", "a....a"])),
        ("a rack under a roof", made(&wood(), &["aaaaaa", "a....a", "aaaaaa", "a....a", "a....a"])),
        ("a mat of reeds", made(&reed(), &["aaaaaa"])),
        ("a slab of salt", made(&salt(), &["aaaaaa"])),
    ];
    // Warm and dry, warm and raining on wet ground, autumn, frost.
    let weather = [(20.0, 0.0, 0.3), (20.0, 0.8, 0.9), (8.0, 0.2, 0.7), (-2.0, 0.0, 0.6)];
    let rates: Vec<[f32; 4]> = things.iter().map(|(_, t)| weather.map(|(h, r, g)| spoils(t, h, r, g))).collect();
    for ((name, t), r) in things.iter().zip(&rates) {
        println!(
            "{name:20} holds {:.1}, goes bad in a day: dry {:.3}, rain {:.3}, autumn {:.3}, frost {:.3}",
            holds(t),
            r[0],
            r[1],
            r[2],
            r[3]
        );
    }
    let [bare, _, pot, lid, rack, roofed, _, salted] = rates[..] else { panic!() };
    assert!(
        rates.iter().all(|r| r[3] < r[2] && r[2] < r[1] && r[0] <= r[1] && r[3] > 0.0),
        "cold and dryness keep food, but nothing keeps it for ever"
    );
    assert!(bare[1] > 0.3 && holds(&things[0].1) <= 2.0, "bare ground is bad at it");
    assert!(lid[1] < pot[1] * 0.8 && roofed[1] < rack[1] * 0.8, "a roof helps in the rain");
    assert!(rack[0] < bare[0] * 0.8, "raised food dries and is harder to get at");
    assert!(lid[1] / roofed[1] < lid[0] / roofed[0] * 0.8, "being shut counts for more in the rain than when wind can dry");
    assert!(salted[0] < bare[0] * 0.5, "salt keeps food");
    assert!(things[2..5].iter().all(|(_, t)| holds(t) > holds(&things[0].1)));
    // A slope, so that a little better shape already shows: heap, pot, rack, rack under a roof.
    assert!(pot[2] < bare[2] * 0.6 && rack[2] < pot[2] * 0.7 && roofed[2] < rack[2] * 0.8 && lid[2] < 0.03);
}
