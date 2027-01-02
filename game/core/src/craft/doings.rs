//! What a body can do with a thing, and what it gets from that. Quick physics, good enough to live by.

use super::thing::{near, spot, Thing, N, S};

pub const DOINGS: usize = 11;

/// What bare hands give.
const BARE: [[f32; 3]; DOINGS] = [
    [0.35, 0.0, 0.0],
    [0.0; 3],
    [0.0; 3],
    [0.0, 0.1, 0.0],
    [0.0, 0.15, 0.0],
    [0.0, 0.25, 0.0],
    [0.0, 0.12, 0.0],
    [0.0; 3],
    [0.0; 3],
    [0.0; 3],
    [0.0; 3],
];

/// Water, food and warmth from one doing: 0 dip and carry, 1 lie under, 2 sit on it on water, 3 swing, 4 push, 5 climb, 6 pull through shallows,
/// 7 eat it, 8 burn it to sit beside, 9 hang it around the shoulders, 10 leave food with it. What
/// the last one is good for shows only when somebody eats from it (`people/stores.rs`).
pub fn outcome(o: &Thing, doing: usize) -> [f32; 3] {
    if o.cells() == 0 {
        return BARE[doing];
    }
    let (weight, g) = (o.weight(), o.handle());
    match doing {
        0 => {
            let left = o.held(g, 0.4 + o.keeps(false).0 as f32 * 0.12 + weight * 0.03, true);
            let soaked = (0..N).filter(|i| left.full(*i) && left.leaks(*i)).count() as f32 * 0.02;
            [(plenty(left.keeps(false).0, 3.8, 8.0) + soaked - left.weight() * 0.03).max(0.05), 0.0, 0.0]
        }
        1 => [0.0, 0.0, cover(&o.stand(0.0).upright())],
        2 => {
            let left = o.held(g, 0.9, true);
            match left.floats(4.0) {
                None => [0.0, 0.0, -0.3],
                Some((deep, wide, dry)) => {
                    // Floating only brings you to the fish. From a steady raft two hands catch some; more takes something on it that lets water
                    // through and keeps fish in.
                    let steady = (wide.saturating_sub(2) as f32 / 4.0).min(1.0);
                    let (kept, open) = left.keeps(true);
                    let fish = 0.1 + 0.9 * steady + steady * plenty(kept.min(open), 2.4, 4.0) - 0.05 * deep as f32;
                    [0.0, fish, if dry > 0 { 0.0 } else { -0.15 }]
                }
            }
        }
        3 | 4 => {
            let hand = (g % S) as f32;
            let swing = |l: &Thing| (0..N).filter(|i| l.full(*i)).map(|i| l.weigh(i) * ((i % S) as f32 - hand + 0.5)).sum::<f32>();
            let tip = |l: &Thing| (0..N).filter(|i| l.full(*i)).map(|i| i % S).max().unwrap_or(0);
            let tired = (9.0 / weight.max(1.0)).min(1.0);
            let load = if doing == 3 { 0.5 + swing(o) * tired * 0.045 } else { 0.6 + (tip(o) as f32 - hand) * 0.12 };
            let left = o.held(g, load, false);
            let end: Vec<usize> = (0..S).map(|y| spot(tip(&left), y)).filter(|i| left.full(*i)).collect();
            let hard = end.iter().map(|i| left.at(*i).map_or(0.0, |k| k.hard)).fold(f32::MAX, f32::min);
            let keen = end.iter().map(|i| left.at(*i).map_or(1.0, keen)).fold(f32::MAX, f32::min);
            let food = if doing == 3 {
                let blow = swing(&left) * tired * keen * hard / 8.0 / (end.len() as f32).sqrt();
                0.1 + 2.7 * blow / (blow + 14.0)
            } else {
                0.15 + 2.4 * ((tip(&left) as f32 - hand) / 9.0).min(1.0) * (hard / 5.0).min(1.0) * keen / end.len() as f32 * tired
            };
            [0.0, food, 0.0]
        }
        5 => {
            let left = o.stand(18.0);
            let tops: Vec<usize> = (0..S).map(|x| (0..S).rev().find(|y| left.full(spot(x, *y))).map_or(0, |y| y + 1)).collect();
            let climb = |tops: &mut dyn Iterator<Item = &usize>| {
                let (mut here, mut best) = (0, 0);
                for t in tops {
                    if *t > here + 2 {
                        break;
                    }
                    here = *t;
                    best = best.max(here);
                }
                best
            };
            let best = climb(&mut tops.iter()).max(climb(&mut tops.iter().rev()));
            [0.0, 0.25 + 0.2 * best as f32, 0.0]
        }
        6 => {
            // The more water it sweeps, the harder the water pulls at it.
            let left = o.held(g, 0.7 + weight * 0.06 + o.keeps(true).0 as f32 * 0.04, true);
            let (kept, open) = left.keeps(true);
            [
                0.0,
                if kept > 0 && open > 0 {
                    0.12 + plenty(kept.min(open), 3.0, 6.0) - left.weight() * 0.02
                } else {
                    0.05
                },
                0.0,
            ]
        }
        7 => {
            // Two kilograms fill a belly, if teeth can chew it. What makes ill costs more than food can give.
            let sum = |f: fn(&super::Kind) -> f32| (0..N).filter_map(|i| o.at(i)).map(|k| k.weight * f(k)).sum::<f32>();
            [
                0.0,
                1.1 * (sum(|k| k.food * (1.6 - k.hard).clamp(0.0, 1.0)) / 2.0).min(1.0) - 1.5 * (sum(|k| k.harm) / 2.0).min(1.0) - 0.05,
                0.0,
            ]
        }
        9 => [0.0, 0.0, wrap(o)],
        10 => [0.0; 3],
        _ => {
            let fuel: f32 = (0..N).filter_map(|i| o.at(i)).map(|k| k.weight * k.burns).sum();
            [0.0, 0.0, 1.3 * fuel / (fuel + 2.0)]
        }
    }
}

/// How much better an edge of this does than one of stone. Stone chips, so its edge has to stay thick. What is tough and hard at once can be thin.
/// Nothing that lies on the land is both.
fn keen(k: &super::Kind) -> f32 {
    1.0 + ((k.pull - 5.5) / 2.5).clamp(0.0, 1.0) * ((k.hard - 3.0) / 2.0).clamp(0.0, 1.0)
}

/// More room gives more, but ever less so: a belly fills, and only so many fish swim by. `most` is never reached, `half` cells give half of it.
fn plenty(cells: usize, most: f32, half: f32) -> f32 {
    most * cells as f32 / (cells as f32 + half)
}

/// How warm it is to walk about with it around the shoulders. What bends lies close and keeps the air still; what is stiff stands off.
/// Edges and holes let the wind in, and gaps in the stuff do so too.
fn wrap(o: &Thing) -> f32 {
    // Every stride tugs at it.
    let on = o.held(o.handle(), 0.6 + o.weight() * 0.06, false);
    let close = |i: usize| {
        let k = on.at(i)?;
        let bends = ((k.bend - 0.2) / 0.6).clamp(0.0, 1.0);
        let inside = near(i).filter(|j| on.full(*j)).count() as f32;
        Some(bends * bends * if k.leaks { 0.6 } else { 1.0 } * (inside / 4.0) * (inside / 4.0))
    };
    let close: f32 = (0..N).filter_map(close).sum();
    2.8 * close / (close + 7.0) - 0.02 * on.weight()
}

/// How warm and dry it is under it: roof over the body, walls beside it, and room for more people.
fn cover(up: &Thing) -> f32 {
    let free = |x: usize| (0..3).all(|y| !up.full(spot(x, y)));
    let tight = |i: usize| up.full(i) && !up.leaks(i);
    let mut best: f32 = 0.0;
    for x in (0..S - 1).filter(|x| free(*x) && free(x + 1)) {
        // Wind and rain come in under a high roof.
        let over = |q: usize| (3..S).find(|y| tight(spot(q, *y))).map_or(0.0, |y| 0.5 / (1.0 + 0.2 * (y - 3) as f32));
        let roof = over(x) + over(x + 1);
        let mut sides = 0.0;
        for y in 0..3 {
            for wall in [(0..x).find(|q| up.full(spot(*q, y))), (x + 2..S).find(|q| up.full(spot(*q, y)))].into_iter().flatten() {
                sides += if up.leaks(spot(wall, y)) { 0.5 } else { 1.0 };
            }
        }
        let lowest_tight = |q: usize| (3..S).map(|y| spot(q, y)).find(|i| up.full(*i)).is_some_and(tight);
        let more = if roof > 0.7 { (x + 2..S).take_while(|q| free(*q) && lowest_tight(*q)).count() } else { 0 };
        best = best.max(roof * 1.1 + sides * 0.2 + more as f32 * 0.3);
    }
    best
}
