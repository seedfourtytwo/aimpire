//! What a person could notice about a lump. Always worked out from the mix, never stored.

use super::blocks::{Block, Ways, ABOUT, EARTHS, METALS};
use super::lump::{clamp, ramp, Lump, Parts, NEVER};
use crate::maths::{exp64, pow64};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Feel {
    /// 0 to 10.
    pub hard: f64,
    pub tough: f64,
    /// How well it takes a shape and keeps it.
    pub shape: f64,
    pub stick: f64,
    pub flows: bool,
    /// Tonnes per cubic metre, pores and all.
    pub dens: f64,
    pub edge: f64,
    pub bend: f64,
    pub burns: f64,
    pub food: f64,
    pub harm: f64,
    /// How readily water goes in.
    pub soak: f64,
    pub shine: f64,
    pub clear: f64,
    /// How well it carries heat.
    pub carries: f64,
    pub melts: f64,
    pub wetness: f64,
    /// Shares of the dry weight.
    pub metal: f64,
    pub living: f64,
    pub earth: f64,
}

/// 0 at none, 1 at the best share, falling after.
fn bump(x: f64, best: f64) -> f64 {
    let v = x / best;
    if v <= 0.0 {
        0.0
    } else {
        v * exp64(1.0 - v)
    }
}

/// How hard and how brittle the bare metal is. Mixing two makes both harder up to a point, then brittle.
fn metal_feel(t: &Lump, ways: &Ways, p: &Parts) -> (f64, f64) {
    let kg = p.metal - t.carb;
    if kg <= 1e-12 {
        return (0.0, 0.0);
    }
    let share = |b: Block| p.bare[b as usize] / kg;
    let mut hard = METALS.iter().fold(0.0, |sum, m| sum + share(m.block) * ABOUT[m.block as usize].hard);
    let mut brittle = 0.0;
    for a in &ways.alloy {
        let (x, y) = (share(a.a), share(a.b));
        if x + y > 0.02 && y > 0.0 {
            let of = y / (x + y);
            hard += (x + y) * a.lift * bump(of, a.best);
            brittle += (x + y) * ramp(of, a.best * 1.6, a.best * 2.7) * ramp(x / (x + y), 0.1, 0.5);
        }
    }
    let grey = share(Block::Grey);
    let ember = if p.bare[Block::Grey as usize] > 0.0 { t.carb / p.bare[Block::Grey as usize] } else { 0.0 };
    let (s, k) = (&ways.steel, bump(ember, ways.steel.best));
    (
        hard + grey * ((s.lift + s.quench * t.chill) * k + ramp(ember, 0.02, 0.04) * 2.5),
        clamp(brittle + grey * (ramp(ember, 0.013, 0.035) + t.chill * k * 0.35)),
    )
}

pub fn feel(t: &Lump, ways: &Ways) -> Feel {
    use Block::*;
    let (p, dry) = (t.parts(), t.dry().max(1e-9));
    let all = dry + t.wet;
    let share = |b: Block| t[b] / dry;
    let (damp, wetness) = (t.wet / dry, t.wet / all);
    let (earth_melt, metal_melt) = (t.earth_melt(ways, &p), t.metal_melt(ways, &p));
    let (min, met) = (p.mineral / dry, p.metal / dry);
    let (org, slick) = (clamp(1.0 - min - met), share(Slick));

    let mut earth_hard = t.fizz * ABOUT[Lime as usize].hard + p.oxide * 5.0;
    EARTHS.iter().for_each(|(b, _)| earth_hard += t[*b] * ABOUT[*b as usize].hard);
    earth_hard /= p.mineral.max(1e-9);
    let (metal_hard, brittle) = metal_feel(t, ways, &p);
    let grown_hard = 0.5 + 2.6 * t.weave * (1.0 - wetness * 0.8) + if p.organic > 0.0 { p.ember / p.organic } else { 0.0 };
    // Loose char or fat weakens what it sits in.
    let loose = org * (1.0 - t.weave);
    let soft = clamp(1.0 - wetness * 1.6 * (1.0 - t.bond));
    let mut hard = (min * earth_hard * (0.12 + 0.88 * pow64(t.bond, 1.6)) * clamp(1.0 - loose * 1.6)
        + met * metal_hard * if met > 0.5 { 1.0 } else { 0.5 } * (0.4 + 0.6 * t.bond)
        + org * grown_hard * (0.35 + 0.65 * t.bond.max(t.weave)))
        * soft;
    // The last part: fibre bridges cracks.
    let mut tough = min * (0.04 + 0.22 * t.grain * t.bond + 0.05 * t.bond) * (1.0 - 0.6 * t.chill)
        + met * (0.95 - 0.8 * brittle) * t.bond
        + org * (0.06 + 0.8 * t.weave)
        + if t.weave > 0.2 && org < 0.6 { 1.2 * org * t.weave * t.bond.max(0.4) } else { 0.0 };

    let wet_right = clamp(1.0 - (damp - 0.28).abs() / 0.24);
    let hot_soft = if met > 0.5 { ramp(t.heat, metal_melt * 0.45, metal_melt * 0.8) } else { 0.0 };
    let glass_soft = if min > 0.6 { ramp(t.heat, earth_melt * 0.72, earth_melt * 0.95) } else { 0.0 };
    let pasty = share(Lime) * if share(Water) > 0.03 { 1.4 } else { 0.0 };
    let mut shape = clamp(
        ((share(Clay) * 1.6 + pasty + share(Life) * (1.0 - t.weave) * 0.8) * wet_right * clamp(1.0 - 2.0 * t.bond) * (1.0 - t.grain * 0.7))
            .max(hot_soft)
            .max(glass_soft)
            .max(slick * ramp(t.heat, 5.0, 60.0) * (1.0 - t.weave) * 1.3)
            .max(met * (1.0 - brittle) * clamp(1.0 - metal_hard / 6.0) * 0.6),
    );
    let stick = clamp(
        (share(Life) * t.cooked * ramp(damp, 0.05, 0.3) * 1.6)
            .max(slick * ramp(share(Ember), 0.02, 0.3) * 2.2 * (1.0 - t.weave) * (0.4 + 0.6 * ramp(t.heat, 20.0, 60.0)))
            .max((share(Clay) + pasty) * wet_right * (1.0 - t.bond) * 0.45),
    );
    let flows = min > 0.5 && t.heat >= earth_melt || met > 0.5 && t.heat >= metal_melt || slick > 0.5 && t.heat > 45.0 || damp > 1.2 && t.weave < 0.2;
    if flows {
        (hard, tough, shape) = (0.0, 0.0, 0.0);
    }
    hard = (hard * (1.0 - hot_soft.max(glass_soft) * 0.8)).clamp(0.0, 10.0);

    let mut stain = 0.0;
    for m in &METALS {
        stain += p.bound[m.block as usize] / dry * if m.block == Grey { 1.0 } else { 0.4 };
    }
    // Ember feeds only while it is still bound up with water. Charcoal does not.
    let green = p.ember.min(t[Water]) * 0.7 * (1.0 - t.weave);
    // Resins are slick with ember in them, and no belly can use those.
    let fatty = t[Slick] * 0.9 * (1.0 - 0.95 * ramp(share(Ember), 0.06, 0.25));
    let eat = (t[Life] * 1.6 + fatty + green) * (1.0 - t.weave * 0.9) * (0.5 + 0.5 * t.cooked);
    let harm = clamp(t.foul + ramp(share(Salt), 0.06, 0.3) + ramp((p.oxide - p.bound[Grey as usize]) / dry, 0.02, 0.1));
    let pores = 1.0 - 0.55 * (1.0 - t.bond.max(t.weave * 0.5)) - 0.35 * t.weave * org;
    let mut room = t.fizz / 2.6 + t.wet;
    t.of.iter().zip(&ABOUT).for_each(|(kg, a)| room += kg / a.dens);

    Feel {
        hard,
        tough: clamp(tough),
        shape,
        stick,
        flows,
        dens: if room > 0.0 { pores * all / room } else { 0.0 },
        edge: clamp(hard / 7.5) * clamp(1.0 - t.grain * 1.3) * if tough < 0.3 || met > 0.5 { 1.0 } else { 0.3 },
        bend: clamp(t.weave * org * (0.55 + wetness * 1.5) + met * (1.0 - brittle) * clamp(1.0 - metal_hard / 7.0) * 0.7),
        burns: clamp((p.ember * 1.05 + t[Slick] * 1.5 + t[Life] * 0.6 - t[Water] * 0.3) / dry * 1.1 - wetness * 1.6),
        food: clamp(eat / dry * (1.0 - harm) * 1.1),
        harm,
        soak: clamp((1.0 - t.bond) * 0.9 + t.weave * 0.4 * org) * clamp(1.0 - slick * 4.0),
        shine: clamp(met * t.bond * 1.1 + if min > 0.8 && t.grain < 0.2 { t.bond * 0.6 } else { 0.0 }),
        clear: if min > 0.93 && t.bond > 0.8 && t.grain < 0.2 {
            clamp(1.0 - stain * 14.0 - share(Water) * 50.0 - share(Clay) * 2.2 - loose * 30.0)
        } else {
            0.0
        },
        carries: if met > 0.5 { 1.0 } else { clamp(0.12 * min * t.bond + 0.02) },
        melts: (if min > 0.3 { earth_melt } else { NEVER })
            .min(if met > 0.3 { metal_melt } else { NEVER })
            .min(if slick > 0.4 { 45.0 } else { NEVER }),
        wetness,
        metal: met,
        living: org,
        earth: min,
    }
}
