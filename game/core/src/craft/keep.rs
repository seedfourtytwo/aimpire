//! How long food lasts that is put in or on a thing. Nothing here says which shape is good at it.
//!
//! Food goes bad as living stuff does in `matter/laws.rs`: when it is mild and damp, and not when it is cold, dry or salted. Here it is
//! worked out for every spot where food can lie: rain comes from above, damp from the ground, moving air dries, and every open side lets
//! animals in. So what dries food best is not what guards it best.

use super::thing::{near, spot, Thing, N, S};
use crate::matter::Block;

/// Food that one cell holds and how much fits at most, as food is counted in `doings`: somebody eats about three a day. Bare ground holds
/// what one can keep an eye on.
const MEAL: f32 = 5.0;
const MOST: f32 = 60.0;
const HEAP: f32 = 1.5;
/// The share that goes bad in a day when it is as warm and damp as rot likes it, and the share animals take from an open spot.
const ROTS: f32 = 0.4;
const STOLEN: f32 = 0.5;
/// What is left of that where nothing can get in from outside.
const SHUT: f32 = 0.15;

fn ramp(v: f32, low: f32, high: f32) -> f32 {
    ((v - low) / (high - low)).clamp(0.0, 1.0)
}

/// The share of the food that goes bad in a day. `heat` in degrees; `rain` is how hard it rains and `ground` how wet the ground is, 0 to 1.
pub fn spoils(thing: &Thing, heat: f32, rain: f32, ground: f32) -> f32 {
    let (o, spots) = spots(thing);
    if spots.is_empty() {
        return spoil(&o, None, heat, rain, ground);
    }
    let outside = outside(&o);
    let mut all: Vec<f32> = spots.iter().map(|i| spoil(&o, Some((*i, outside[*i])), heat, rain, ground)).collect();
    // Whoever puts food by takes the better half of the spots.
    all.sort_by(f32::total_cmp);
    let used = all.len().div_ceil(2);
    all[..used].iter().sum::<f32>() / used as f32
}

/// How much food it can keep.
pub fn holds(thing: &Thing) -> f32 {
    let (_, spots) = spots(thing);
    let room = spots.len().div_ceil(2) as f32 * MEAL;
    HEAP.max(MOST * room / (room + MOST))
}

/// The thing as it stands with food on it, and the empty cells where food stays: on top of something, or heaped between two walls.
fn spots(thing: &Thing) -> (Thing, Vec<usize>) {
    if thing.cells() == 0 {
        return (thing.clone(), vec![]);
    }
    let o = thing.stand(3.0).upright();
    let mut lies = [false; N];
    for y in 0..S {
        let mut x = 0;
        while x < S {
            if o.full(spot(x, y)) {
                x += 1;
                continue;
            }
            let end = (x..S).find(|e| o.full(spot(*e, y))).unwrap_or(S);
            let walled = x > 0 && end < S;
            for i in (x..end).map(|q| spot(q, y)) {
                lies[i] = if y == 0 { walled } else { o.full(i - S) || walled && lies[i - S] };
            }
            x = end;
        }
    }
    (o, (0..N).filter(|i| lies[*i]).collect())
}

/// The empty cells that animals can get to from outside: through any gap between the cells, but not through the ground.
fn outside(o: &Thing) -> [bool; N] {
    let mut out = [false; N];
    let edge = |i: usize| i.is_multiple_of(S) || i % S == S - 1 || i / S == S - 1;
    let mut next: Vec<usize> = (0..N).filter(|i| edge(*i) && !o.full(*i)).collect();
    while let Some(i) = next.pop() {
        if !std::mem::replace(&mut out[i], true) {
            next.extend(near(i).filter(|j| !o.full(*j) && !out[*j]));
        }
    }
    out
}

/// The same for one spot and whether it can be got at from outside, or for bare ground.
fn spoil(o: &Thing, at: Option<(usize, bool)>, heat: f32, rain: f32, ground: f32) -> f32 {
    // Twelve degrees less make it about six times slower.
    let warm = ramp(heat, 3.0, 25.0).powi(2).max(0.0);
    let (mut open, mut wet, mut below, mut salt, mut high, mut reach) = (0.75, rain, ground, 0.0, 0, 1.0);
    if let Some((i, out)) = at {
        reach = if out { 1.0 } else { SHUT };
        high = i / S;
        let sides = near(i).filter(|j| o.full(*j)).count() as f32;
        // The air also reaches it through what has gaps.
        let gaps = near(i).filter(|j| o.full(*j) && o.leaks(*j)).count() as f32;
        open = ((4.0 - sides - if high == 0 { 1.0 } else { 0.0 }) + gaps * 0.3).max(0.0) / 4.0;
        let roof = (high + 1..S).map(|y| spot(i % S, y)).filter(|j| o.full(*j)).map(|j| if o.leaks(j) { 0.5 } else { 0.0 });
        wet *= roof.fold(1.0, f32::min);
        below *= match high {
            0 => 1.0,
            1 if o.leaks(i - S) => 0.5,
            _ => 0.0,
        };
        let share = |j: usize| o.at(j).map_or(0.0, |k| (k.lump[Block::Salt] / k.lump.dry().max(1e-6)) as f32);
        salt = near(i).map(share).sum::<f32>() / 4.0;
    }
    // Shut in air does not move, so it dries as little as it lets in.
    let damp = (0.46 - 0.4 * open * reach * (1.0 - wet) * (1.0 - below * 0.5) + 0.4 * wet + 0.35 * below).clamp(0.0, 1.0);
    let rot = ROTS * warm * ramp(damp, 0.2, 0.7) * (1.0 - salt * 14.0).max(0.0);
    // Mice and birds go for what is open and low. In the cold fewer are about, but those are hungry.
    let taken = STOLEN * open * reach * (0.6 + 0.4 * warm) / (1.0 + 0.8 * high as f32);
    (rot + taken + 0.002).min(1.0)
}
