//! What hands can do to lumps: work together, pound, soak, wash, and put in a fire. These move matter about; the laws decide what comes of it.

use super::blocks::{Block, Ways, COUNT};
use super::feel::feel;
use super::laws::{pass, Air, Signs};
use super::lump::Lump;

/// Break up two lumps and work them together. Every block is kept.
pub fn mix(a: &Lump, b: &Lump) -> Lump {
    let (ma, mb) = (a.dry(), b.dry());
    let all = (ma + mb).max(1e-9);
    let (oa, ob) = (a.parts().organic, b.parts().organic);
    let mean = |x: f64, y: f64| (x * ma + y * mb) / all;
    let crumb = |t: &Lump| if t.bond > 0.5 && !t.molten { (t.grain + 0.15).clamp(0.1, 0.6) } else { t.grain };
    let mut t = Lump {
        wet: a.wet + b.wet,
        fizz: a.fizz + b.fizz,
        carb: a.carb + b.carb,
        heat: (a.heat * a.mass() + b.heat * b.mass()) / (a.mass() + b.mass()),
        weave: if oa + ob > 0.0 { (a.weave * oa + b.weave * ob) / (oa + ob) * 0.85 } else { 0.0 },
        grain: mean(crumb(a), crumb(b)),
        bond: 0.0,
        cooked: mean(a.cooked, b.cooked),
        foul: mean(a.foul, b.foul),
        sour: mean(a.sour, b.sour),
        ..Lump::default()
    };
    (0..COUNT).for_each(|i| t.of[i] = a.of[i] + b.of[i]);
    t
}

pub fn pound(a: &Lump, ways: &Ways) -> Lump {
    let (mut t, f) = (*a, feel(a, ways));
    if f.tough > 0.45 || f.flows {
        return t;
    }
    t.bond *= 0.05;
    t.grain = t.grain.min(0.12);
    t.weave *= 0.6;
    t.chill = 0.0;
    t
}

/// Offer it `kg` of water. How much goes in depends on its pores.
pub fn soak(a: &Lump, kg: f64, ways: &Ways) -> Lump {
    let mut t = *a;
    t.wet += kg * (0.1 + 0.9 * feel(a, ways).soak);
    if t.bond < 0.2 {
        t.wet = t.wet.max(a.wet + kg);
    }
    t
}

/// Pour water through: what dissolves leaves with it. Gives what stays, and the water that ran through.
pub fn wash(a: &Lump, ways: &Ways) -> (Lump, Lump) {
    let mut t = *a;
    let salt = t[Block::Salt] * if feel(a, ways).soak > 0.3 { 0.85 } else { 0.1 };
    let mut water = Lump {
        bond: 0.0,
        wet: a.dry(),
        ..Lump::default()
    };
    t[Block::Salt] -= salt;
    water[Block::Salt] = salt;
    t.wet = t.wet.max(a.dry() * 0.2);
    (t, water)
}

/// A fire to hold something in: degrees, hours, and how much air gets to it.
#[derive(Clone, Copy, Debug)]
pub struct Fire {
    pub heat: f64,
    pub hours: f64,
    pub air: f64,
    pub damp: f64,
    /// Drop it in cold water after.
    pub dunk: bool,
}
impl Fire {
    pub const fn new(heat: f64, hours: f64) -> Self {
        Self {
            heat,
            hours,
            air: 1.0,
            damp: 0.5,
            dunk: false,
        }
    }
    pub const SUN: Fire = Fire { damp: 0.2, ..Fire::new(38.0, 24.0) };
    pub const BESIDE: Fire = Fire::new(130.0, 6.0);
    pub const CAMP: Fire = Fire::new(760.0, 5.0);
    pub const BLOWN: Fire = Fire::new(1080.0, 5.0);
    pub const FURNACE: Fire = Fire::new(1360.0, 7.0);
    /// Covered, so that hardly any air gets in.
    pub const fn shut(self) -> Self {
        Self { air: 0.08, ..self }
    }
    pub const fn hours(self, hours: f64) -> Self {
        Self { hours, ..self }
    }
    pub const fn damp(self, damp: f64) -> Self {
        Self { damp, ..self }
    }
}

/// How hot a fire of this gets: by its fuel, whether it is blown on, and whether walls keep the heat in (both 0 to 1).
/// For quick guesses. A real fire's heat comes out of air and fuel meeting.
pub fn fire_heat(fuel: &Lump, blown: f64, walls: f64, ways: &Ways) -> f64 {
    let q = feel(fuel, ways).burns;
    if q < 0.12 {
        20.0
    } else {
        540.0 + 400.0 * q + blown * (230.0 + 120.0 * q) + walls * 110.0
    }
}

/// Heat a lump, then let it cool under its ashes or in water. Gives the lump, any metal that ran out, and what could be noticed.
pub fn heat(a: &Lump, fire: Fire, ways: &Ways) -> (Lump, Option<Lump>, Signs) {
    let (mut t, mut bead, mut signs) = (*a, None::<Lump>, Signs::default());
    let mut step = |t: &mut Lump, bead: &mut Option<Lump>, env: &Air, dt: f64| {
        let out = pass(t, env, dt, ways);
        signs.0 |= out.signs.0;
        if let Some(b) = out.bead {
            match bead {
                Some(all) => {
                    (0..COUNT).for_each(|i| all.of[i] += b.of[i]);
                    all.carb += b.carb;
                }
                None => *bead = Some(b),
            }
        }
    };
    let hot = Air {
        heat: fire.heat,
        air: fire.air,
        damp: fire.damp,
        ..Air::default()
    };
    for _ in 0..(fire.hours * 4.0 + 0.5) as u32 {
        step(&mut t, &mut bead, &hot, 0.25);
    }
    let (cool, times, dt) = if fire.dunk {
        (
            Air {
                air: 0.0,
                dunk: true,
                ..Air::default()
            },
            5,
            0.1,
        )
    } else {
        (
            Air {
                air: if fire.heat < 200.0 { fire.air } else { 0.1 },
                damp: fire.damp,
                ..Air::default()
            },
            8,
            0.5,
        )
    };
    for _ in 0..times {
        step(&mut t, &mut bead, &cool, dt);
        if let Some(b) = &mut bead {
            pass(b, &Air { air: 0.0, ..cool }, dt, ways);
        }
    }
    (t, bead, signs)
}

/// Leave a lump outdoors for some days.
pub fn wait(a: &Lump, days: u32, air: f64, damp: f64, ways: &Ways) -> Lump {
    let mut t = *a;
    let env = Air {
        heat: 16.0,
        air,
        damp,
        ..Air::default()
    };
    for _ in 0..days.div_ceil(2) {
        pass(&mut t, &env, 48.0, ways);
    }
    t
}
