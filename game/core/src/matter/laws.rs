//! The laws. Each one stands alone: it reads the blocks, how they are held, the heat and the air,
//! and changes the lump a little for `dt` hours. None names a substance.
//! To add a law, write one function and add one line to [`LAWS`], at the end.

use super::blocks::{Block::*, Ways, EARTHS, METALS};
use super::lump::{clamp, ease, ramp, Lump};
use crate::maths::exp64;

/// What is around a lump.
#[derive(Clone, Copy, Debug)]
pub struct Air {
    /// Degrees.
    pub heat: f64,
    /// How much of the air's breath reaches it, 0 to 1.
    pub air: f64,
    /// How briskly air passes: 1 is still.
    pub draught: f64,
    /// Moisture in the air, 0 to 1.
    pub damp: f64,
    /// Lying in cold water.
    pub dunk: bool,
}
impl Default for Air {
    fn default() -> Self {
        Self {
            heat: 15.0,
            air: 1.0,
            draught: 1.0,
            damp: 0.5,
            dunk: false,
        }
    }
}

/// Something a watcher would notice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Sign {
    Boil,
    Slake,
    Cook,
    Char,
    Burn,
    Fizz,
    Strip,
    Drink,
    Rust,
    Set,
    Fuse,
    Melt,
    Run,
    Harden,
    Crack,
    Chill,
    Rot,
    Sour,
    /// Water meets something hot, or takes salts along. The slice gives these.
    Hiss,
    Leach,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Signs(pub u32);
impl Signs {
    pub fn add(&mut self, s: Sign) {
        self.0 |= 1 << s as u32;
    }
    pub fn has(self, s: Sign) -> bool {
        self.0 & 1 << s as u32 != 0
    }
}

/// What came of one pass.
#[derive(Clone, Debug, Default)]
pub struct Change {
    /// Kilograms that left as gas (below zero: taken from the air).
    pub gas: f64,
    /// The part of that gas that could still burn.
    pub fume: f64,
    /// Megajoules set free by burning.
    pub heat: f64,
    /// Molten metal that ran out.
    pub bead: Option<Lump>,
    pub signs: Signs,
}

/// What a law gets to see and change.
pub struct Scene<'a> {
    pub t: &'a mut Lump,
    pub env: &'a Air,
    pub dt: f64,
    pub ways: &'a Ways,
    pub out: &'a mut Change,
    /// Degrees before this pass.
    pub before: f64,
}

pub struct Law {
    pub id: &'static str,
    pub run: fn(&mut Scene),
}
const fn law(id: &'static str, run: fn(&mut Scene)) -> Law {
    Law { id, run }
}

pub const LAWS: [Law; 15] = [
    law("flow", flow),
    law("slake", slake),
    law("dry", dry),
    law("cook", cook),
    law("char", char),
    law("burn", burn),
    law("fizz", fizz),
    law("strip", strip),
    law("drink", drink),
    law("rust", rust),
    law("set", set),
    law("fuse", fuse),
    law("melt", melt),
    law("harden", harden),
    law("rot", rot),
];

/// Let `dt` hours pass for one lump.
pub fn pass(t: &mut Lump, env: &Air, dt: f64, ways: &Ways) -> Change {
    let mut out = Change::default();
    let before = t.heat;
    for (i, law) in LAWS.iter().enumerate() {
        if ways.off & 1 << i == 0 {
            (law.run)(&mut Scene {
                t,
                env,
                dt,
                ways,
                out: &mut out,
                before,
            });
        }
    }
    out
}

/// Everything drifts to the heat around it. Water has to boil away before a thing gets hotter than boiling.
fn flow(x: &mut Scene) {
    let t = &mut *x.t;
    t.heat += (x.env.heat - t.heat) * ease(if x.env.dunk { 60.0 } else { 2.0 }, x.dt);
    if t.wet > 1e-6 && t.heat > 100.0 {
        t.wet = (t.wet - (0.2 + t.mass() * 0.6) * x.dt * x.env.heat / 400.0).max(0.0);
        x.out.signs.add(Sign::Boil);
        if t.wet > 1e-6 {
            t.heat = 100.0;
        }
    }
}

/// Burnt lime grabs water, gets hot by itself and turns to paste.
fn slake(x: &mut Scene) {
    let t = &mut *x.t;
    if t[Lime] < 1e-9 || t[Lime] < 0.02 * t.dry() || t.heat > 400.0 || t.wet <= 0.0 {
        return;
    }
    let room = (1.0 - t.fizz / (t[Lime] * 0.786)).max(0.0);
    let want = t[Lime] * 0.32 * room;
    if t[Water] >= want || room < 0.05 {
        return;
    }
    let g = t.wet.min(want - t[Water]);
    t[Water] += g;
    t.wet -= g;
    t.heat += (330.0 * g / t.mass()).min(120.0);
    t.grain *= 0.4;
    t.bond = t.bond.min(0.1);
    if g > 0.01 * t.dry() {
        x.out.signs.add(Sign::Slake);
    }
}

/// Sun and dry air take water out of things. Damp air is slow, and shut-in things stay wet.
fn dry(x: &mut Scene) {
    let (t, e) = (&mut *x.t, x.env);
    if t.wet > 0.0 && t.heat > 0.0 && t.heat < 100.0 && !e.dunk {
        t.wet *= exp64(-x.dt * 0.04 * (0.06 + 0.94 * e.air) * (1.0 - e.damp) * (1.0 + t.heat / 20.0));
    }
    if t.wet < 1e-6 {
        t.wet = 0.0;
    }
}

/// Gentle heat makes living stuff easier to eat, and turns some of it to glue.
fn cook(x: &mut Scene) {
    let t = &mut *x.t;
    if t.heat > 62.0 && t[Life] > 1e-9 && t.cooked < 1.0 {
        t.cooked = clamp(t.cooked + x.dt * 1.5);
        t.foul *= 0.7;
        x.out.signs.add(Sign::Cook);
    }
}

/// More heat drives out the water locked inside. Living stuff turns black and loses its fibre. Clay loses its softness for good.
fn char(x: &mut Scene) {
    let (t, dt) = (&mut *x.t, x.dt);
    if t[Water] <= 0.0 || t.heat < 230.0 {
        return;
    }
    let hot = ramp(t.heat, 230.0, 420.0);
    let in_life = t[Water].min(1.3 * t.fuel());
    let a = in_life * ease(6.0 * hot, dt);
    let b = (t[Water] - in_life) * ease(1.6 * ramp(t.heat, 400.0, 620.0), dt);
    t[Water] = (t[Water] - a - b).max(0.0);
    x.out.gas += a + b;
    if a > 1e-4 * in_life && a > 0.0 {
        x.out.signs.add(Sign::Char);
        let e = ((t[Ember] - t.carb).max(0.0) * 0.6).min(a * 0.42);
        let v = t[Slick] * 0.9 * ease(6.0 * hot, dt);
        let l = t[Life] * ease(5.0 * hot, dt);
        t[Ember] += l * 0.4 - e;
        t[Slick] -= v;
        t[Life] -= l;
        x.out.gas += e + v + l * 0.6;
        x.out.fume += e + v + l * 0.6;
        t.weave *= exp64(-dt * 1.2 * hot);
    }
}

/// Dry ember, slick and life burn when hot and in air. What cannot burn stays behind as ash.
fn burn(x: &mut Scene) {
    let (t, e) = (&mut *x.t, x.env);
    let fuel = t.fuel();
    if fuel < 1e-9 || t.wet > 0.0 || t.heat < 290.0 || e.air <= 0.0 {
        return;
    }
    let p = t.parts();
    let k = ease(1.4 * e.draught * e.air * e.air * ramp(t.heat, 260.0, 460.0), x.dt) * (1.0 - 0.6 * t.bond * p.mineral / p.all);
    let (m, a, l) = (p.ember * k, t[Slick] * k, t[Life] * k);
    t[Ember] -= m;
    t[Slick] -= a;
    t[Life] -= l;
    t.weave *= 1.0 - k;
    x.out.gas += m + a + l;
    x.out.heat += m * 33.0 + a * 40.0 + l * 20.0;
    if m + a + l > 0.01 * fuel {
        x.out.signs.add(Sign::Burn);
    }
    if fuel > 0.5 * p.all && t.fuel() - t.carb < p.mineral {
        t.bond = 0.0;
        t.grain = 0.05;
    }
}

/// Very hot lime lets go of a gas and crumbles to a thirsty powder.
fn fizz(x: &mut Scene) {
    let t = &mut *x.t;
    if t.fizz <= 0.0 || t.heat < 780.0 {
        return;
    }
    let g = t.fizz * ease(1.5 * ramp(t.heat, 780.0, 950.0), x.dt);
    t.fizz -= g;
    x.out.gas += g;
    let dry = t.dry();
    t.bond *= 1.0 - 0.8 * g / dry;
    if g > 1e-3 * dry {
        x.out.signs.add(Sign::Fizz);
    }
}

/// Hot ember pulls the breath out of ore and leaves bare metal. Each metal gives up at its own heat.
fn strip(x: &mut Scene) {
    let t = &mut *x.t;
    if t[Breath] < 1e-9 || t.heat < 600.0 {
        return;
    }
    let p = t.parts();
    for m in &METALS {
        let (bound, free) = (p.bound[m.block as usize], (t[Ember] - t.carb).max(0.0));
        if bound < 1e-9 || t.heat < m.strip || free <= 0.0 {
            continue;
        }
        let g = (bound * m.hold * ease(1.5 * ramp(t.heat, m.strip - 40.0, m.strip + 160.0), x.dt)).min(free / 0.375).min(t[Breath]);
        t[Breath] -= g;
        t[Ember] -= g * 0.375;
        x.out.gas += g * 1.375;
        if g > 1e-4 * t.dry() {
            x.out.signs.add(Sign::Strip);
        }
    }
}

/// Grey metal held very hot among embers soaks some up. A trace makes it harder, a lot makes it brittle.
fn drink(x: &mut Scene) {
    let t = &mut *x.t;
    if t.heat < 880.0 {
        return;
    }
    let p = t.parts();
    let grey = p.bare[Grey as usize];
    if grey < 1e-9 || p.ember <= 0.0 {
        return;
    }
    let d = ((grey * 0.043 * ramp(t.heat, 880.0, 1400.0) - t.carb).max(0.0) * ease(0.35, x.dt)).min(p.ember);
    t.carb += d;
    if d > 1e-5 {
        x.out.signs.add(Sign::Drink);
    }
}

/// Bare metal turns back to rust: fast in an open fire, slowly in damp air. Slick on the surface protects it.
fn rust(x: &mut Scene) {
    let (t, e) = (&mut *x.t, x.env);
    let p = t.parts();
    if p.metal < 1e-9 || e.air < 0.05 || p.ember > 0.02 * p.all {
        return;
    }
    let hot = if t.heat > 450.0 { 0.05 * ramp(t.heat, 450.0, 1000.0) } else { 0.0 };
    let damp = clamp(e.damp * 1.4 - 0.4) * clamp(1.0 - t[Slick] / t.dry() * 20.0);
    for m in &METALS {
        let slow = if t.heat < 100.0 { 6e-5 * damp * m.damp } else { 0.0 };
        let g = p.bare[m.block as usize] * ease((hot + slow) * e.air, x.dt) * (1.0 - 0.5 * t.bond);
        if g <= 0.0 {
            continue;
        }
        t[Breath] += g * m.hold;
        x.out.gas -= g * m.hold;
        if g > 0.003 * p.metal {
            x.out.signs.add(Sign::Rust);
        }
    }
}

/// Lime paste takes its gas back from the air over weeks and grips whatever is in it.
fn set(x: &mut Scene) {
    let (t, e) = (&mut *x.t, x.env);
    if t[Lime] < 1e-9 || t[Lime] < 0.02 * t.dry() || t.heat > 60.0 || t[Water] < 0.02 * t[Lime] {
        return;
    }
    let room = (1.0 - t.fizz / (t[Lime] * 0.786)).max(0.0);
    if room < 0.02 {
        return;
    }
    let dry = t.dry();
    let fine = (t[Clay] + t[Rock] * (1.0 - t.grain)) / dry;
    let k = ease(0.004 * e.air + 0.006 * clamp(fine), x.dt) * room;
    let g = t[Lime] * 0.786 * k * e.air;
    let back = t[Water].min(g * 0.4);
    t.fizz += g;
    x.out.gas -= g;
    t[Water] -= back;
    t.wet += back;
    let grip = clamp(t[Lime] / dry * 5.0) * (0.55 + 0.45 * clamp(fine * 1.6 + t[Rock] / dry));
    t.bond = t.bond.max((t.bond + k * 1.6 * grip).min(0.92));
    x.out.signs.add(Sign::Set);
}

/// Earths grip where they touch, long before they melt. Fine ones grip first.
fn fuse(x: &mut Scene) {
    let t = &mut *x.t;
    if t.heat < 400.0 {
        return;
    }
    let p = t.parts();
    if p.mineral < 0.3 * p.all {
        return;
    }
    let mut f = p.oxide * 0.62;
    EARTHS.iter().for_each(|(b, grips)| f += t[*b] * grips);
    let melt = t.earth_melt(x.ways, &p);
    let start = melt * f / (p.mineral - t.fizz).max(1e-9);
    let k = ease(1.5 * ramp(t.heat, start, melt * 0.95), x.dt) * (1.0 - 0.6 * t.grain);
    let top = 0.7 + 0.3 * ramp(t.heat, start, melt);
    if k > 0.0 && t.bond < top {
        t.bond += (top - t.bond) * k;
        if k > 0.02 {
            x.out.signs.add(Sign::Fuse);
        }
    }
}

/// Past its melting heat a thing flows. Molten metal is heavy, so it sinks out of the rest and gathers.
fn melt(x: &mut Scene) {
    let t = &mut *x.t;
    if t.heat < 200.0 {
        return;
    }
    let p = t.parts();
    let dry = p.all;
    let earth_flows = t.heat > t.earth_melt(x.ways, &p) && p.mineral > 0.4 * dry;
    let metal_flows = t.heat > t.metal_melt(x.ways, &p) && p.metal > 1e-6;
    if !earth_flows && !metal_flows {
        return;
    }
    if metal_flows && p.metal > 0.04 * dry && dry - p.metal > 0.04 * dry && (earth_flows || t.bond < 0.6 || p.metal > 0.5 * dry) {
        let mut bead = Lump {
            heat: t.heat,
            grain: 0.4,
            molten: true,
            ..Lump::default()
        };
        for m in &METALS {
            let kg = p.bare[m.block as usize] * 0.88;
            bead[m.block] = kg;
            t[m.block] -= kg;
        }
        let c = t.carb * 0.88;
        bead.carb = c;
        bead[Ember] = c;
        t.carb -= c;
        t[Ember] = t.carb.max(t[Ember] - c);
        x.out.bead = Some(bead);
        x.out.signs.add(Sign::Run);
    }
    if earth_flows || p.metal > 0.5 * dry {
        if !t.molten {
            x.out.signs.add(Sign::Melt);
        }
        t.molten = true;
        t.chill = 0.0;
        t.weave = 0.0;
    }
}

/// Cooled fast, a melt has no grain and turns to glass. Hot metal dropped in water gets harder, hot stone cracks.
fn harden(x: &mut Scene) {
    let (t, dunk) = (&mut *x.t, x.env.dunk);
    if t.heat >= x.before {
        if t.heat > 500.0 {
            t.chill *= exp64(-x.dt);
        }
        return;
    }
    if x.before < 200.0 {
        return;
    }
    let (p, dry) = (t.parts(), t.dry());
    let metal = p.metal > p.mineral;
    if t.molten {
        let melt = if metal { t.metal_melt(x.ways, &p) } else { t.earth_melt(x.ways, &p) };
        if t.heat < melt {
            t.molten = false;
            t.bond = 1.0;
            t.grain = match (dunk, metal) {
                (true, _) => 0.02,
                (_, true) => 0.25,
                _ => clamp(0.02 + (t[Lime] + p.oxide) / dry * 0.5),
            };
            t.chill = if dunk { 1.0 } else { 0.0 };
            x.out.signs.add(Sign::Harden);
        }
    } else if dunk && x.before > 600.0 {
        if p.mineral > 0.6 * dry {
            t.bond *= 0.55;
            x.out.signs.add(Sign::Crack);
        } else if metal {
            t.chill = 1.0;
            x.out.signs.add(Sign::Chill);
        }
    }
}

/// Damp, mild living stuff turns foul in the open and sour when shut in. Salt, cold and dryness stop it.
fn rot(x: &mut Scene) {
    let t = &mut *x.t;
    let dry = t.dry();
    if t[Life] < 1e-9 || t[Life] < 0.003 * dry || t.heat < 3.0 || t.heat > 50.0 || t.wet <= 0.0 {
        return;
    }
    let go = ramp(t.wet / dry, 0.12, 0.5) * ramp(t.heat, 3.0, 25.0) * clamp(1.0 - t[Salt] / dry * 14.0) * clamp(1.0 - t.sour * 1.2);
    if go <= 0.0 {
        return;
    }
    let open = x.env.air > 0.3;
    let k = ease(0.012 * go, x.dt);
    let l = t[Life] * k * if open { 0.35 } else { 0.07 };
    if open {
        t.foul = clamp(t.foul + k);
    } else {
        t.sour = clamp(t.sour + k);
    }
    t[Life] -= l;
    x.out.gas += l;
    t.weave *= 1.0 - 0.25 * k;
    if k > 0.05 {
        x.out.signs.add(if open { Sign::Rot } else { Sign::Sour });
    }
}
