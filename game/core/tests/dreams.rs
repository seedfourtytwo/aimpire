//! A dream puts a thing before somebody's mind. Their own brain decides whether to try it.

use aimpire_core::{
    craft::{thing::spot, Bodies, Kind, Place, Thing},
    matter::{nature::*, Lump, Ways},
    minds::{Habits, Minds, DREAMT},
};

fn roof(of: &Lump) -> Thing {
    let mut t = Thing::default();
    let k = t.number(&Kind::new(of, &Ways::earth()));
    for (y, row) in ["cccccc", "a....b", "a....b", "a....b"].iter().rev().enumerate() {
        row.bytes().enumerate().filter(|(_, c)| *c != b'.').for_each(|(x, c)| t.set(spot(x, y), k, c));
    }
    t
}

/// How many of thirty people try what they dreamt of, and how many of those keep it.
fn dreamers(thing: &Thing, doing: usize) -> (usize, usize) {
    let (mut tried, mut kept) = (0, 0);
    for seed in 0..30 {
        let mut bodies = Bodies::new(Place::new(Ways::earth(), &[wood(), reed(), granite(), clay()]));
        let mut minds = Minds::new(seed, Habits::default());
        let who = minds.birth(0, None, &bodies);
        (1..300).for_each(|s| _ = minds.act(s, who, &[], &mut bodies));
        assert!(minds.inspire(who, doing, thing, &bodies) && !minds.inspire(99, doing, thing, &bodies));
        for s in 300..1200 {
            minds.act(s, who, &[], &mut bodies);
            if minds.last_had[&who].touched & DREAMT != 0 {
                tried += 1;
                kept += usize::from(minds.works.values().any(|w| w.touched & DREAMT != 0));
                break;
            }
        }
        assert!(!minds.dreams.contains_key(&who), "it was tried or has faded");
    }
    (tried, kept)
}

#[test]
fn a_dream_is_weighed_and_not_obeyed() {
    let (good, kept) = dreamers(&roof(&wood()), 1);
    let (bad, _) = dreamers(&roof(&wood()), 9);
    println!("of 30: {good} try a dreamt roof and {kept} keep it; {bad} try to wear it");
    assert!(good > 4 && good < 27 && kept * 2 > good);
}
