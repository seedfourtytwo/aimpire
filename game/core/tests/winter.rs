//! Winter: what grows gives little in the cold, fish do not mind, and green land around a home helps a people through.

use aimpire_core::{
    land::Land,
    people::ground::{cell, middle, Ground},
    weather::{Dials, YEAR},
    world::World,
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
    assert!(winter[1] < summer[1] * 0.6 && winter[2] < summer[2] * 0.3 && winter[3] == 0.0, "{summer:?} {winter:?}");
}

#[test]
fn every_year_has_a_lean_time_and_a_rich_one() {
    for seed in 1..5 {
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
        assert!(mean(30, 60) > 0.9 && mean(90, 115) < 0.75);
    }
}

#[test]
fn green_land_around_a_home_promises_more_for_winter() {
    let mut w = World::new(5);
    w.people.tribes[0].best = vec![1.0; 10];
    let home = w.people.tribes[0].home;
    let set = |w: &mut World, green: f32| {
        for i in 0..w.land.island.plant.len() {
            let at = middle(i);
            if (at[0] - home[0]).hypot(at[1] - home[1]) < 10.0 {
                w.land.island.plant[i] = green;
            }
        }
    };
    let all = |w: &World| w.people.ground.winter(&w.land, &w.people.tribes[0]).iter().sum::<f32>();
    set(&mut w, 0.1);
    let bare = all(&w);
    set(&mut w, 0.9);
    println!("home {}: bare {bare:.2}, green {:.2}", cell(home), all(&w));
    assert!(all(&w) > bare * 1.5);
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
