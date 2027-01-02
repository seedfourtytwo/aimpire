//! Winter: what grows gives little in the cold, fish do not mind, and green land around a home helps a people through.

use aimpire_core::{
    land::Land,
    people::ground::{cell, middle, Ground},
    weather::{Dials, YEAR},
    world::World,
    Deed,
};

#[test]
fn fruit_and_roots_run_out_in_the_cold_and_fish_do_not() {
    let (land, mut ground) = {
        let l = Land::new(3, Dials::default());
        let g = Ground::new(&l);
        (l, g)
    };
    let total = |g: &Ground, doing| (0..land.island.plant.len()).map(|i| g.gives(&land, i, doing)).sum::<f32>();
    ground.ripe = 1.0;
    let summer = [2, 3, 4, 5].map(|d| total(&ground, d));
    ground.ripe = 0.0;
    let winter = [2, 3, 4, 5].map(|d| total(&ground, d));
    assert_eq!(summer[0], winter[0], "fish");
    assert!(winter[1] < summer[1] * 0.6 && winter[2] < summer[2] * 0.4 && winter[3] == 0.0, "{summer:?} {winter:?}");
}

#[test]
fn every_year_has_a_lean_time_and_a_rich_one() {
    // Warm years come in runs, so now and then a winter is hardly one.
    let mut lean = 0;
    for seed in 1..13 {
        let mut land = Land::new(seed, Dials::default());
        let mut ground = Ground::new(&land);
        let ripe: Vec<f32> = (0..YEAR)
            .map(|_| {
                land.island.pass_day();
                ground.new_day(&land);
                ground.ripe
            })
            .collect();
        let mean = |from: usize, to: usize| ripe[from..to].iter().sum::<f32>() / (to - from) as f32;
        println!("land {seed}: summer {:.2}, winter {:.2}", mean(30, 60), mean(90, 115));
        assert!(mean(30, 60) > 0.9);
        lean += u32::from(mean(90, 115) < 0.75);
    }
    assert!(lean >= 10, "{lean} of 12 winters were lean");
}

#[test]
fn where_the_god_makes_things_grow_there_is_food_in_the_snow_for_some_days() {
    let land = Land::new(3, Dials::default());
    let mut ground = Ground::new(&land);
    let spot = (0..land.island.plant.len()).find(|i| land.island.plant[*i] > 0.5).expect("a green spot");
    ground.ripe = 0.0;
    ground.taken[spot] = 1.0;
    assert_eq!(ground.gives(&land, spot, 5), 0.0);
    ground.bless(middle(spot));
    assert!(ground.gives(&land, spot, 5) > 0.5);
    let days = (0..30).take_while(|_| {
        ground.new_day(&land);
        ground.bloom[spot] > 0.0
    });
    assert!((8..16).contains(&days.count()));
}

#[test]
fn what_the_player_grows_reaches_the_people_and_ripens() {
    let mut w = World::new(3);
    let home = w.people.tribes[0].home;
    assert_eq!(w.people.ground.bloom[cell(home)], 0.0);
    w.act(Deed::Grow {
        at: [home[0], 0.0, home[1]].map(|v| (v * 1000.0) as i32),
    });
    (0..60).for_each(|_| {
        w.pass();
    });
    assert!(w.people.ground.bloom[cell(home)] > 0.5);
}

#[test]
fn between_thirst_and_hunger_that_are_both_unbearable_water_comes_first() {
    let mut w = World::new(3);
    let body = &mut w.people.bodies[0];
    let known = vec![];
    // Exactly alike is what happens in a famine: both stand at their limit. Thirst kills three times sooner.
    body.wants = [1.0, 1.0, 0.2];
    assert_eq!(body.urge(Some(&known)), Some(0));
    body.wants = [0.75, 1.0, 0.2];
    assert_eq!(body.urge(Some(&known)), Some(1));
    body.wants = [0.5, 0.75, 0.2];
    assert_eq!(body.urge(Some(&known)), Some(1), "a need that does not press yet never hides one that does");
}
