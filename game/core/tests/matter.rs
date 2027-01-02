//! Is the matter believable, and is it the same matter we tried out in JavaScript?
//! 1. Facts from Earth that no law states. 2. Random work that must obey hard limits. 3. Work replayed from the prototype.

use aimpire_core::{
    chance::Chance,
    matter::{
        blocks::{Block::*, ABOUT, COUNT},
        feel,
        hands::{fire_heat, heat, mix, pound, soak, wait, wash, Fire},
        laws::{Sign, LAWS},
        nature::{self, *},
        pass, Air, Feel, Lump, Ways,
    },
};

fn f(t: &Lump) -> Feel {
    feel(t, &Ways::earth())
}
fn fire(t: &Lump, fire: Fire) -> Lump {
    heat(t, fire, &Ways::earth()).0
}
fn bead(t: &Lump, fire: Fire) -> Option<Lump> {
    heat(t, fire, &Ways::earth()).1
}
fn crush(t: &Lump) -> Lump {
    pound(t, &Ways::earth())
}
fn wet(t: &Lump, kg: f64) -> Lump {
    soak(t, kg, &Ways::earth())
}
fn days(t: &Lump, days: u32, air: f64, damp: f64) -> Lump {
    wait(t, days, air, damp, &Ways::earth())
}
fn charcoal() -> Lump {
    fire(&wood(), Fire::CAMP.shut())
}
fn only(b: aimpire_core::matter::Block) -> Lump {
    Lump {
        grain: 0.02,
        ..Lump::new(&[(b, 1.0)])
    }
}

#[test]
fn wood_leaves_ash_in_the_open_and_charcoal_when_covered() {
    let coal = charcoal();
    assert!(fire(&wood(), Fire::CAMP.hours(12.0)).dry() < 0.06);
    assert!(f(&coal).burns > f(&wood()).burns + 0.2 && coal.dry() > 0.15 && coal.dry() < 0.45);
    let w = Ways::earth();
    let [a, b, c] = [fire_heat(&wood(), 0.0, 0.0, &w), fire_heat(&coal, 0.0, 0.0, &w), fire_heat(&coal, 1.0, 1.0, &w)];
    assert!(a > 600.0 && a < 850.0 && b > a && c > 1250.0 && c < 1500.0);
}

#[test]
fn fire_makes_clay_hard_for_good_and_sun_does_not() {
    let (pot, dried) = (fire(&clay(), Fire::CAMP), fire(&clay(), Fire::SUN.hours(72.0)));
    let again = |t: &Lump| f(&wet(t, t.dry() * 0.3)).shape;
    assert!(f(&clay()).shape > 0.6 && f(&pot).hard > 2.5 && f(&pot).tough < 0.3 && again(&pot) < 0.1);
    assert!(f(&dried).hard < f(&pot).hard * 0.6 && again(&dried) > 0.5);
    assert!(f(&fire(&clay(), Fire::BLOWN)).hard > f(&pot).hard + 0.5, "a hotter fire makes harder pots");
    let straw = fire(&mix(&clay(), &reed().scale(0.08)), Fire::SUN.hours(96.0));
    assert!(f(&straw).tough > f(&fire(&clay(), Fire::SUN.hours(96.0))).tough * 1.5, "straw makes dried mud tougher");
}

#[test]
fn flint_cuts_and_granite_lasts() {
    assert!(f(&flint()).edge > 0.8 && f(&granite()).edge < 0.2 && f(&granite()).tough > f(&flint()).tough * 1.5);
}

#[test]
fn metals_come_from_ore_ember_and_enough_heat_only() {
    let (coal, ore, shut) = (charcoal(), crush(&greenstone()), Fire::FURNACE.shut());
    let red = bead(&mix(&ore, &coal.scale(0.36 / coal.dry())), shut).expect("green stone and charcoal give red metal");
    assert!(red[Red] > 0.25);
    assert!(bead(&ore, shut).is_none() && bead(&mix(&ore, &coal), Fire::CAMP.shut()).is_none());

    let pale = bead(&mix(&crush(&blacksand()), &coal), shut).expect("dark pebbles give pale metal");
    let hot = Fire { air: 0.05, ..Fire::new(1150.0, 5.0) };
    let blend = |share: f64| {
        let (t, b, _) = heat(&mix(&red, &pale.scale(share * red.dry() / pale.dry())), hot, &Ways::earth());
        f(&b.unwrap_or(t))
    };
    assert!(blend(0.13).hard > f(&red).hard + 2.0 && blend(0.13).tough > 0.6 && blend(1.0).tough < 0.35);

    let rusty = mix(&crush(&redearth()), &coal.scale(1.5));
    let bare = |t: &Lump| t.parts().bare[Grey as usize];
    let (left, ran, _) = heat(&rusty, shut, &Ways::earth());
    assert!(bare(&ran.unwrap_or(left)) > 0.3 && bare(&fire(&rusty, Fire::CAMP.shut())) < 0.01);

    let ash = fire(&wood(), Fire::CAMP.hours(12.0)).scale(40.0);
    let (left, ran, _) = heat(&mix(&clay(), &ash), shut, &Ways::earth());
    assert!(f(&ran.unwrap_or(left)).metal < 0.1, "mud and ash never give metal");
}

#[test]
fn a_trace_of_ember_and_cold_water_harden_grey_metal() {
    let steel = Lump {
        carb: 0.009,
        heat: 900.0,
        ..Lump::new(&[(Grey, 1.0), (Ember, 0.009)])
    };
    let short = Fire { air: 0.0, ..Fire::new(900.0, 0.25) };
    let (slow, fast) = (f(&fire(&steel, short)), f(&fire(&steel, Fire { dunk: true, ..short })));
    assert!(slow.hard > f(&only(Grey)).hard + 1.0 && fast.hard > slow.hard + 0.8 && fast.tough < slow.tough);
    let year = |b| days(&only(b), 365, 1.0, 0.9)[Breath];
    assert!(year(Grey) > 0.03 && year(Red) < 0.01, "grey rusts in a damp year, red hardly");
}

#[test]
fn ash_gives_a_salt_and_the_salt_turns_sand_to_glass() {
    let ash = fire(&wood(), Fire::CAMP.hours(12.0)).scale(40.0);
    let salts = fire(&wash(&ash, &Ways::earth()).1, Fire::BESIDE.hours(24.0));
    assert!(salts.dry() > 0.1 && salts[Salt] / salts.dry() > 0.9);
    let glass = f(&fire(&mix(&sand(), &salts.scale(0.28 / salts.dry())), Fire::FURNACE));
    assert!(glass.clear > 0.4 && glass.edge > 0.6 && f(&fire(&sand(), Fire::FURNACE)).clear == 0.0);
}

#[test]
fn burnt_chalk_gets_hot_in_water_and_sets_like_stone() {
    let mut paste = wet(&fire(&chalk(), Fire::BLOWN), 0.5);
    let set = days(&mix(&paste, &sand().scale(1.2)), 120, 1.0, 0.55);
    let raw = crush(&chalk());
    let plain = days(&mix(&wet(&raw, raw.dry() * 0.3), &sand().scale(1.2)), 120, 1.0, 0.55);
    assert!(f(&set).hard > 2.0 && f(&plain).hard < f(&set).hard * 0.5);
    let change = pass(&mut paste, &Air::default(), 0.1, &Ways::earth());
    assert!(change.signs.has(Sign::Slake) && paste.heat > 40.0);
}

#[test]
fn food_rots_unless_salted_dried_or_shut_in() {
    let foul = |t: &Lump, damp| days(t, 12, 1.0, damp).foul;
    let dried = fire(&meat(), Fire::SUN.hours(96.0).damp(0.1));
    assert!(foul(&meat(), 0.8) > 0.4 && foul(&mix(&meat(), &salt().scale(0.12)), 0.8) < 0.1 && foul(&dried, 0.55) < 0.25);
    assert!(f(&fire(&meat(), Fire::BESIDE.hours(2.0))).food > f(&meat()).food, "cooked meat feeds better");
    let berries = days(&berry(), 20, 0.05, 0.55);
    assert!(berries.sour > 0.4 && berries.foul < 0.05);
    assert!(f(&mix(&resin(), &crush(&charcoal()).scale(0.3))).stick > 0.5, "resin and charcoal dust are sticky");
}

/// Up to four things mixed, up to five treatments. Gives what is left, metal that ran out, and what went in.
fn random_work(c: &mut Chance, ways: &Ways) -> (Lump, Vec<Lump>, [f64; COUNT], bool) {
    let mut pick = |n: usize| (c.unit() * n as f32) as usize;
    let (mut t, mut beads, mut put, mut hot) = (Lump { bond: 0.0, ..Lump::default() }, vec![], [0.0; COUNT], false);
    for i in 0..=pick(4) {
        let kind = pick(nature::ALL.len());
        // A star is metal as it falls: it has been through fire.
        hot |= nature::ALL[kind].0 == "star";
        let add = nature::ALL[kind].1().scale(0.05 + pick(100) as f64 / 100.0);
        (0..COUNT).for_each(|j| put[j] += add.of[j]);
        t = if i == 0 { add } else { mix(&t, &add) };
    }
    for _ in 0..=pick(5) {
        match pick(9) {
            k @ 0..=3 => {
                let mut fire = [Fire::BESIDE, Fire::CAMP, Fire::BLOWN, Fire::FURNACE][k];
                hot |= k > 0;
                fire.air = [1.0, 0.08][pick(2)];
                fire.dunk = pick(10) < 3;
                let (left, ran, _) = heat(&t, fire, ways);
                t = left;
                beads.extend(ran);
            }
            4 => t = pound(&t, ways),
            5 => t = soak(&t, t.dry() * 0.3, ways),
            6 => t = heat(&t, Fire::SUN, ways).0,
            _ => t = wait(&t, 60, 1.0, 0.55, ways),
        }
    }
    (t, beads, put, hot)
}

fn sound(t: &Lump, ways: &Ways) -> Feel {
    let f = feel(t, ways);
    let felt = [
        f.hard, f.tough, f.shape, f.stick, f.dens, f.edge, f.bend, f.burns, f.food, f.harm, f.soak, f.shine, f.clear, f.carries, f.melts,
    ];
    let kept = [t.wet, t.fizz, t.carb, t.weave, t.bond, t.grain];
    assert!(t.of.iter().chain(&felt).chain(&kept).all(|v| v.is_finite() && *v > -1e-9), "nonsense in {t:?} {f:?}");
    f
}

#[test]
fn nothing_comes_from_nowhere_whatever_hands_do() {
    let mut c = Chance::new(1, "test", 0);
    let worlds: Vec<Ways> = (0..21).map(|i| if i == 0 { Ways::earth() } else { Ways::strange(i, 1.0) }).collect();
    let mut kinds = std::collections::BTreeSet::new();
    for i in 0..6000 {
        let ways = &worlds[i % worlds.len()];
        let (t, beads, put, hot) = random_work(&mut c, ways);
        for b in [Rock, Clay, Lime, Salt, Red, Pale, Grey] {
            let got = beads.iter().fold(t[b], |sum, x| sum + x[b]);
            assert!((got - put[b as usize]).abs() < 1e-9 * (1.0 + got), "{b:?}: {} became {got}", put[b as usize]);
        }
        for x in std::iter::once(&t).chain(&beads) {
            let f = sound(x, ways);
            assert!(f.metal > 0.4 || f.hard <= 6.0 || f.tough <= 0.5, "as good as metal, without metal: {x:?}");
            assert!(hot || f.metal <= 0.3, "metal without fire: {x:?}");
            assert!(f.food <= 0.3 || f.harm <= 0.8, "good food that poisons: {x:?}");
            kinds.insert([f.hard / 1.5, f.tough * 3.0, f.shape * 2.0, f.stick * 2.0, f.burns * 2.0, f.food * 2.0, f.clear * 2.0, f.dens / 2.0].map(|v| v.round() as u8));
        }
    }
    assert!(kinds.len() > 100, "only {} clearly different kinds of thing", kinds.len());
}

#[test]
fn any_law_can_be_switched_off() {
    for i in 0..LAWS.len() {
        let ways = Ways { off: 1 << i, ..Ways::earth() };
        let mut c = Chance::new(9, "test", i as u64);
        for _ in 0..150 {
            sound(&random_work(&mut c, &ways).0, &ways);
        }
    }
}

/// `matter_cases.txt` is written by `prototypes/world-lab/trials/matter-cases.mjs`.
#[test]
fn the_same_work_gives_the_same_matter_as_the_prototype() {
    let numbers = |s: &str| s.split(' ').skip(1).map(|v| v.parse().unwrap()).collect::<Vec<f64>>();
    let same = |what: &str, a: &[f64], b: &[f64], case: &str| {
        assert_eq!(a.len(), b.len());
        for (i, (x, y)) in a.iter().zip(b).enumerate() {
            assert!((x - y).abs() <= 1e-9 * (1.0 + y.abs()), "{what} {i}: {x} here, {y} there, in {case}");
        }
    };
    let state = |t: &Lump| {
        let rest = [
            t.wet,
            t.fizz,
            t.carb,
            t.heat,
            t.weave,
            t.bond,
            t.grain,
            t.cooked,
            t.foul,
            t.sour,
            t.chill,
            f64::from(u8::from(t.molten)),
        ];
        t.of.iter().copied().chain(rest).collect::<Vec<_>>()
    };
    let (mut worlds, mut ways, mut t, mut ran, mut case, mut cases) = (vec![], Ways::earth(), Lump::default(), None, "", 0);
    let named = |k: &str, by: &str| nature::ALL.iter().find(|(n, _)| *n == k).unwrap().1().scale(by.parse().unwrap());
    for line in include_str!("matter_cases.txt").lines() {
        let w: Vec<&str> = line.split(' ').collect();
        match w[0] {
            "ways" => {
                let (mut v, mut x) = (numbers(line).into_iter(), Ways::earth());
                x.flux.iter_mut().for_each(|f| f.pull = v.next().unwrap());
                x.alloy.iter_mut().for_each(|a| [a.best, a.lift, a.drop] = [(); 3].map(|()| v.next().unwrap()));
                [x.steel.best, x.steel.lift, x.steel.quench] = [(); 3].map(|()| v.next().unwrap());
                worlds.push(x);
            }
            "case" => (case, ways, t, cases) = (line, worlds[w[1].parse::<usize>().unwrap()].clone(), named(w[2], w[3]), cases + 1),
            "mix" => t = mix(&t, &named(w[1], w[2])),
            "fire" => {
                let v = numbers(line);
                let fire = Fire {
                    heat: v[0],
                    hours: v[1],
                    air: v[2],
                    damp: v[3],
                    dunk: v[4] > 0.0,
                };
                (t, ran, _) = heat(&t, fire, &ways);
            }
            "bead" => same("bead", &state(&ran.expect(case)), &numbers(line), case),
            "keep" => t = ran.unwrap(),
            // The prototype's hands judge by Earth's ways, also in a strange world.
            "pound" => t = crush(&t),
            "soak" => t = wet(&t, numbers(line)[0]),
            "wash" => t = wash(&t, &Ways::earth()).0,
            "wait" => t = wait(&t, 60, 1.0, 0.8, &ways),
            "is" => same("lump", &state(&t), &numbers(line), case),
            "feels" => {
                let f = feel(&t, &ways);
                let felt = [
                    f.hard,
                    f.tough,
                    f.shape,
                    f.stick,
                    f64::from(u8::from(f.flows)),
                    f.dens,
                    f.edge,
                    f.bend,
                    f.burns,
                    f.food,
                    f.harm,
                    f.soak,
                    f.shine,
                    f.clear,
                    f.carries,
                    f.melts,
                    f.wetness,
                    f.metal,
                    f.living,
                    f.earth,
                ];
                same("feel", &felt, &numbers(line), case);
            }
            other => panic!("unknown line {other}"),
        }
    }
    assert_eq!(cases, 240);
    assert_eq!(ABOUT.len(), COUNT);
}
