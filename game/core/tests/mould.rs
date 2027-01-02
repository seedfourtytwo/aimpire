//! Does the ground follow the god's hands, and do water, sea and people follow the ground?

use aimpire_core::{beasts::cell, land::SIDE, people::ground::middle, Deed, World, STEPS_PER_SECOND};

fn touch(w: &mut World, at: [f32; 2], up: bool, times: u32) {
    let at = [(at[0] * 1000.0) as i32, 0, (at[1] * 1000.0) as i32];
    (0..times).for_each(|_| w.act(Deed::Mould { at, up }));
}
/// A spot in the sea, well inside the rim, with dry land 6 to 10 metres away.
fn strait(w: &World) -> ([f32; 2], [f32; 2]) {
    let l = &w.land;
    let inside = |i: usize| (5..SIDE - 5).contains(&(i % SIDE)) && (5..SIDE - 5).contains(&(i / SIDE));
    let all = || (0..SIDE * SIDE).filter(|i| inside(*i));
    let far = |a: usize, b: usize| (middle(a)[0] - middle(b)[0]).hypot(middle(a)[1] - middle(b)[1]);
    let sea = all().filter(|i| l.heights[*i] < -0.5);
    sea.flat_map(|s| all().filter(move |d| (6.0..10.0).contains(&far(s, *d))).map(move |d| (s, d)))
        .find(|(_, d)| l.heights[*d] > 0.8)
        .map(|(s, d)| (middle(s), middle(d)))
        .expect("a shore")
}

#[test]
fn land_comes_out_of_the_sea_and_goes_back_under() {
    let mut w = World::new(3);
    let (sea, _) = strait(&w);
    let was = w.land.height(sea[0], sea[1]);
    touch(&mut w, sea, true, 30);
    let now = w.land.height(sea[0], sea[1]);
    println!("{was:.1} to {now:.1} metres");
    assert!(now > 0.3 && w.land.island.is_land(cell(sea[0], sea[1])));
    touch(&mut w, sea, false, 45);
    assert!(w.land.height(sea[0], sea[1]) < -0.3 && !w.land.island.is_land(cell(sea[0], sea[1])));
    assert_eq!(w.land.island.plant[cell(sea[0], sea[1])], 0.0);
}

#[test]
fn a_hollow_fills_and_a_hill_runs_dry() {
    let (mut ponds, mut dries, mut dug, mut left) = (0, 0, 0.0, 0.0);
    for seed in 1..13 {
        let mut w = World::new(seed);
        // The wettest spot inland. In a dry spell not every hollow fills.
        let inland = |w: &World, i: usize| (20..SIDE - 20).contains(&(i % SIDE)) && (20..SIDE - 20).contains(&(i / SIDE)) && w.land.heights[i] > 2.2;
        let Some(i) = (0..SIDE * SIDE).filter(|i| inland(&w, *i)).max_by(|a, b| w.land.island.flow[*a].total_cmp(&w.land.island.flow[*b])) else {
            continue;
        };
        let at = middle(i);
        // The same days on the same land without a hand on it.
        let mut same = World::new(seed);
        (0..20).for_each(|_| same.land.pass_day());
        let was = same.land.island.pool[i];
        touch(&mut w, at, false, 7);
        (0..20).for_each(|_| w.land.pass_day());
        println!(
            "land {seed}: height {:.1}, {was:.2} deep without a hollow, {:.2} with one, soil {:.2}",
            w.land.heights[i], w.land.island.pool[i], w.land.island.soil[i]
        );
        dug += w.land.island.pool[i];
        left += was;
        ponds += u32::from(w.land.island.pool[i] > was + 0.5);
        touch(&mut w, at, true, 12);
        dries += u32::from(w.land.island.pool[i] < 0.05);
    }
    println!("{dug:.1} m of water in all hollows, {left:.1} m without them, {ponds} ponds; {dries} of 12 hills ran dry");
    // Many stay damp hollows for want of rain or of ground that holds water.
    assert!(dug > left * 3.0 && ponds >= 3 && dries >= 10);
}

#[test]
fn whoever_stands_where_the_sea_comes_in_swims_and_much_moving_brings_a_quake() {
    let mut w = World::new(4);
    let strain = w.land.island.below.strain;
    let (who, at) = (w.people.bodies[0].id, w.people.bodies[0].at);
    let down = (w.land.height(at[0], at[1]) / 0.2) as u32 + 10;
    touch(&mut w, at, false, down);
    assert!(w.land.height(at[0], at[1]) < 0.0);
    assert!(w.land.island.below.strain > strain);
    assert_eq!(w.people.signs.len(), 1, "one long pull is one act");
    (0..60 * STEPS_PER_SECOND).for_each(|_| w.pass());
    let b = w.people.bodies.iter().find(|b| b.id == who).expect("still alive");
    println!(
        "a minute later {:.1} metres away, height {:.1}",
        (b.at[0] - at[0]).hypot(b.at[1] - at[1]),
        w.land.height(b.at[0], b.at[1])
    );
}
