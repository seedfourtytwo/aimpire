//! What the god shapes has to be found, tried and judged by the people themselves.

use aimpire_core::{
    craft::thing::{spot, N},
    matter::nature,
    minds::End,
    people::{Act, Goal},
    Deed, World,
};

const WOOD: u8 = 10;

/// A roof on two posts.
fn roof(of: u8) -> Vec<u8> {
    let mut cells = vec![0; N];
    (0..4).for_each(|y| (cells[spot(2, y)], cells[spot(8, y)]) = (of + 1, of + 1));
    (1..10).for_each(|x| cells[spot(x, 4)] = of + 1);
    cells
}
fn given(seed: u64, cells: Vec<u8>) -> World {
    let mut w = World::new(seed);
    let at = w.people.tribes[0].home.map(|v| (v * 1000.0) as i32);
    w.act(Deed::Give { at: [at[0] + 2000, 0, at[1]], cells });
    w
}

#[test]
fn they_go_and_look_and_find_their_own_uses() {
    assert_eq!(nature::ALL[WOOD as usize].0, "wood");
    let (mut uses, mut liked, mut went) = (std::collections::BTreeSet::new(), 0, false);
    for seed in 1..=4 {
        let mut w = given(seed, roof(WOOD));
        assert_eq!(w.people.gifts.len(), 1);
        for _ in 0..14400 * 2 {
            w.pass();
            went |= w.people.bodies.iter().any(|b| matches!(b.goal, Goal::Look { .. }));
        }
        let g = &w.people.gifts[0];
        uses.extend(g.uses.iter().map(|u| u.doing));
        let good = g.uses.iter().filter(|u| u.better > 0.05);
        for u in good.clone() {
            let Some(p) = w.people.minds.person(u.who) else { continue };
            let d = u.doing as usize;
            assert!(p.treasure[d].is_some() || p.known[d].iter().any(|k| k.work == g.work) || p.best(d) > 0.0);
        }
        liked += good.count();
        assert!(w.people.signs.iter().all(|s| s.act != Act::Praised));
    }
    assert!(went && uses.len() >= 4, "blank brains think of many uses: {uses:?}");
    assert!(liked > 0, "and some of them are good");
}

#[test]
fn what_cannot_be_is_refused() {
    let mut apart = roof(WOOD);
    apart[spot(5, 8)] = WOOD + 1;
    for cells in [apart, vec![], vec![0; N], vec![200; N], vec![1; 5]] {
        assert!(given(3, cells).people.gifts.is_empty());
    }
    let mut w = World::new(3);
    w.act(Deed::Give {
        at: [90_000_000, 0, 0],
        cells: roof(WOOD),
    });
    assert!(w.people.gifts.is_empty(), "not into the sea");
    let all = w.people.tribes.iter().fold(0, |a, t| a | t.seen);
    if let Some(none) = (0..19).find(|n| all >> n & 1 == 0) {
        assert!(given(3, roof(none)).people.gifts.is_empty(), "not of what no people ever had");
    }
}

#[test]
fn a_dream_comes_to_mind_and_is_weighed() {
    let (mut tried, mut asked) = (0, 0);
    for seed in 1..=4 {
        let mut w = World::new(seed);
        (0..14400).for_each(|_| w.pass());
        let all: Vec<u32> = w.people.bodies.iter().filter(|b| !aimpire_core::people::People::is_carried(b, w.step)).map(|b| b.id).collect();
        for who in &all {
            w.act(Deed::Dream {
                who: *who,
                doing: 1,
                cells: roof(WOOD),
            });
        }
        w.act(Deed::Dream {
            who: 999_999,
            doing: 1,
            cells: roof(WOOD),
        });
        w.act(Deed::Dream {
            who: all[0],
            doing: 200,
            cells: roof(WOOD),
        });
        asked += w.people.minds.dreams.len();
        assert!(w.people.minds.dreams.len() <= all.len());
        let mut done = std::collections::BTreeSet::new();
        for _ in 0..14400 * 3 {
            w.pass();
            done.extend(
                w.people
                    .minds
                    .last_had
                    .iter()
                    .filter(|(who, h)| h.maker == **who && h.touched & aimpire_core::minds::DREAMT != 0)
                    .map(|(who, _)| *who),
            );
        }
        let told = |f: fn(&End) -> bool| w.people.minds.dreamt.iter().filter(|d| f(&d.end)).count();
        assert_eq!(told(|e| matches!(e, End::Tried(_))), done.len(), "every try is told");
        tried += done.len();
    }
    println!("{tried} of {asked} tried what they dreamt");
    assert!(asked > 40 && tried > asked / 20 && tried < asked * 9 / 10, "{tried} of {asked}");
}
