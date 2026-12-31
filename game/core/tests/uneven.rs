//! Places must differ, or tribes stay alike: different things lie about, and ridges and water keep places apart.

use aimpire_core::{
    land::Land,
    matter::nature,
    weather::{Dials, SIDE},
};
use std::collections::BTreeSet;

/// One letter a cell, for looking at: `SHOW=1 cargo test -p aimpire-core --test uneven -- --nocapture`.
fn letter(l: &Land, i: usize) -> char {
    let o = &l.island;
    match () {
        _ if !o.is_land(i) => ' ',
        _ if o.snow[i] > 0.05 => '*',
        _ if o.pool[i] > 0.3 => '~',
        _ if o.rock[i] > 8.0 => '^',
        _ if o.plant[i] > 0.55 => 'T',
        _ if o.plant[i] > 0.25 => '"',
        _ if o.sandy[i] > 0.7 => '.',
        _ => ',',
    }
}

/// The four quarters of an island, by what can be found in them today.
fn quarters(l: &Land) -> Vec<BTreeSet<&'static str>> {
    let mut all = vec![BTreeSet::new(); 4];
    for i in 0..SIDE * SIDE {
        let q = usize::from(i % SIDE >= SIDE / 2) + 2 * usize::from(i / SIDE >= SIDE / 2);
        all[q].extend(l.island.lies(i));
    }
    all
}

#[test]
fn every_island_has_many_things_but_no_quarter_has_all() {
    let (mut kinds, mut lacks, mut land_share) = (0, 0, 0.0);
    for seed in 0..12 {
        let mut l = Land::new(seed, Dials::default());
        (0..50).for_each(|_| l.pass_day());
        if std::env::var("SHOW").is_ok() && seed < 4 {
            println!("island {seed}");
            (0..SIDE).for_each(|y| println!("{}", (0..SIDE).map(|x| letter(&l, y * SIDE + x)).collect::<String>()));
        }
        let q = quarters(&l);
        let all: BTreeSet<_> = q.iter().flatten().collect();
        let each: Vec<usize> = q.iter().map(|q| all.len() - q.len()).collect();
        println!("island {seed}: {:?}; missing in the quarters {each:?}", all);
        kinds += all.len();
        lacks += each.iter().sum::<usize>();
        land_share += l.island.order.len() as f32 / (SIDE * SIDE) as f32 / 12.0;
        assert!(all.contains(&"wood") && all.iter().all(|n| nature::ALL.iter().any(|m| m.0 == **n)));
    }
    println!(
        "kinds an island: {:.1}, missing in a quarter: {:.1}, share of land {land_share:.2}",
        kinds as f32 / 12.0,
        lacks as f32 / 48.0
    );
    assert!(kinds >= 12 * 8 && lacks >= 48);
}
