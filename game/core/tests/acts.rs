//! What the god's hand does to sky and land has to obey the same laws as the weather.

use aimpire_core::{
    beasts::cell,
    land::{Land, GAP, SIDE},
    matter::nature,
    Deed, World,
};

/// A world, and a dry green spot in it, as a cell and in the millimetres of deeds.
fn world() -> (World, usize, [i32; 3]) {
    let w = World::new(3);
    let l = &w.land.island;
    let good = |i: &usize| l.pool[*i] < 0.02 && l.plant[*i] > 0.3 && l.rock[*i] > 1.0;
    let i = l.order.iter().map(|i| *i as usize).rfind(good).expect("a green spot");
    let at = [i % SIDE, i / SIDE].map(|v| ((v as f32 * GAP - Land::reach()) * 1000.0) as i32);
    (w, i, [at[0], 0, at[1]])
}

#[test]
fn rain_wets_the_ground_puts_fires_out_and_empties_the_clouds() {
    let (mut w, i, at) = world();
    let (x, z) = (at[0] as f32 / 1000.0, at[2] as f32 / 1000.0);
    w.land.island.sky.heat = 12.0;
    w.land.island.sky.cloud = 0.6;
    w.land.island.damp[i] = 0.0;
    w.land.fires.feed(x, z, nature::wood().scale(3.0));
    let far = (0..SIDE * SIDE).find(|j| w.land.island.is_land(*j) && (*j / SIDE).abs_diff(i / SIDE) > 6).expect("somewhere else");
    let before = (w.land.island.damp[far], w.land.island.pool[far]);
    w.act(Deed::Rain { at });
    assert!(w.land.island.damp[i] > 0.1 && w.land.island.sky.cloud < 0.5);
    assert_eq!(before, (w.land.island.damp[far], w.land.island.pool[far]), "it rains here, not there");
    (0..1200).for_each(|_| w.pass());
    assert!(w.land.fires.nearest(x, z).is_none_or(|f| f.1 > 3.0), "the shower did not put the fire out");
}

#[test]
fn lightning_needs_something_that_burns() {
    let (mut w, i, at) = world();
    w.act(Deed::Bolt { at });
    assert_eq!(w.land.fires.all.len(), 1, "a tree burns");
    let (mut w, ..) = world();
    w.land.island.plant[i] = 0.0;
    w.act(Deed::Bolt { at });
    assert!(w.land.fires.all.is_empty() && w.land.island.fire[i] <= 0.0, "bare ground does not");
}

#[test]
fn what_springs_up_follows_soil_and_water() {
    let grown = |soil: f32, damp: f32| {
        let (mut w, i, at) = world();
        let l = &mut w.land.island;
        (l.plant[i], l.soil[i], l.damp[i], l.ash[i]) = (0.0, soil, damp, 0.0);
        w.act(Deed::Grow { at });
        assert_eq!(i, cell(at[0] as f32 / 1000.0, at[2] as f32 / 1000.0));
        w.land.island.plant[i]
    };
    let (good, dry, bare) = (grown(1.2, 1.0), grown(1.2, 0.0), grown(0.05, 0.05));
    println!("good {good:.2}, dry {dry:.2}, bare rock {bare:.2}");
    assert!(good > 0.8 && dry < 0.3 && bare < 0.2);
}
