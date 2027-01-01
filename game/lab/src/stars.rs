//! What becomes of stars that fall: when, who fetched how many pieces, and what they made of them.

use aimpire_core::{
    people::{stars::STAR, What},
    weather::{Event, DAY_STEPS},
    world::World,
};

fn live(seed: u64, days: u64) -> String {
    let mut w = World::new(seed);
    (0..days * DAY_STEPS).for_each(|_| w.pass());
    let began = w.land.island.day - days as u32;
    let fell: Vec<String> = w
        .land
        .island
        .news
        .iter()
        .filter(|n| n.what == Event::Star && n.day >= began)
        .map(|n| (n.day - began).to_string())
        .collect();
    let fetched: Vec<String> = w
        .people
        .tales
        .iter()
        .filter_map(|t| match t.what {
            What::Fetched { left, .. } => Some(format!("{}:{}({left})", t.step / DAY_STEPS, t.tribe)),
            _ => None,
        })
        .collect();
    let of = |thing: &aimpire_core::craft::Thing| thing.kinds.iter().any(|k| k.from >> STAR & 1 == 1);
    let mut line = format!("{seed}: fell {}; fetched {}\n", fell.join(" "), fetched.join(" "));
    for (t, tribe) in w.people.tribes.iter().enumerate() {
        let own: Vec<u32> = w.people.bodies.iter().filter(|b| b.tribe as usize == t).map(|b| b.id).collect();
        // For each doing where the best they have is made with it: how much that gives, and the best without it.
        let best = |doing: usize, with: bool| {
            let known = own.iter().filter_map(|id| w.people.minds.person(*id)).flat_map(|p| &p.known[doing]);
            known
                .filter(|k| w.people.minds.works.get(&k.work).is_some_and(|o| of(&o.thing) == with))
                .map(|k| k.worth())
                .fold(0.0, f32::max)
        };
        let uses: Vec<String> = (0..tribe.best.len())
            .filter(|d| best(*d, true) > best(*d, false))
            .map(|d| format!("{d}: {:.2} for {:.2}", best(d, true), best(d, false)))
            .collect();
        line += &format!("    people {t}, {} of them, {} pieces; best with it {}\n", own.len(), tribe.have[STAR], uses.join(", "));
    }
    line
}

pub fn run(lands: u64, days: u64) {
    println!("days a star fell; day:people(pieces left) for each piece fetched");
    std::thread::scope(|s| {
        for c in 0..4 {
            s.spawn(move || (c..lands).step_by(4).for_each(|k| print!("{}", live((k + 300) * 7919 + 1, days))));
        }
    });
}
