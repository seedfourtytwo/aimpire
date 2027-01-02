//! Stars that fall, and the iron they leave.

use aimpire_core::{
    chance::Chance,
    craft::{change::change, outcome, thing::spot, Kind, Place, Thing},
    deed::Deed,
    matter::{nature, Ways},
    people::{
        body::far,
        gifts,
        stars::STAR,
        strangers::{GRABS, HANDS},
        What,
    },
    weather::{star::waits, Dials, Island, DAY_STEPS, YEAR},
    world::World,
};

fn kind(name: &str) -> Kind {
    Kind::new(&nature::ALL.iter().find(|n| n.0 == name).expect("a stuff").1(), &Ways::earth())
}

#[test]
fn they_fall_seldom_and_leave_a_pit_with_a_few_pieces() {
    let (mut fell, mut years) = (0, 0);
    for seed in 0..12 {
        let mut l = Island::new(seed, Dials::default());
        for _ in 0..3 * YEAR {
            let (was, before) = (l.fell, l.rock.clone());
            l.pass_day();
            if l.fell != was {
                let s = l.stars.last().expect("its pieces lie there");
                let at = s.cell as usize;
                assert!((5..=9).contains(&s.left) && l.is_land(at), "{s:?}");
                assert!(l.rock[at] <= before[at] && l.rock.iter().zip(&before).any(|(a, b)| a > b), "a pit and a rim");
                fell += 1;
            }
        }
        years += 3;
    }
    let each = fell as f32 / years as f32;
    assert!((0.2..2.0).contains(&each), "{each} a year");
}

/// Iron is soft beside flint when it is pure. What falls has coal in it and cooled fast.
#[test]
fn an_iron_tip_does_better_than_a_stone_one() {
    let (star, flint) = (kind("star"), kind("flint"));
    assert!(star.is_metal() && star.hard > flint.hard && star.pull > flint.pull);
    // Hands that try this and that, and keep what does better. With iron they may use as much of it as three pieces.
    let best = |with: bool| {
        let mut place = Place::new(Ways::earth(), &[]);
        let lies = |n: usize| ["granite", "flint", "wood", "reed", "resin", "hide"].contains(&nature::ALL[n].0) || with && n == STAR;
        place.around = gifts::stuffs().iter().enumerate().filter(|(n, _)| lies(*n)).map(|(_, k)| k.clone()).collect();
        let iron = |t: &Thing| t.stuff.iter().filter(|s| **s > 0 && t.kinds[**s as usize - 1].from >> STAR & 1 == 1).count();
        let mut sum = 0.0;
        for seed in 0..6 {
            let mut luck = Chance::new(seed, "hands", 0);
            let (mut had, mut most) = (Thing::default(), 0.0);
            for _ in 0..9000 {
                let mut t = had.clone();
                (0..1 + luck.below(3)).for_each(|_| change(&mut t, None, &place, &mut luck));
                let food = outcome(&t, 4, 1.0)[1];
                if food > most && iron(&t) <= 3 {
                    (had, most) = (t, food);
                }
            }
            sum += most / 6.0;
        }
        sum
    };
    let (iron, stone) = (best(true), best(false));
    println!("a pole brings {iron} food with iron, {stone} without");
    assert!(iron > stone * 1.1, "{iron} for {stone}");
}

#[test]
fn a_people_makes_no_more_of_it_than_it_has() {
    let mut w = World::new(4);
    let of = |cells: usize| {
        let mut t = Thing::default();
        let n = t.number(&gifts::stuffs()[STAR]);
        (0..cells).for_each(|x| t.set(spot(x, 0), n, 1));
        t
    };
    let t = &mut w.people.tribes[0];
    assert!(!t.can(&of(1)) && t.own() >> STAR & 1 == 0);
    t.have[STAR] = 2;
    assert!(t.can(&of(2)) && !t.can(&of(3)) && t.own() >> STAR & 1 == 1);
}

/// Every piece is somewhere: on the ground, in somebody's arms or at a home. None appears, and weather takes at most a few.
#[test]
fn people_fetch_the_pieces_and_none_is_made_up() {
    let mut fetched = 0;
    for seed in [3, 5, 8] {
        let mut w = World::new(seed);
        let home = w.people.tribes[0].home;
        let dry = |x: f32, z: f32| w.land.height(x, z) > 1.0;
        let (x, z) = (7..14)
            .flat_map(|r| (0..12).map(move |a| (r as f32, a as f32 * 0.52)))
            .map(|(r, a)| (home[0] + r * a.cos(), home[1] + r * a.sin()))
            .find(|(x, z)| dry(*x, *z))
            .expect("dry land near a home");
        let call = |w: &mut World| {
            w.act(Deed::Star {
                at: [x, 0.0, z].map(|v| (v * 1000.0) as i32),
            })
        };
        call(&mut w);
        let all = |w: &World| {
            let lies: u32 = w.land.island.stars.iter().map(|s| u32::from(s.left)).sum();
            let arms = w.people.bodies.iter().filter(|b| b.carries).count() as u32;
            lies + arms + w.people.tribes.iter().map(|t| u32::from(t.have[STAR])).sum::<u32>()
        };
        let began = all(&w);
        assert!(began >= 5 && waits(&w.land.island) > 0);
        call(&mut w);
        assert_eq!(all(&w), began, "the god can't call another so soon");
        let fell = w.land.island.fell;
        for _ in 0..14 * DAY_STEPS {
            w.pass();
            if w.land.island.fell != fell {
                break;
            }
            assert!(all(&w) <= began);
        }
        let who = w.people.bodies.len();
        println!(
            "land {seed}: {began} pieces {:.0} m from home; day {}, {who} people, {:?}",
            far(home, [x, z]),
            w.step / DAY_STEPS,
            w.land.island.stars
        );
        fetched += w.people.tribes.iter().map(|t| u32::from(t.have[STAR])).sum::<u32>();
    }
    assert!(fetched >= 4, "{fetched}");
}

/// Whoever expects much of taking, or of giving, does it with a piece of iron too. It is in one place only, and the loser can do less.
#[test]
fn a_piece_can_be_taken_or_given() {
    let tried = |deed: usize, seed: u64| {
        let mut w = World::new(seed);
        // Who takes stands where the others live. Who gives carries one there.
        let gives = deed == HANDS;
        let home = w.people.tribes[1].home;
        w.people.tribes[usize::from(!gives)].have[STAR] = 3;
        let b = w.people.bodies.iter_mut().find(|b| b.tribe == 0 && b.days(w.step) >= 14).expect("somebody grown");
        b.at = [home[0] + 1.0, home[1]];
        (b.carries, b.spare, b.wants) = (gives, 0.0, [0.1; 3]);
        b.toward[1].worth[deed] = 1.5;
        // At homes, in arms, and let fall on the way.
        let count = |w: &World| {
            let homes = w.people.tribes.iter().map(|t| t.have[STAR]).chain(w.land.island.stars.iter().map(|s| s.left));
            homes.map(u32::from).sum::<u32>() + w.people.bodies.iter().filter(|b| b.carries).count() as u32
        };
        let began = count(&w);
        for _ in 0..DAY_STEPS / 8 {
            w.pass();
        }
        assert_eq!(count(&w), began, "none lost, none made up");
        let told = |t: &aimpire_core::people::Tale| matches!(t.what, What::Dealt { deed: d, star: true, won: true, .. } if d as usize == deed);
        w.people.tales.iter().any(told)
    };
    for deed in [HANDS, GRABS] {
        let times = (1..=8).filter(|seed| tried(deed, *seed)).count();
        println!("deed {deed}: {times} of 8");
        assert!(times >= 2, "deed {deed}: only {times} of 8");
    }
}

/// One that is called down kills whoever stands there and hurts those beside them.
#[test]
fn it_kills_where_it_comes_down() {
    let dead = |off: f32| {
        (1..=6)
            .filter(|seed| {
                let mut w = World::new(*seed);
                let (who, at) = w
                    .people
                    .bodies
                    .iter()
                    .map(|b| (b.id, b.at))
                    .find(|(_, at)| w.land.height(at[0] + off, at[1]) > 0.5)
                    .expect("somebody on dry ground");
                w.act(Deed::Star {
                    at: [at[0] + off, 0.0, at[1]].map(|v| (v * 1000.0) as i32),
                });
                (0..30).for_each(|_| w.pass());
                w.people.body(who).is_none_or(|b| b.strength <= 0.0)
            })
            .count()
    };
    let (there, beside) = (dead(0.0), dead(4.0));
    println!("{there} of 6 where it falls, {beside} of 6 four metres off");
    assert!(there >= 5 && beside <= 2);
}

/// What draws people to it is what it did for them. Those it never helped lose interest, and nobody forgets that it did.
#[test]
fn a_piece_is_worth_what_it_did() {
    let mut w = World::new(2);
    let began = w.people.tribes[0].prizes;
    w.people.tribes[0].have[STAR] = 1;
    // They can't make anything good of it on the first evenings.
    (0..3 * DAY_STEPS).for_each(|_| w.pass());
    let (had, never) = (w.people.tribes[0].prizes, w.people.tribes[1].prizes);
    println!("{began} at first, {had} for those who had one, {never} for the others");
    assert!(had != began && never == began);
}
