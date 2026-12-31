//! Knocks, bending and breaking. A thing of cells goes in, what is left of it comes out.
//!
//! - `stuff.rs`: how heavy, strong, springy and brittle one cell of a stuff is, from real matter.
//! - `yard.rs`: the small world where cells push, pull and snap. It knows no words like lever or hammer.
//! - here: the doors, [`strike`] and [`bend`]. Each runs a fixed stretch of time, so it always costs about the same.
//!
//! Known shortcuts: it is flat, dents are forgotten afterwards, and a bend is kept only once it is nearer a corner than a straight line.

pub mod stuff;
pub mod yard;

use crate::{
    craft::{
        thing::{spot, N, S},
        Thing,
    },
    matter::Ways,
};
use stuff::Stuff;
use yard::{Put, Yard};

/// Metres along one cell of a [`Thing`].
pub const CELL: f64 = 0.1;
/// Seconds that a knock is followed for: the blow runs through the longest thing and back.
/// Following it twice as long costs twice as much, and 97 of 100 things break the same way.
const KNOCK: f64 = 0.025;
/// Seconds that hands keep bending. Cold copper needs this long to give.
const BEND: f64 = 0.3;
/// The most pieces of one thing worth handing back. Smaller crumbs than the largest of these are lost.
const PARTS: usize = 6;

/// What a knock left. The largest part comes first.
#[derive(Clone, Debug, Default)]
pub struct Left {
    /// Of the thing that was swung or bent.
    pub it: Vec<Thing>,
    /// Of what it hit.
    pub other: Vec<Thing>,
    /// Places where something broke or came unstuck.
    pub snaps: usize,
}

/// Its cells as the yard wants them, and which cell of the thing each one was.
pub fn cells(thing: &Thing, side: f64, ways: &Ways) -> (Vec<Put>, Vec<usize>) {
    let stuffs: Vec<Stuff> = thing.kinds.iter().map(|k| Stuff::new(k, side, ways)).collect();
    let from: Vec<usize> = (0..N).filter(|i| thing.full(*i)).collect();
    let put = from.iter().map(|i| ((i % S) as i32, (i / S) as i32, stuffs[thing.stuff[*i] as usize - 1], thing.piece[*i])).collect();
    (put, from)
}

/// Bring `it` down at `speed` metres a second on `other`, which lies on hard ground, or on the ground itself.
pub fn strike(it: &Thing, other: Option<&Thing>, speed: f64, ways: &Ways) -> Left {
    let (mut yard, it) = (Yard::new(CELL), it.set_down());
    let other = other.map(Thing::set_down).filter(|o| o.cells() > 0);
    let mut under = vec![];
    let mut high = 0.0;
    if let Some(o) = &other {
        let (put, from) = cells(o, CELL, ways);
        // They meet middle on middle, just apart.
        let shift = middle(o) - middle(&it);
        let top = |x: i32| put.iter().filter(|p| p.0 == x).map(|p| p.1 + 1).max();
        let (own, _) = cells(&it, CELL, ways);
        high = own.iter().filter_map(|p| top(p.0 + shift).map(|t| t - p.1)).max().unwrap_or(0).max(0).into();
        yard.add(&put, 0.0, 0.0);
        under = from;
    }
    let shift = other.as_ref().map_or(0, |o| middle(o) - middle(&it));
    let (put, from) = cells(&it, CELL, ways);
    let first = yard.add(&put, f64::from(shift) * CELL, high * CELL + 0.001);
    yard.throw(usize::from(other.is_some()), 0.0, -speed);
    yard.run(KNOCK);
    Left {
        other: other.map_or(vec![], |o| parts(&yard, &o, 0, &under)),
        it: parts(&yard, &it, first, &from),
        snaps: yard.snaps.len(),
    }
}

/// Hold it fast at one cell and push another, up or down, with `force` newtons. Two strong hands manage about 400.
pub fn bend(it: &Thing, hold: usize, at: usize, force: f64, ways: &Ways) -> Left {
    let (mut yard, (put, from)) = (Yard::new(CELL), cells(it, CELL, ways));
    let find = |i: usize| from.iter().position(|f| *f == i);
    let (Some(hold), Some(at)) = (find(hold), find(at)) else {
        return Left {
            it: vec![it.clone()],
            ..Left::default()
        };
    };
    // High enough that nothing touches the ground.
    yard.add(&put, 0.0, 5.0);
    yard.cells[hold].fixed = true;
    let steps = (BEND / yard.step_time()) as u32;
    for n in 0..steps {
        // Harder and harder, then let go.
        let share = f64::from(n) / f64::from(steps) / 0.8;
        if share >= 1.0 && yard.snaps.is_empty() && !yard.joints.iter().any(yard::Joint::gave) {
            // It only springs back.
            break;
        }
        yard.pushes.clear();
        if share < 1.0 {
            yard.pushes.push(yard::Push { cell: at, fx: 0.0, fy: force * share });
        }
        yard.step();
    }
    Left {
        it: parts(&yard, it, 0, &from),
        other: vec![],
        snaps: yard.snaps.len(),
    }
}

fn middle(o: &Thing) -> i32 {
    let full = || (0..N).filter(|i| o.full(*i)).map(|i| (i % S) as i32);
    (full().min().unwrap_or(0) + full().max().unwrap_or(0)) / 2
}

/// What still hangs together, as things of their own.
fn parts(yard: &Yard, was: &Thing, first: usize, from: &[usize]) -> Vec<Thing> {
    let (whole, piece) = (yard.groups(true), yard.groups(false));
    let mut names: Vec<usize> = (first..first + from.len()).map(|c| whole[c]).collect();
    names.sort_unstable();
    names.dedup();
    let mut out: Vec<Thing> = names
        .iter()
        .map(|name| {
            let own: Vec<usize> = (first..first + from.len()).filter(|c| whole[*c] == *name).collect();
            let spots = folded(yard, &own, first, from).unwrap_or_else(|| own.iter().map(|c| from[c - first]).collect());
            let mut t = Thing {
                kinds: was.kinds.clone(),
                ..Thing::default()
            };
            let mut pieces: Vec<usize> = vec![];
            for (c, to) in own.iter().zip(spots) {
                let k = pieces.iter().position(|p| *p == piece[*c]).unwrap_or_else(|| {
                    pieces.push(piece[*c]);
                    pieces.len() - 1
                });
                t.set(to, was.stuff[from[c - first]], k as u8 + 1);
            }
            t.tidy();
            t
        })
        .collect();
    out.sort_by(|a, b| b.cells().cmp(&a.cells()).then(b.weight().total_cmp(&a.weight())));
    out.truncate(PARTS);
    out
}

/// Where its cells are after a bend, if some joint has turned a corner. Walks from cell to cell, rounding every turn to a quarter.
fn folded(yard: &Yard, own: &[usize], first: usize, from: &[usize]) -> Option<Vec<usize>> {
    let quarter = std::f64::consts::FRAC_PI_2;
    let lead = own[0];
    let turns = |c: usize| ((yard.cells[c].turn - yard.cells[lead].turn) / quarter).round() as i32;
    if own.iter().all(|c| turns(*c) == 0) {
        return None;
    }
    let mut at: Vec<Option<(i32, i32)>> = vec![None; from.len()];
    let old = |c: usize| ((from[c - first] % S) as i32, (from[c - first] / S) as i32);
    at[lead - first] = Some(old(lead));
    let mut open = vec![lead];
    while let Some(a) = open.pop() {
        for j in yard.joints.iter().filter(|j| j.a == a || j.b == a) {
            let b = if j.a == a { j.b } else { j.a };
            let (ax, ay) = at[a - first]?;
            let ((ox, oy), (px, py)) = (old(a), old(b));
            let (dx, dy) = match turns(j.a).rem_euclid(4) {
                0 => (px - ox, py - oy),
                1 => (oy - py, px - ox),
                2 => (ox - px, oy - py),
                _ => (py - oy, ox - px),
            };
            let to = (ax + dx, ay + dy);
            match at[b - first] {
                None => {
                    at[b - first] = Some(to);
                    open.push(b);
                }
                Some(there) if there != to => return None,
                _ => {}
            }
        }
    }
    let spots: Vec<(i32, i32)> = own.iter().map(|c| at[c - first]).collect::<Option<_>>()?;
    let (left, low) = (spots.iter().map(|p| p.0).min()?, spots.iter().map(|p| p.1).min()?);
    let mut to: Vec<usize> = vec![];
    for (x, y) in spots {
        let (x, y) = ((x - left) as usize, (y - low) as usize);
        if x >= S || y >= S || to.contains(&spot(x, y)) {
            return None;
        }
        to.push(spot(x, y));
    }
    Some(to)
}
