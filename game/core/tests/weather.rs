//! Do floods, droughts and fires come out of the weather by themselves, do they answer to the settings, and does the land last?

use aimpire_core::{
    digest::Digest,
    land::Land,
    weather::{watch::EVENTS, Dials, Event, Island, YEAR},
};

const YEARS: u32 = 20;

struct Seen {
    /// Events in ten years, the middle island of several.
    per_decade: [f32; EVENTS],
    plants: f32,
    soil_lost: f32,
}
impl Seen {
    fn of(&self, e: Event) -> f32 {
        self.per_decade[e as usize]
    }
}

fn middle(mut v: Vec<f32>) -> f32 {
    v.sort_by(f32::total_cmp);
    v[v.len() / 2]
}

fn live(name: &str, dials: Dials) -> Seen {
    let (mut counts, mut plants, mut lost) = (vec![vec![]; EVENTS], vec![], vec![]);
    for seed in 0..9 {
        let mut l = Island::new(100 + seed, dials);
        let soil = l.soil.iter().sum::<f32>();
        let (mut n, mut last) = ([0u32; EVENTS], None);
        for _ in 0..YEARS * YEAR {
            l.pass_day();
            l.news.iter().filter(|x| x.day == l.day).for_each(|x| n[x.what as usize] += 1);
            last = Some(l.day);
        }
        assert_eq!(last, Some(YEARS * YEAR));
        assert!([&l.soil, &l.damp, &l.pool, &l.snow, &l.plant].iter().all(|v| v.iter().all(|x| x.is_finite() && *x >= 0.0)));
        n.iter().zip(&mut counts).for_each(|(n, c)| c.push(*n as f32 * 10.0 / YEARS as f32));
        plants.push(l.order.iter().map(|i| l.plant[*i as usize]).sum::<f32>() / l.order.len() as f32);
        lost.push(1.0 - l.soil.iter().sum::<f32>() / soil);
    }
    let seen = Seen {
        per_decade: std::array::from_fn(|i| middle(counts[i].clone())),
        plants: middle(plants),
        soil_lost: middle(lost),
    };
    println!("{name:11} {:5.1?}  plants {:.2}  soil lost {:.0}%", seen.per_decade, seen.plants, seen.soil_lost * 100.0);
    seen
}

#[test]
fn events_grow_out_of_the_weather_and_answer_to_the_settings() {
    use Event::*;
    let earth = Dials::default();
    let worlds = [
        ("like Earth", earth),
        ("dry", Dials { rain: 0.5, ..earth }),
        ("wet", Dials { rain: 2.0, ..earth }),
        ("hot", Dials { warmth: 10.0, ..earth }),
        ("cold", Dials { warmth: -9.0, ..earth }),
        ("calm", Dials { temper: 0.2, ..earth }),
        ("wild", Dials { temper: 2.2, ..earth }),
        ("heavy", Dials { gravity: 1.9, ..earth }),
        ("restless", Dials { below: 3.0, ..earth }),
        ("no seasons", Dials { seasons: 0.0, ..earth }),
    ];
    println!("in ten years: storm, flood, drought, wildfire, slide, frost, quake, lava");
    let seen: Vec<Seen> = std::thread::scope(|s| {
        let runs: Vec<_> = worlds.iter().map(|(n, d)| s.spawn(move || live(n, *d))).collect();
        runs.into_iter().map(|r| r.join().unwrap()).collect()
    });
    let [like_earth, dry, wet, hot, cold, calm, wild, heavy, restless, _] = &seen[..] else {
        unreachable!()
    };
    assert!(like_earth.of(Storm) > 0.0 && like_earth.of(Flood) > 0.0 && like_earth.plants > 0.3);
    assert!(like_earth.soil_lost < 0.25, "the land must last");
    assert!(dry.of(Drought) > like_earth.of(Drought) && wet.of(Drought) <= like_earth.of(Drought));
    assert!(dry.of(Flood) < like_earth.of(Flood));
    assert!(hot.of(Drought) + hot.of(Wildfire) > cold.of(Drought) + cold.of(Wildfire));
    assert!(cold.of(Frost) > like_earth.of(Frost));
    assert!(wild.of(Storm) > like_earth.of(Storm) && calm.of(Storm) < like_earth.of(Storm));
    assert!(heavy.of(Slide) > like_earth.of(Slide));
    assert!(restless.of(Quake) > like_earth.of(Quake) && restless.of(Lava) >= like_earth.of(Lava));
}

#[test]
fn the_same_seed_gives_the_same_weather_and_another_seed_does_not() {
    let after = |seed| {
        let (mut l, mut d) = (Island::new(seed, Dials::default()), Digest::new());
        (0..YEAR).for_each(|_| l.pass_day());
        l.fingerprint(&mut d);
        d.end()
    };
    assert_eq!(after(4), after(4));
    assert_ne!(after(4), after(5));
}

#[test]
fn water_finds_its_level_instead_of_piling_up() {
    for seed in 1..=24 {
        let mut l = Island::new(seed, Dials::default());
        for _ in 0..240 {
            l.pass_day();
            let deepest = l.pool.iter().copied().fold(0.0, f32::max);
            assert!(deepest < 8.0, "a tower of water of {deepest} on island {seed}, day {}", l.day);
        }
    }
}

/// Island 2710938524 once was loose sand from shore to shore, and 3576916190 began in the middle of a drought.
#[test]
fn whoever_arrives_finds_food_and_water() {
    for seed in (1..=16).map(|n| n * 2_654_435_761 % 4_294_967_291).chain([2_710_938_524, 3_576_916_190]) {
        let l = Land::new(seed, Dials::default()).island;
        let mean = |of: &dyn Fn(usize) -> f32| l.order.iter().map(|i| of(*i as usize)).sum::<f32>() / l.order.len() as f32;
        let (plants, damp) = (mean(&|i| l.plant[i]), mean(&|i| l.damp[i] / l.soil[i].max(0.05)));
        assert!(plants > 0.4 && damp > 0.2, "island {seed}: green {plants}, damp {damp}");
    }
}

#[test]
fn springs_outlast_a_drought() {
    let wet = (1..=12).filter(|seed| {
        let mut l = Island::new(*seed, Dials::default());
        (0..2 * YEAR).for_each(|_| l.pass_day());
        l.dials.rain = 0.0;
        (0..40).for_each(|_| l.pass_day());
        l.order.iter().filter(|i| l.pool[**i as usize] > 0.03).count() >= 3
    });
    let wet = wet.count();
    assert!(wet >= 8, "after 40 days without rain only {wet} of 12 islands had water standing anywhere");
}

/// Nobody decides how hard a winter gets. The wind and the snow do.
#[test]
fn winters_differ_and_some_bring_frost() {
    let (mut means, mut frosty) = (vec![], 0);
    for seed in 1..=16 {
        let mut l = Island::new(seed, Dials::default());
        for _ in 0..3 {
            let heat: Vec<f32> = (0..YEAR)
                .map(|_| {
                    l.pass_day();
                    l.sky.heat
                })
                .collect();
            means.push(heat[85..115].iter().sum::<f32>() / 30.0);
            frosty += usize::from(heat[85..115].iter().filter(|h| **h < 0.0).count() >= 3);
            let summer = heat[25..55].iter().sum::<f32>() / 30.0;
            assert!(summer > means[means.len() - 1] + 8.0, "winter is colder than summer, island {seed}");
        }
    }
    means.sort_by(f32::total_cmp);
    println!("{means:.1?}");
    println!("{frosty} of 48 winters had three days of frost or more");
    assert!(means[47] - means[0] > 5.0, "some winters are much softer than others: {means:.1?}");
    assert!((6..=30).contains(&frosty), "frost comes in some winters and not in all, here in {frosty} of 48");
    assert!(means[0] > -6.0, "none so hard that nothing could live through it");
}

/// Ice grows while it freezes, ever slower, and is gone in summer. Pools on high ground have it before the salty sea does.
#[test]
fn ice_comes_with_frost_and_goes() {
    let (mut pools, mut shore, mut summer) = (0.0f32, 0.0f32, 0.0f32);
    for seed in 1..=16 {
        let mut l = Island::new(seed, Dials::default());
        for d in 0..3 * YEAR {
            l.pass_day();
            for i in l.order.iter().map(|i| *i as usize) {
                match (d % YEAR, l.is_shore(i)) {
                    (85..115, true) => shore = shore.max(l.ice[i]),
                    (85..115, false) => pools = pools.max(l.ice[i]),
                    (35..50, _) if l.rock[i] < 4.0 => summer = summer.max(l.ice[i]),
                    _ => {}
                }
            }
        }
    }
    println!("thickest ice: pools {pools:.2} m, shore {shore:.2} m, summer {summer:.2} m");
    assert!(pools > 0.1 && shore > 0.03 && shore < pools && pools < 0.8 && summer == 0.0);
}
