//! Seven things a body can do with a thing, the ways hands can change it, and what a person senses of a change.

use super::grid::*;
use aimpire_core::chance::Chance;

/// What bare hands give.
const BARE: [[f32; 3]; 7] = [[0.35, 0.0, 0.0], [0.0; 3], [0.0; 3], [0.0, 0.1, 0.0], [0.0, 0.15, 0.0], [0.0, 0.25, 0.0], [0.0, 0.12, 0.0]];

/// Water, food and warmth from one doing: 0 dip and carry, 1 lie under, 2 sit on it on water, 3 swing, 4 push, 5 climb, 6 pull through shallows.
pub fn outcome(o: &Grid, doing: usize) -> [f32; 3] {
    if o.cells() == 0 {
        return BARE[doing];
    }
    let (weight, g) = (o.weight(), o.handle());
    match doing {
        0 => {
            let left = o.held(g, 0.4 + o.keeps(false).0 as f32 * 0.12 + weight * 0.05);
            let soaked = left.stuff.iter().filter(|k| **k == 4).count() as f32 * 0.02;
            [(left.keeps(false).0 as f32 * 0.3 + soaked - left.weight() * 0.03).max(0.05), 0.0, 0.0]
        }
        1 => [0.0, 0.0, cover(&o.stand())],
        2 => match o.held(g, 0.9).floats(4.0) {
            None => [0.0, 0.0, -0.3],
            Some((deep, wide, dry)) => {
                let fish = if wide < 3 { 0.1 } else { 0.8 + 0.22 * wide.min(8) as f32 - 0.12 * deep as f32 };
                [0.0, fish, if dry > 0 { 0.0 } else { -0.15 }]
            }
        },
        3 | 4 => {
            let hand = (g % S) as f32;
            let swing = |l: &Grid| (0..N).filter(|i| l.full(*i)).map(|i| WEIGHT[l.stuff[i] as usize] * ((i % S) as f32 - hand + 0.5)).sum::<f32>();
            let tip = |l: &Grid| (0..N).filter(|i| l.full(*i)).map(|i| i % S).max().unwrap_or(0);
            let tired = (9.0 / weight.max(1.0)).min(1.0);
            let load = if doing == 3 { 0.5 + swing(o) * tired * 0.045 } else { 0.6 + (tip(o) as f32 - hand) * 0.12 };
            let left = o.held(g, load);
            let end: Vec<usize> = (0..S).map(|y| at(tip(&left), y)).filter(|i| left.full(*i)).collect();
            let hard = end.iter().map(|i| HARD[left.stuff[*i] as usize]).fold(f32::MAX, f32::min);
            let food = if doing == 3 {
                let blow = swing(&left) * tired * hard / 8.0 / (end.len() as f32).sqrt();
                0.1 + 2.7 * blow / (blow + 14.0)
            } else {
                0.15 + 2.4 * ((tip(&left) as f32 - hand) / 9.0).min(1.0) * (hard / 5.0).min(1.0) / end.len() as f32 * tired
            };
            [0.0, food, 0.0]
        }
        5 => {
            let left = o.stand();
            let tops: Vec<usize> = (0..S).map(|x| (0..S).rev().find(|y| left.full(at(x, *y))).map_or(0, |y| y + 1)).collect();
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
        _ => {
            let left = o.held(g, 0.7 + weight * 0.06);
            let (kept, open) = left.keeps(true);
            [0.0, if kept > 0 && open > 0 { 0.12 + 0.3 * kept.min(open) as f32 - left.weight() * 0.02 } else { 0.05 }, 0.0]
        }
    }
}

/// How warm and dry it is under it: roof over the body, walls beside it, and room for more people.
fn cover(up: &Grid) -> f32 {
    let free = |x: usize| (0..3).all(|y| !up.full(at(x, y)));
    let tight = |i: usize| up.full(i) && !up.leaks(i);
    let mut best: f32 = 0.0;
    for x in (0..S - 1).filter(|x| free(*x) && free(x + 1)) {
        let roof = [x, x + 1].iter().filter(|q| (3..S).any(|y| tight(at(**q, y)))).count() as f32 * 0.5;
        let mut sides = 0.0;
        for y in 0..3 {
            for wall in [(0..x).find(|q| up.full(at(*q, y))), (x + 2..S).find(|q| up.full(at(*q, y)))].into_iter().flatten() {
                sides += if up.leaks(at(wall, y)) { 0.5 } else { 1.0 };
            }
        }
        let lowest_tight = |q: usize| (3..S).map(|y| at(q, y)).find(|i| up.full(*i)).is_some_and(tight);
        let more = if roof == 1.0 { (x + 2..S).take_while(|q| free(*q) && lowest_tight(*q)).count() } else { 0 };
        best = best.max(roof * 1.1 + sides * 0.2 + more as f32 * 0.3);
    }
    best
}

fn pick<T: Copy>(from: &[T], luck: &mut Chance) -> T {
    from[luck.below(from.len())]
}

/// One change picked by chance: put on a piece, knock one off, break a cell, join another thing on, turn, flip, or hold in fire.
pub fn change(o: &mut Grid, other: Option<&Grid>, stuff: &[u8], luck: &mut Chance) {
    let full: Vec<usize> = (0..N).filter(|i| o.full(*i)).collect();
    let mut kind = if full.is_empty() { 0 } else { pick(&[0, 0, 0, 0, 1, 2, 3, 4, 5, 6], luck) };
    if kind == 3 && other.is_none() {
        kind = 0;
    }
    match kind {
        0 => put_on(o, &full, stuff, luck),
        1 => {
            let piece = o.piece[pick(&full, luck)];
            for i in full {
                if o.piece[i] == piece {
                    o.set(i, 0, 0);
                }
            }
        }
        2 => {
            let i = pick(&full, luck);
            let piece = o.piece[i];
            o.set(i, 0, 0);
            split(o, piece);
        }
        3 => join(o, other.expect("checked above"), luck),
        4 | 5 => {
            let was = o.clone();
            *o = Grid::default();
            for i in full {
                let (x, y) = (i % S, i / S);
                let to = if kind == 4 { at(y, S - 1 - x) } else { at(S - 1 - x, y) };
                o.set(to, was.stuff[i], was.piece[i]);
            }
        }
        _ => {
            for i in full {
                o.stuff[i] = match o.stuff[i] {
                    3 => 7,
                    1 | 4 | 5 => 8,
                    k => k,
                };
            }
        }
    }
}

/// Bent branches and hollow shells lie around too.
const BENT: [(u8, &[(i32, i32)]); 3] = [
    (1, &[(0, 0), (0, 1), (0, 2), (1, 0)]),
    (1, &[(0, 0), (1, 0), (2, 0), (2, 1)]),
    (6, &[(0, 1), (0, 0), (1, 0), (2, 0), (2, 1)]),
];

fn put_on(o: &mut Grid, full: &[usize], stuff: &[u8], luck: &mut Chance) {
    let fits = |o: &Grid, cells: &[(i32, i32)]| {
        cells
            .iter()
            .all(|(x, y)| (0..S as i32).contains(x) && (0..S as i32).contains(y) && !o.full(at(*x as usize, *y as usize)))
    };
    let place = |o: &mut Grid, cells: &[(i32, i32)], k: u8| {
        let piece = o.unused_piece();
        for (x, y) in cells {
            o.set(at(*x as usize, *y as usize), k, piece);
        }
    };
    let bent: Vec<_> = BENT.iter().filter(|b| stuff.contains(&b.0)).collect();
    if luck.unit() < 0.15 && !bent.is_empty() {
        let (k, shape) = *pick(&bent, luck);
        let mirrored = luck.unit() < 0.5;
        for _ in 0..12 {
            let (dx, dy) = (luck.below(10) as i32, luck.below(9) as i32);
            let cells: Vec<_> = shape.iter().map(|(x, y)| (dx + if mirrored { 2 - x } else { *x }, dy + y)).collect();
            if fits(o, &cells) && (full.is_empty() || cells.iter().any(|(x, y)| near(at(*x as usize, *y as usize)).any(|j| o.full(j)))) {
                return place(o, &cells, k);
            }
        }
    }
    let k = pick(stuff, luck);
    let long = match k {
        1 => 2 + luck.below(4),
        2 | 3 => 1 + luck.below(2),
        4 => 2 + luck.below(3),
        5 => 2 + luck.below(2),
        _ => 1 + luck.below(3),
    } as i32;
    let upright = luck.unit() < 0.5;
    let fat = i32::from(k == 2 && long == 2 && luck.unit() < 0.5);
    for _ in 0..12 {
        let (x, y) = if full.is_empty() {
            (3 + luck.below(3) as i32, 2 + luck.below(3) as i32)
        } else {
            let i = pick(full, luck);
            let (dx, dy) = pick(&[(1, 0), (-1, 0), (0, 1), (0, -1)], luck);
            let back = luck.below(long as usize) as i32;
            let (x, y) = ((i % S) as i32 + dx, (i / S) as i32 + dy);
            if upright {
                (x, y - back)
            } else {
                (x - back, y)
            }
        };
        let cells: Vec<_> = (0..long).flat_map(|q| (0..=fat).map(move |f| if upright { (x + f, y + q) } else { (x + q, y + f) })).collect();
        if fits(o, &cells) {
            return place(o, &cells, k);
        }
    }
}

/// A piece broken in the middle becomes two pieces. Otherwise its halves would hold each other up through thin air.
fn split(o: &mut Grid, piece: u8) {
    let mut left: Vec<usize> = (0..N).filter(|i| o.full(*i) && o.piece[*i] == piece).collect();
    let mut name = piece;
    while let Some(start) = left.pop() {
        let mut open = vec![start];
        while let Some(i) = open.pop() {
            o.piece[i] = name;
            for j in near(i) {
                if let Some(k) = left.iter().position(|l| *l == j) {
                    open.push(left.swap_remove(k));
                }
            }
        }
        name = o.unused_piece();
    }
}

fn join(o: &mut Grid, other: &Grid, luck: &mut Chance) {
    for _ in 0..12 {
        let (dx, dy) = (luck.below(13) as i32 - 6, luck.below(13) as i32 - 6);
        let cells: Vec<(usize, i32, i32)> = (0..N).filter(|i| other.full(*i)).map(|i| (i, (i % S) as i32 + dx, (i / S) as i32 + dy)).collect();
        let inside = |v: i32| (0..S as i32).contains(&v);
        if !cells.iter().all(|(_, x, y)| inside(*x) && inside(*y) && !o.full(at(*x as usize, *y as usize))) {
            continue;
        }
        let to = |x: i32, y: i32| at(x as usize, y as usize);
        if !cells.iter().any(|(_, x, y)| near(to(*x, *y)).any(|j| o.full(j))) {
            continue;
        }
        let mut names = [0u8; 256];
        let mut top = o.piece.iter().copied().max().unwrap_or(0);
        for (i, x, y) in cells {
            let name = &mut names[other.piece[i] as usize];
            if *name == 0 {
                top = top.saturating_add(1);
                *name = top;
            }
            o.set(to(x, y), other.stuff[i], *name);
        }
        return;
    }
}

/// Where the change was made, how big it was, what the stuff is like, what it touches, and the size before and after.
pub fn sense(from: &Grid, to: &Grid, out: &mut [f32]) {
    let (a, b) = (size(from), size(to));
    let (mut added, mut gone, mut x, mut y, mut below, mut touch) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    let (mut stuff, mut met) = ([0.0f32; 5], [0.0f32; 3]);
    for i in 0..N {
        let (was, is) = (from.stuff[i], to.stuff[i]);
        if was == is && (was == 0 || from.piece[i] == to.piece[i]) {
            continue;
        }
        let (k, sign) = if is != 0 { (is as usize, 1.0) } else { (was as usize, -1.0) };
        if is != 0 {
            added += 1.0;
        } else {
            gone += 1.0;
        }
        x += (i % S) as f32;
        y += (i / S) as f32;
        for (sum, v) in stuff.iter_mut().zip([HARD[k] / 8.0, WEIGHT[k] / 2.6, f32::from(u8::from(LEAKS[k])), GRIP[k] / 4.0, PULL[k] / 9.0]) {
            *sum += sign * v;
        }
        if is != 0 {
            if i >= S && !to.full(i - S) {
                below += 1.0;
            }
            for j in near(i).filter(|j| from.full(*j) && to.full(*j) && to.piece[*j] != to.piece[i]) {
                let o = from.stuff[j] as usize;
                touch += 1.0;
                for (sum, v) in met.iter_mut().zip([GRIP[o].max(GRIP[k]) / 4.0, PULL[o] / 9.0, HARD[o] / 8.0]) {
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
        from.weight() / 30.0,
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

fn size(o: &Grid) -> Size {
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
