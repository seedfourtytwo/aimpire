//! What a person sees and feels of a change. Only what eyes and hands could tell; never whether it is a good idea.

use super::thing::{near, Thing, N, S};

pub const SENSES: usize = CHANGE + 2 * FACTS;
/// What they feel of the change itself. After it comes how the facts about the thing change, and how they were before.
const CHANGE: usize = 30;

/// Where the change was made, how big it was, what the stuff is like, what it touches, and the size before and after.
pub fn sense(from: &Thing, to: &Thing, out: &mut [f32]) {
    let (a, b) = (size(from), size(to));
    let (mut added, mut gone, mut x, mut y, mut below, mut touch) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    let (mut stuff, mut met) = ([0.0f32; 9], [0.0f32; 3]);
    for i in 0..N {
        let is = to.stuff[i];
        if from.at(i).map(|k| k.look) == to.at(i).map(|k| k.look) && (is == 0 || from.piece[i] == to.piece[i]) {
            continue;
        }
        let (k, sign) = match (to.at(i), from.at(i)) {
            (Some(k), _) => (k, 1.0),
            (None, Some(k)) => (k, -1.0),
            _ => continue,
        };
        if is != 0 {
            added += 1.0;
        } else {
            gone += 1.0;
        }
        x += (i % S) as f32;
        y += (i / S) as f32;
        for (sum, v) in stuff.iter_mut().zip([
            k.hard / 8.0,
            (k.weight / 2.6).min(2.0),
            f32::from(u8::from(k.leaks)),
            k.grip / 4.0,
            k.pull / 9.0,
            k.burns,
            k.food,
            k.bend,
            k.pull_wet / 9.0,
        ]) {
            *sum += sign * v;
        }
        if is != 0 {
            if i >= S && !to.full(i - S) {
                below += 1.0;
            }
            for j in near(i).filter(|j| from.full(*j) && to.full(*j) && to.piece[*j] != to.piece[i]) {
                let Some(o) = from.at(j) else { continue };
                touch += 1.0;
                for (sum, v) in met.iter_mut().zip([o.grip.max(k.grip) / 4.0, o.pull / 9.0, o.hard / 8.0]) {
                    *sum += v;
                }
            }
        }
    }
    let count = f32::max(added + gone, 1.0);
    let (x, y) = (x / count, y / count);
    let (w, h) = ((a.right - a.left + 1.0).max(1.0), (a.top - a.low + 1.0).max(1.0));
    let (wide, high) = (b.right - b.left + 1.0, b.top - b.low + 1.0);
    let yes = |v: bool| f32::from(u8::from(v));
    let mean = |v: f32| if touch > 0.0 { v / touch } else { 0.0 };
    let some = a.cells > 0.0;
    let s = S as f32;
    let (now, was) = (facts(to), facts(from));
    for k in 0..FACTS {
        out[CHANGE + k] = (now[k] - was[k]) * 3.0;
        out[CHANGE + FACTS + k] = was[k];
    }
    out[..CHANGE].copy_from_slice(&[
        added / 5.0,
        gone / 5.0,
        if some { (x - a.left) / w * 2.0 - 1.0 } else { 0.0 },
        if some { (y - a.low) / h * 2.0 - 1.0 } else { 0.0 },
        yes(x < a.left),
        yes(x > a.right),
        yes(y > a.top),
        yes(y < a.low),
        stuff[0] / count,
        stuff[1] / count,
        stuff[2] / count,
        stuff[3] / count,
        stuff[4] / count,
        stuff[5] / count,
        stuff[6] / count,
        stuff[7] / count,
        stuff[8] / count,
        touch / 4.0,
        mean(met[0]),
        mean(met[1]),
        mean(met[2]),
        below / 3.0,
        wide / s,
        high / s,
        (wide - w) / 3.0,
        (high - h) / 3.0,
        a.cells / 40.0,
        (from.weight() / 30.0).min(2.0),
        w / s,
        h / s,
    ]);
}

struct Size {
    left: f32,
    right: f32,
    low: f32,
    top: f32,
    cells: f32,
}

fn size(o: &Thing) -> Size {
    let mut z = Size {
        left: S as f32,
        right: -1.0,
        low: S as f32,
        top: -1.0,
        cells: 0.0,
    };
    for i in (0..N).filter(|i| o.full(*i)) {
        let (x, y) = ((i % S) as f32, (i / S) as f32);
        z = Size {
            left: z.left.min(x),
            right: z.right.max(x),
            low: z.low.min(y),
            top: z.top.max(y),
            cells: z.cells + 1.0,
        };
    }
    z
}

/// How many facts [`facts`] tells.
pub const FACTS: usize = 11;

/// What anybody can tell about a thing by looking at it, shaking it, standing it up and pouring water in. None of them says what it is good for.
pub fn facts(o: &Thing) -> [f32; FACTS] {
    let cells = o.cells() as f32;
    if cells == 0.0 {
        return [0.0; FACTS];
    }
    let hand = o.handle();
    let full = |x: usize, y: usize| o.full(x + y * S);
    let tops: [usize; S] = std::array::from_fn(|x| (0..S).rev().find(|y| full(x, *y)).map_or(0, |y| y + 1));
    let tip = (0..S).rev().find(|x| tops[*x] > 0).unwrap_or(0);
    let end: Vec<&super::Kind> = (0..S).filter_map(|y| o.at(tip + y * S)).collect();
    let under = (0..S).filter(|x| (3..S).any(|y| full(*x, y)) && (0..3).all(|y| !full(*x, y))).count() as f32;
    let climb = |all: &mut dyn Iterator<Item = &usize>| {
        let mut here = 0;
        all.take_while(|t| {
            let on = **t <= here + 2;
            here = if on { **t } else { here };
            on
        })
        .max()
        .copied()
        .unwrap_or(0)
    };
    let steps = climb(&mut tops.iter()).max(climb(&mut tops.iter().rev())) as f32;
    let inner = (0..N).filter(|i| o.full(*i) && near(*i).filter(|j| o.full(*j)).count() == 4).count() as f32;
    let lost = |left: Thing| 1.0 - left.cells() as f32 / cells;
    [
        o.keeps(true).0 as f32 / 8.0,
        o.keeps(false).0 as f32 / 8.0,
        (tip as f32 - (hand % S) as f32) / 6.0,
        end.iter().map(|k| k.hard).fold(f32::MAX, f32::min) / 8.0,
        end.len() as f32 / 5.0,
        under / 5.0,
        lost(o.held(hand, 0.6, false)),
        lost(o.stand(0.0)),
        steps / 5.0,
        inner / 10.0,
        o.weight() / cells,
    ]
}
