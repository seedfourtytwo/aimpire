//! What stays in the ground: gardens where scraps rotted, baked clay under old fires, and what a god's rain and storm do.

use aimpire_core::{land::Land, people::ground::middle, weather::Dials, Deed, World};

fn mm([x, z]: [f32; 2]) -> [i32; 3] {
    [(x * 1000.0) as i32, 0, (z * 1000.0) as i32]
}
/// Green cells inland that are not wet, one in so many.
fn fields(l: &Land, each: usize) -> Vec<usize> {
    let l = &l.island;
    l.order
        .iter()
        .map(|i| *i as usize)
        .filter(|i| l.plant[*i] > 0.15 && l.plant[*i] < 0.7 && l.pool[*i] < 0.05 && l.rock[*i] > 1.0)
        .step_by(each)
        .collect()
}

#[test]
fn more_grows_where_scraps_rotted_and_it_fades_over_years() {
    let (mut with, mut without) = (Land::new(4, Dials::default()), Land::new(4, Dials::default()));
    let spots = fields(&with, 9);
    for _ in 0..40 {
        spots.iter().for_each(|i| with.island.feed(*i, 10.0));
        with.pass_day();
        without.pass_day();
    }
    let rich = |l: &Land| spots.iter().map(|i| l.island.rich[*i]).sum::<f32>() / spots.len() as f32;
    let green = |l: &Land| spots.iter().map(|i| l.island.plant[*i]).sum::<f32>() / spots.len() as f32;
    let at_first = rich(&with);
    (0..80).for_each(|_| {
        with.pass_day();
        without.pass_day();
    });
    println!("goodness {at_first:.2}; green {:.2} there, {:.2} without", green(&with), green(&without));
    assert!(at_first > 0.5 && green(&with) > green(&without) * 1.1);
    (0..480).for_each(|_| with.pass_day());
    println!("four years later goodness {:.2}", rich(&with));
    assert!(rich(&with) < at_first * 0.5);
}

#[test]
fn a_fire_bakes_clay_and_not_sand() {
    let mut l = Land::new(4, Dials::default());
    let (clay, sand) = (l.island.order[40] as usize, l.island.order[80] as usize);
    (l.island.sandy[clay], l.island.sandy[sand]) = (0.1, 0.9);
    (0..30).for_each(|_| [clay, sand].iter().for_each(|i| l.island.bake(*i, 900.0, 1.0)));
    assert!(l.island.baked[clay] > 0.8 && l.island.baked[sand] < 0.01);
}

#[test]
fn where_the_god_lets_it_rain_things_grow_faster() {
    let (mut more, mut all) = (0, 0);
    for seed in 1..9 {
        let (mut w, mut dry) = (World::new(seed), World::new(seed));
        let Some(i) = fields(&w.land, 1).into_iter().nth(20) else { continue };
        // Ground that was cropped short, as around a home.
        for l in [&mut w.land.island, &mut dry.land.island] {
            l.plant[i] *= 0.3;
        }
        (0..15).for_each(|_| {
            w.land.pass_day();
            dry.land.pass_day();
        });
        w.act(Deed::Rain { at: mm(middle(i)) });
        for _ in 0..25 {
            w.land.pass_day();
            dry.land.pass_day();
        }
        println!("land {seed}: {:.2} with rain, {:.2} without", w.land.island.plant[i], dry.land.island.plant[i]);
        all += 1;
        more += u32::from(w.land.island.plant[i] > dry.land.island.plant[i] * 1.1);
    }
    assert!(more * 4 >= all * 3, "{more} of {all}");
}

#[test]
fn a_storm_led_by_hand_wets_its_way_and_strikes_in_the_end() {
    let mut w = World::new(3);
    let way: Vec<usize> = fields(&w.land, 1).into_iter().take(1).collect();
    let (at, damp) = (mm(middle(way[0])), w.land.island.fresh[way[0]]);
    w.act(Deed::Lead { at });
    assert!(w.land.island.fresh[way[0]] > damp && w.land.island.sky.bolt.is_none());
    (0..20).for_each(|_| w.act(Deed::Lead { at }));
    assert!(w.land.island.sky.bolt.is_some(), "it strikes once it has gathered enough");
    assert_eq!(w.people.signs.len(), 1, "one storm is one act");
}
