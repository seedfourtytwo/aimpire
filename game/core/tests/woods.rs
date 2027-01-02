//! What living on a land does to it has to add up: woods come back as another kind, seeds travel with whoever ate them, old paths stay.

use aimpire_core::{
    land::{Land, GAP, SIDE},
    marks::Wear,
    part::{Part, Shared},
    weather::{
        woods::{BUSH, FRUIT, LEAF, NEEDLE},
        Dials, DAY_STEPS, YEAR,
    },
    World,
};

fn land() -> Land {
    Land::new(1, Dials::default())
}
/// Cells with a wood on them.
fn woods(land: &Land) -> Vec<usize> {
    let l = &land.island;
    l.order.iter().map(|i| *i as usize).filter(|i| l.plant[*i] > 0.6 && l.wood(*i).is_some()).collect()
}
fn mean(all: &[usize], of: impl Fn(usize) -> f32) -> f32 {
    all.iter().map(|i| of(*i)).sum::<f32>() / all.len() as f32
}

#[test]
fn what_is_cut_comes_back_as_something_else() {
    let (mut cut, mut left) = (land(), land());
    let cells = woods(&cut);
    assert!(cells.len() > 100);
    for i in &cells {
        cut.island.fell(*i, 0.9);
    }
    let of = |l: &Land, s: usize| mean(&cells, |i| l.island.sorts[i][s]);
    let (leaf, bush) = (of(&left, LEAF), of(&left, BUSH));
    let days = |l: &mut Land, n: u32| (0..n).for_each(|_| l.pass_day());
    days(&mut cut, 40);
    assert!(of(&cut, BUSH) > bush + 0.4, "bushes take the light first");
    for _ in 0..4 {
        days(&mut cut, YEAR / 2);
        println!("{:.2?}", [BUSH, NEEDLE, LEAF, FRUIT].map(|s| of(&cut, s)));
    }
    days(&mut left, 2 * YEAR + 40);
    println!(
        "bush {bush:.2}, leaf {leaf:.2} before; untouched {:.2} {:.2} {:.2}, cut {:.2} {:.2} {:.2}",
        of(&left, BUSH),
        of(&left, NEEDLE),
        of(&left, LEAF),
        of(&cut, BUSH),
        of(&cut, NEEDLE),
        of(&cut, LEAF)
    );
    assert!(of(&cut, BUSH) < 0.5, "trees come back");
    let differs = mean(&cells, |i| (0..4).map(|s| (cut.island.sorts[i][s] - left.island.sorts[i][s]).abs()).sum::<f32>() / 2.0);
    assert!(differs > 0.1, "but not the same ones: {differs}");
    let other = |l: &Land| cells.iter().filter(|i| l.island.sorts[**i][LEAF] < l.island.sorts[**i][NEEDLE]).count();
    assert!(other(&cut) > other(&left), "more of it is needle wood: {} against {}", other(&cut), other(&left));
}

#[test]
fn a_path_walked_for_long_stays_and_a_short_one_does_not() {
    let feet = |days: u64| {
        let mut l = land();
        let i = *l.island.order.iter().find(|i| l.island.pool[**i as usize] < 0.01).expect("dry land") as usize;
        let at = [i % SIDE, i / SIDE].map(|v| v as f32 * GAP - Land::reach());
        let worn = |l: &Land| l.marks.worn.iter().copied().fold(0.0, f32::max);
        let night = |l: &mut Land, n: u64| Wear.turn(&mut Shared { step: n * DAY_STEPS, land: l });
        for n in 0..days {
            (0..400).for_each(|_| l.marks.tread(&mut l.island, at));
            night(&mut l, n);
        }
        let was = worn(&l);
        (0..40).for_each(|n| night(&mut l, days + n));
        (was, worn(&l))
    };
    let (long, short) = (feet(60), feet(3));
    println!("walked for 60 days {long:.2?}, for 3 days {short:.2?}");
    assert!(long.1 > 0.3, "{long:?}");
    assert!(short.1 < 0.1, "{short:?}");
}

/// On most lands, trees with fruit come up where people lived, and on the same land without people they do not.
#[test]
fn seeds_go_where_people_go() {
    let more: Vec<(f32, f32)> = std::thread::scope(|s| {
        let all: Vec<_> = (0..4)
            .map(|k| {
                s.spawn(move || {
                    let (mut w, mut alone) = (World::new(k * 7919 + 11), World::new(k * 7919 + 11).land);
                    for _ in 0..50 {
                        (0..DAY_STEPS).for_each(|_| w.pass());
                        alone.pass_day();
                    }
                    let fruit = |l: &Land| l.island.order.iter().map(|i| l.island.sorts[*i as usize][FRUIT]).sum::<f32>() / l.island.order.len() as f32;
                    (fruit(&w.land), fruit(&alone))
                })
            })
            .collect();
        all.into_iter().map(|h| h.join().unwrap()).collect()
    });
    println!("share of fruit trees with people and without: {more:.3?}");
    assert!(more.iter().filter(|m| m.0 > m.1 * 1.5 + 0.02).count() >= 3, "{more:?}");
}
