//! Cells that really move. Written in: gravity, touch, rubbing, and joints that stretch, give and snap.
//! Not written in: levers, springs, bows, throwing, hammering. Those are what the above adds up to.
//! Metres, kilograms, seconds, newtons, seen from the side. Came from `prototypes/world-lab/forces.js`.

use super::stuff::{step, Stuff};
use crate::maths::{cos64, sin64};

const GRAVITY: f64 = 9.81;
/// How hard two things may be rubbed together before they slide, as a share of how hard they press.
const RUB: f64 = 0.55;
const NONE: usize = usize::MAX;

#[derive(Clone, Debug)]
pub struct Cell {
    pub x: f64,
    pub y: f64,
    /// How far it has turned, and how fast it moves and turns.
    pub turn: f64,
    pub vx: f64,
    pub vy: f64,
    pub spin: f64,
    pub stuff: Stuff,
    /// Which thing it came with, and which piece of that thing.
    pub thing: usize,
    pub piece: u8,
    /// 0 to 1: how badly dented.
    pub hurt: f64,
    /// Held so firmly that it never moves.
    pub fixed: bool,
    fx: f64,
    fy: f64,
    twist: f64,
    /// Cells it hangs on to.
    mates: [usize; 4],
}

impl Cell {
    fn ease(&self) -> f64 {
        if self.fixed {
            0.0
        } else {
            1.0 / self.stuff.mass
        }
    }
    fn push(&mut self, fx: f64, fy: f64, twist: f64) {
        self.fx += fx;
        self.fy += fy;
        self.twist += twist;
    }
}

/// What holds two cells together: two springs along the side they share, so it resists pulling, shearing and bending.
#[derive(Clone, Debug)]
pub struct Joint {
    pub a: usize,
    pub b: usize,
    /// Which way b lies from a: right or up.
    dx: f64,
    dy: f64,
    strong: f64,
    stiff: f64,
    gives: f64,
    /// How far it has given for good.
    bent: f64,
    set: [f64; 4],
    /// Both ends are of one piece; otherwise it only sticks.
    pub one: bool,
}

impl Joint {
    /// Whether it is bent for good.
    pub fn gave(&self) -> bool {
        self.bent > 0.0
    }
}

/// Two cells close enough to touch soon, or a cell and the ground (`NONE`).
#[derive(Clone, Copy)]
struct Close {
    i: usize,
    j: usize,
    slid: f64,
}

/// Something that pushes one cell with a steady force.
#[derive(Clone, Copy, Debug)]
pub struct Push {
    pub cell: usize,
    pub fx: f64,
    pub fy: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Snap {
    pub a: usize,
    pub b: usize,
    /// It broke inside a piece. Otherwise two pieces came unstuck.
    pub broke: bool,
}

/// A cell to be added: where it is in its own thing, what it is and which piece it belongs to.
pub type Put = (i32, i32, Stuff, u8);

pub struct Yard {
    pub side: f64,
    pub gravity: f64,
    pub cells: Vec<Cell>,
    pub joints: Vec<Joint>,
    pub pushes: Vec<Push>,
    pub snaps: Vec<Snap>,
    /// Joules the pushes have put in.
    pub work: f64,
    things: usize,
    close: Vec<Close>,
    /// Steps until closeness must be looked up again.
    fresh: u32,
    /// Room for how each cell is turned, kept so that a step makes no garbage.
    turned: Vec<(f64, f64)>,
}

impl Yard {
    pub fn new(side: f64) -> Self {
        Self {
            side,
            gravity: GRAVITY,
            cells: vec![],
            joints: vec![],
            pushes: vec![],
            snaps: vec![],
            work: 0.0,
            things: 0,
            close: vec![],
            fresh: 0,
            turned: vec![],
        }
    }

    /// Seconds in one step.
    pub fn step_time(&self) -> f64 {
        step(self.side)
    }

    /// Add a thing with its corner at (x, y) metres. Cells side by side hold on to each other. Returns the number of its first cell.
    pub fn add(&mut self, put: &[Put], x: f64, y: f64) -> usize {
        let (first, side) = (self.cells.len(), self.side);
        self.cells.extend(put.iter().map(|(cx, cy, stuff, piece)| Cell {
            x: x + (f64::from(*cx) + 0.5) * side,
            y: y + (f64::from(*cy) + 0.5) * side,
            turn: 0.0,
            vx: 0.0,
            vy: 0.0,
            spin: 0.0,
            stuff: *stuff,
            thing: self.things,
            piece: *piece,
            hurt: 0.0,
            fixed: false,
            fx: 0.0,
            fy: 0.0,
            twist: 0.0,
            mates: [NONE; 4],
        }));
        for (i, (cx, cy, s, piece)) in put.iter().enumerate() {
            for (dx, dy) in [(1, 0), (0, 1)] {
                let Some(j) = put.iter().position(|p| (p.0, p.1) == (cx + dx, cy + dy)) else { continue };
                let (t, one) = (put[j].2, *piece == put[j].3);
                let strong = if one { s.strong.min(t.strong) } else { s.grip.max(t.grip) };
                if strong < 3e3 {
                    continue;
                }
                let stiff = 2.0 / (1.0 / s.stiff + 1.0 / t.stiff);
                let (a, b) = (first + i, first + j);
                for (me, mate) in [(a, b), (b, a)] {
                    let free = self.cells[me].mates.iter().position(|m| *m == NONE).expect("a square has four sides");
                    self.cells[me].mates[free] = mate;
                }
                self.joints.push(Joint {
                    a,
                    b,
                    dx: f64::from(dx),
                    dy: f64::from(dy),
                    strong,
                    stiff: if one { stiff } else { stiff.min(strong * side * 0.5 / 0.03) },
                    gives: if one { s.gives.min(t.gives) } else { 0.0 },
                    bent: 0.0,
                    set: [0.0; 4],
                    one,
                });
            }
        }
        self.things += 1;
        self.fresh = 0;
        first
    }

    /// Set a whole thing moving.
    pub fn throw(&mut self, thing: usize, vx: f64, vy: f64) {
        for c in self.cells.iter_mut().filter(|c| c.thing == thing) {
            (c.vx, c.vy) = (vx, vy);
        }
        self.fresh = 0;
    }

    pub fn run(&mut self, seconds: f64) {
        for _ in 0..(seconds / self.step_time()).round() as u64 {
            self.step();
        }
    }

    /// One small step of time: add up every force, then move.
    pub fn step(&mut self) {
        let h = self.step_time();
        for c in &mut self.cells {
            (c.fx, c.fy, c.twist) = (0.0, 0.0, 0.0);
        }
        for p in &self.pushes {
            self.cells[p.cell].push(p.fx, p.fy, 0.0);
        }
        self.pull_joints(h);
        self.touch(h);
        // A square plate resists turning by a sixth of mass times side squared; 1.5 instead of 6 keeps small steps calm.
        let round = 1.5 / (self.side * self.side);
        for c in self.cells.iter_mut().filter(|c| !c.fixed) {
            let ease = 1.0 / c.stuff.mass;
            c.vx += h * c.fx * ease;
            c.vy += h * (c.fy * ease - self.gravity);
            c.spin += h * c.twist * ease * round;
            c.x += h * c.vx;
            c.y += h * c.vy;
            c.turn += h * c.spin;
        }
        for p in &self.pushes {
            let c = &self.cells[p.cell];
            self.work += h * (p.fx * c.vx + p.fy * c.vy);
        }
    }

    fn pull_joints(&mut self, h: f64) {
        let (side, half) = (self.side, self.side / 2.0);
        // Half of a side carries half of the load.
        let area = side * side * 0.5;
        // What has not turned, and that is most of it, needs no working out.
        let round = |turn: f64| if turn == 0.0 { (1.0, 0.0) } else { (cos64(turn), sin64(turn)) };
        let mut turned = std::mem::take(&mut self.turned);
        turned.clear();
        turned.extend(self.cells.iter().map(|c| round(c.turn)));
        let (cells, snaps) = (&mut self.cells, &mut self.snaps);
        let before = snaps.len();
        self.joints.retain_mut(|j| {
            let ((ca, sa), (cb, sb)) = (turned[j.a], turned[j.b]);
            let (nx, ny) = (j.dx * ca - j.dy * sa, j.dx * sa + j.dy * ca);
            let damp = j.stiff * 0.25 * h;
            let mut worst: f64 = 0.0;
            for c in 0..2 {
                let s = if c == 1 { half } else { -half };
                let (a, b) = (&cells[j.a], &cells[j.b]);
                let (px, py) = (j.dx * half + j.dy * s + j.set[c * 2], j.dy * half + j.dx * s + j.set[c * 2 + 1]);
                let (qx, qy) = (-j.dx * half + j.dy * s, -j.dy * half + j.dx * s);
                let (ax, ay) = (px * ca - py * sa, px * sa + py * ca);
                let (bx, by) = (qx * cb - qy * sb, qx * sb + qy * cb);
                let (dx, dy) = (b.x + bx - a.x - ax, b.y + by - a.y - ay);
                let fx = j.stiff * dx + damp * (b.vx - b.spin * by - a.vx + a.spin * ay);
                let fy = j.stiff * dy + damp * (b.vy + b.spin * bx - a.vy - a.spin * ax);
                cells[j.a].push(fx, fy, ax * fy - ay * fx);
                cells[j.b].push(-fx, -fy, by * fx - bx * fy);
                let pull = j.stiff * (dx * nx + dy * ny);
                let shear = j.stiff * (dy * nx - dx * ny).abs();
                // Things are far stronger squeezed than pulled.
                let stress = (if pull > 0.0 { pull } else { -pull / 8.0 } + shear * 0.5) / area;
                worst = worst.max(stress);
                if j.gives > 0.0 && stress > j.strong * 0.5 {
                    let q = (1.0 - j.strong * 0.5 / stress) * (h * 500.0).min(0.2);
                    j.set[c * 2] += (dx * ca + dy * sa) * q;
                    j.set[c * 2 + 1] += (dy * ca - dx * sa) * q;
                    j.bent += (dx * dx + dy * dy).sqrt() * q / side;
                }
            }
            let frail = |c: &Cell| c.hurt * c.stuff.frail;
            let weak = 1.0 - 0.9 * frail(&cells[j.a]).max(frail(&cells[j.b]));
            let holds = worst / j.strong <= weak * if j.gives > 0.0 { 1.6 } else { 1.0 } && j.bent <= 0.15 + j.gives * 1.2;
            if !holds {
                snaps.push(Snap { a: j.a, b: j.b, broke: j.one });
                for (me, mate) in [(j.a, j.b), (j.b, j.a)] {
                    cells[me].mates.iter_mut().filter(|m| **m == mate).for_each(|m| *m = NONE);
                }
            }
            holds
        });
        self.turned = turned;
        if self.snaps.len() > before {
            self.fresh = 0;
        }
    }

    /// Look up which cells are close enough to touch before the next look.
    fn look(&mut self) {
        let reach = self.side * 1.4;
        let old = std::mem::take(&mut self.close);
        let mut fast: f64 = 0.5;
        for (i, a) in self.cells.iter().enumerate() {
            fast = fast.max((a.vx * a.vx + a.vy * a.vy).sqrt());
            let mut put = |j: usize| {
                let slid = old.binary_search_by_key(&(i, j), |c| (c.i, c.j)).map_or(0.0, |k| old[k].slid);
                self.close.push(Close { i, j, slid });
            };
            for (j, b) in self.cells.iter().enumerate().skip(i + 1) {
                let (dx, dy) = (a.x - b.x, a.y - b.y);
                if dx * dx + dy * dy < reach * reach && !(a.fixed && b.fixed) && !a.mates.contains(&j) {
                    put(j);
                }
            }
            if a.y < reach && !a.fixed {
                put(NONE);
            }
        }
        self.fresh = (self.side * 0.1 / (fast * self.step_time())).clamp(1.0, 1000.0) as u32;
    }

    /// Cells push back when they touch, and rub until pushed too hard.
    /// A hard thing pressed on a softer one dents it, and what is dented and frail breaks sooner.
    fn touch(&mut self, h: f64) {
        if self.fresh == 0 {
            self.look();
        }
        self.fresh -= 1;
        let (side, half, cells) = (self.side, self.side / 2.0, &mut self.cells);
        for c in &mut self.close {
            let (i, ground) = (c.i, c.j == NONE);
            let a = &cells[i];
            let b = if ground { None } else { Some(&cells[c.j]) };
            let (nx, ny, apart) = match b {
                None => (0.0, 1.0, a.y + half),
                Some(b) => {
                    let (dx, dy) = (a.x - b.x, a.y - b.y);
                    let d = (dx * dx + dy * dy).sqrt().max(1e-9);
                    (dx / d, dy / d, d)
                }
            };
            let deep = side - apart;
            if deep <= 0.0 {
                c.slid = 0.0;
                continue;
            }
            // The ground is as hard as whatever lands on it.
            let other = b.map_or(a.stuff, |b| b.stuff);
            let stiff = 0.5 * a.stuff.stiff.min(other.stiff);
            let damp = 1.1 * (stiff / (a.ease() + b.map_or(0.0, Cell::ease))).sqrt();
            let (bvx, bvy, spin) = b.map_or((0.0, 0.0, 0.0), |b| (b.vx, b.vy, b.spin));
            let (ux, uy) = (a.vx - bvx, a.vy - bvy);
            let press = (stiff * deep - damp * (ux * nx + uy * ny)).max(0.0);
            let slide = uy * nx - ux * ny - (a.spin + spin) * half;
            c.slid += slide * h;
            let (hold, most) = (stiff * 0.5, RUB * press);
            let mut rub = -hold * c.slid - damp * 0.5 * slide;
            if rub.abs() > most {
                rub = rub.clamp(-most, most);
                c.slid = -rub / hold;
            }
            let (fx, fy) = (press * nx - rub * ny, press * ny + rub * nx);
            let soft = if ground || a.stuff.dent < other.dent { i } else { c.j };
            cells[i].push(fx, fy, -rub * half);
            if !ground {
                cells[c.j].push(-fx, -fy, -rub * half);
            }
            // Only a small part of a side really touches.
            let (sharp, s) = (press / (side * side * 0.12), &mut cells[soft]);
            let dents = s.stuff.dent;
            if sharp > dents * if ground { 2.0 } else { 1.0 } {
                let more = ((sharp / dents - 1.0) * 0.02).min(0.1) * h / 1e-4;
                s.hurt = (s.hurt + more).min(1.0);
            }
        }
    }

    /// Motion, height and what is stored in bent joints, in joules.
    pub fn energy(&self) -> f64 {
        let half = self.side / 2.0;
        let mut sum = 0.0;
        for c in self.cells.iter().filter(|c| !c.fixed) {
            let m = c.stuff.mass;
            sum += 0.5 * m * (c.vx * c.vx + c.vy * c.vy) + 0.5 * m * self.side * self.side / 1.5 * c.spin * c.spin + self.gravity * c.y * m;
        }
        for j in &self.joints {
            let (a, b) = (&self.cells[j.a], &self.cells[j.b]);
            let turned = |c: &Cell, x: f64, y: f64| (c.x + x * cos64(c.turn) - y * sin64(c.turn), c.y + x * sin64(c.turn) + y * cos64(c.turn));
            for (c, s) in [(0, -half), (1, half)] {
                let p = turned(a, j.dx * half + j.dy * s + j.set[c * 2], j.dy * half + j.dx * s + j.set[c * 2 + 1]);
                let q = turned(b, -j.dx * half + j.dy * s, -j.dy * half + j.dx * s);
                let (dx, dy) = (q.0 - p.0, q.1 - p.1);
                sum += 0.5 * j.stiff * (dx * dx + dy * dy);
            }
        }
        sum
    }

    /// Cells that still hang together get the same number: 0, 1, 2 and so on. With `glue`, stuck pieces count as together.
    pub fn groups(&self, glue: bool) -> Vec<usize> {
        let mut of = vec![NONE; self.cells.len()];
        let mut next = 0;
        for start in 0..of.len() {
            if of[start] != NONE {
                continue;
            }
            let mut open = vec![start];
            of[start] = next;
            while let Some(i) = open.pop() {
                for m in self.cells[i].mates.iter().filter(|m| **m != NONE) {
                    let one = self.cells[i].piece == self.cells[*m].piece;
                    if of[*m] == NONE && (glue || one) {
                        of[*m] = next;
                        open.push(*m);
                    }
                }
            }
            next += 1;
        }
        of
    }
}
