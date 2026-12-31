//! What a person sees and feels of a change. Only what eyes and hands could tell; never whether it is a good idea.

use super::thing::{near, Thing, N, S};

pub const SENSES: usize = 30;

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
    out.copy_from_slice(&[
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
