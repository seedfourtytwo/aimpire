//! Fire on the land: nobody says how long it lasts or where it goes, so these ask whether it behaves like one.

use aimpire_core::{
    chance::Chance,
    craft::{change, kindle, thing::spot, Kind, Place, Thing},
    fires::{Burning, MOMENT},
    land::{Land, GAP, SIDE},
    matter::{nature, Block, Lump, Ways},
    part::{Part, Shared},
    weather::Dials,
};

/// A dry, calm, mild day, and a bare dry cell on it with its middle in metres.
fn calm() -> (Land, usize, f32, f32) {
    let mut land = Land::new(1, Dials::default());
    let l = &mut land.island;
    (l.sky.rain, l.sky.wind, l.sky.heat, l.sky.bolt) = (0.0, [0.3, 0.0], 12.0, None);
    let i = l.order.iter().map(|i| *i as usize).find(|i| l.pool[*i] < 0.05 && l.lava[*i] < 0.1).expect("dry land");
    l.plant[i] = 0.0;
    let at = [i % SIDE, i / SIDE].map(|v| v as f32 * GAP - Land::reach());
    (land, i, at[0], at[1])
}
fn some(t: Lump, kg: f64, wet: f64) -> Lump {
    let t = Lump { wet: wet * t.dry(), ..t };
    t.scale(kg / t.mass())
}
/// Seconds until it is out, and how hot it got after the first moments.
fn lasts(land: &mut Land) -> (u64, f64) {
    let (mut s, mut hot) = (1, 0.0f64);
    while let Some(f) = land.fires.all.first() {
        if s > 4 {
            hot = hot.max(f.heat);
        }
        Burning.turn(&mut Shared { step: s * MOMENT, land });
        s += 1;
        assert!(s < 5000, "it never goes out");
    }
    (s * 2, hot)
}
fn burn(what: Lump, weather: impl Fn(&mut Land)) -> (u64, f64) {
    let (mut land, _, x, z) = calm();
    weather(&mut land);
    land.fires.feed(x, z, what);
    lasts(&mut land)
}

#[test]
fn how_long_it_lasts_follows_from_fuel_and_weather() {
    let wood = |kg, wet| some(nature::wood(), kg, wet);
    let twig = burn(wood(0.3, 0.08), |_| {});
    let logs = burn(wood(10.0, 0.08), |_| {});
    let green = burn(wood(10.0, 0.9), |_| {});
    let rained = burn(wood(10.0, 0.08), |l| l.island.sky.rain = 0.2);
    let windy = burn(wood(10.0, 0.08), |l| l.island.sky.wind = [1.5, 0.0]);
    let stone = burn(some(nature::granite(), 10.0, 0.0), |_| {});
    println!("twig {twig:?}, logs {logs:?}, green {green:?}, rained {rained:?}, windy {windy:?}, stone {stone:?}");
    assert!(logs.0 > 3 * twig.0, "more wood burns longer");
    assert!(green.0 * 3 < logs.0, "wet wood goes out");
    assert!(rained.0 * 3 < logs.0, "rain puts it out");
    assert!(windy.0 < logs.0 && windy.1 > logs.1, "wind makes it hotter and shorter");
    assert!(stone.0 < 10, "stone does not burn");
}

#[test]
fn feeding_keeps_it_and_dry_plants_take_it() {
    let (mut land, i, x, z) = calm();
    for s in 1..1000 {
        if s % 30 == 1 {
            land.fires.feed(x, z, some(nature::wood(), 4.0, 0.08));
        }
        Burning.turn(&mut Shared { step: s * MOMENT, land: &mut land });
        assert_eq!(land.fires.all.len(), 1, "a fire that is fed stays");
    }
    assert!(land.fires.warmth(x + 1.0, z) > 5.0 && land.fires.warmth(x + 12.0, z) < 1.0);
    assert!(land.island.fire[i] <= 0.0, "bare ground does not burn");
    (land.island.plant[i], land.island.damp[i], land.island.snow[i]) = (0.9, 0.0, 0.0);
    let ran = (1000..1400).any(|s| {
        land.fires.feed(x, z, some(nature::wood(), 1.0, 0.08));
        Burning.turn(&mut Shared { step: s * MOMENT, land: &mut land });
        land.island.fire[i] > 0.0
    });
    assert!(ran, "a fire in a dry wood never ran");
}

/// Pieces side by side: each is a stuff and the cells it takes in one row.
fn laid(pieces: &[(Lump, usize)]) -> Thing {
    let mut t = Thing::default();
    for (n, (stuff, long)) in pieces.iter().enumerate() {
        let k = t.number(&Kind::new(stuff, &Ways::earth()));
        (0..*long).for_each(|x| t.set(spot(x, n), k, n as u8 + 1));
    }
    t
}

#[test]
fn rubbing_catches_only_with_long_dry_wood() {
    let (wood, reed) = (nature::wood(), nature::reed());
    let good = laid(&[(wood, 5), (reed, 3)]);
    assert!(kindle::rub(&good, 1.0) >= 1.0);
    assert!(kindle::rub(&good, 0.6) < 1.0, "not on a damp day");
    assert!(kindle::rub(&laid(&[(wood, 5), (wood, 3)]), 0.85) < 1.0 && kindle::rub(&good, 0.9) >= 1.0, "fine fibre catches sooner");
    assert!(kindle::rub(&laid(&[(wood, 2), (reed, 2)]), 1.0) < 1.0, "not with short bits");
    assert!(kindle::rub(&laid(&[(wood, 5)]), 1.0) <= 0.0, "not without something to rub it on");
    let soaked = Lump { wet: 0.4, ..wood };
    assert!(kindle::rub(&laid(&[(soaked, 5), (soaked, 5)]), 1.0) < 1.0, "not with wet wood");
    assert!(kindle::rub(&laid(&[(nature::granite(), 5), (nature::flint(), 5)]), 1.0) <= 0.0, "not with stones alone");
}

#[test]
fn without_a_fire_nothing_is_baked() {
    let baked = |fire: bool| {
        let place = Place {
            fire,
            ..Place::new(Ways::earth(), &[nature::clay(), nature::wood()])
        };
        let mut luck = Chance::new(5, "test", 0);
        (0..600).any(|_| {
            let mut t = laid(&[(nature::clay(), 4)]);
            change::change(&mut t, None, &place, &mut luck);
            t.kinds.iter().any(|k| k.lump[Block::Water] < 0.02)
        })
    };
    assert!(baked(true) && !baked(false));
}
