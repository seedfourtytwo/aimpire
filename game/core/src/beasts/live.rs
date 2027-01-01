//! What an animal does in a moment, and what a day does to it.

use super::{
    cell,
    kind::{burns, stores, Kind, AMONG, KINDS},
    remains::{FAT, MEAT},
    spot, Beast, Beasts, MOMENT, MOMENTS, MOST,
};
use crate::{
    land::{Land, SIDE},
    maths::{atan2, cos, sin, sqrt},
    weather::Island,
    STEPS_PER_SECOND,
};

const SECONDS: f32 = (MOMENT / STEPS_PER_SECOND) as f32;
/// Kilograms of fat that all the leaves of a fully grown cell would make.
const PASTURE: f32 = 45.0;
/// Plants cropped as short as this cannot be bitten any more, and how much more big mouths need. It is what keeps herds from eating a
/// land bare: they go hungry while there is still enough left to grow again. People wear the land short too, so with much more here deer
/// starve wherever people live (`lab hunted`), even if all is well without people.
const SHORT: f32 = 0.15;
const TALL: f32 = 0.15;
/// Snow hides everything from a mouse at one metre divided by this. Hooves paw through more: twice as much at so many kilograms.
const COVERS: f32 = 6.0;
const PAWS: f32 = 30.0;
/// How many quiet days' food a whole day of grazing thick grass would bring.
const JAWS: f32 = 6.0;
/// How much fuller bites get with thicker grass. Where it is thin, a whole day of grazing hardly feeds.
const THICK: f32 = 4.0;
/// The share of its stores that whoever has young must carry, and how much more it takes to have them as often as possible.
const FIT: f32 = 0.5;
const FATTER: f32 = 0.5;
/// Kilograms of fat that a kilogram of meat makes.
const MEATY: f32 = 0.15;
/// How likely a pair of a kind comes over on a day, while none of it lives here.
const COMES: f32 = 0.016;
/// Metres at which teeth reach.
const REACH: f32 = 1.6;
const STROLL: f32 = 0.35;

/// How far off it runs from people, as a share of its sight: if it fears nothing, and how much more in full fear.
const NEAR: f32 = 0.2;
const FAR: f32 = 0.2;
/// Metres from people at which it is at peace, whatever it fears.
const QUIET: f32 = 18.0;
/// With less than this share of its stores it grows bold. And how much of its fear of people it loses in a day.
const BOLD: f32 = 0.5;
const FORGETS: f32 = 0.05;

fn unit(v: f32) -> f32 {
    v.clamp(0.0, 1.0)
}
fn apart(ax: f32, az: f32, bx: f32, bz: f32) -> f32 {
    sqrt((ax - bx) * (ax - bx) + (az - bz) * (az - bz))
}

pub fn walkable(l: &Island, i: usize) -> bool {
    l.carries(i) || l.is_land(i) && l.pool[i] < 0.6 && l.fire[i] <= 0.0 && l.lava[i] < 0.3
}

/// How much there is to graze, 0 to about 0.4. Old woods are thick, but their leaves hang too high; snow covers the rest, for small ones sooner.
/// Small mouths crop grass that is too short for big ones.
fn grazing(l: &Island, i: usize, kg: f32) -> f32 {
    let short = SHORT + TALL * unit(kg / 60.0);
    ((l.plant[i] - short) * (1.2 - l.plant[i])).max(0.0) * unit(1.0 - l.snow[i] * COVERS / (1.0 + kg / PAWS))
}

enum Wish {
    Stay,
    /// Towards a spot, or away from it, and whether to run.
    To([f32; 2], bool),
    From([f32; 2]),
    Roam,
}

impl Beasts {
    /// Two seconds of everyone's life, in the order they were born.
    pub(super) fn moment(&mut self, l: &mut Island) {
        let mut dead: Vec<u32> = vec![];
        for i in 0..self.all.len() {
            if dead.contains(&self.all[i].id) || self.held.contains(&self.all[i].id) {
                continue;
            }
            let kind = &KINDS[self.all[i].kind as usize];
            let wish = if l.fire[cell(self.all[i].x, self.all[i].z)] > 0.0 {
                self.flee_fire(i, l)
            } else if let Some(wish) = self.fright(i, l) {
                wish
            } else if kind.meat {
                self.hunt(i, l, &mut dead)
            } else {
                self.graze(i, l)
            };
            self.go(i, kind, wish, l);
            let b = &mut self.all[i];
            if l.fire[cell(b.x, b.z)] > 0.0 && self.chance.unit() < 0.05 {
                self.tally.burnt += 1;
                dead.push(b.id);
            }
        }
        for id in dead {
            if let Some(i) = self.all.iter().position(|b| b.id == id) {
                self.die(i);
            }
        }
    }

    /// The nearest ground that does not burn.
    fn flee_fire(&self, i: usize, l: &Island) -> Wish {
        let b = &self.all[i];
        let safe = l.order.iter().map(|c| *c as usize).filter(|c| walkable(l, *c)).map(spot);
        let best = safe.min_by(|p, q| apart(b.x, b.z, p.0, p.1).total_cmp(&apart(b.x, b.z, q.0, q.1)));
        best.map_or(Wish::Stay, |(x, z)| Wish::To([x, z], true))
    }

    /// Something to run from: a frightful place, or for whoever is small enough, a hunter.
    fn fright(&self, i: usize, l: &Island) -> Option<Wish> {
        let (b, sight) = (&self.all[i], KINDS[self.all[i].kind as usize].sight);
        let mut near: Option<([f32; 2], f32)> = None;
        let mut see = |x: f32, z: f32, far: f32| {
            let d = apart(b.x, b.z, x, z);
            if d < far && near.is_none_or(|n| d < n.1) {
                near = Some(([x, z], d));
            }
        };
        // Who is used to people lets them come close, and so does who is starving.
        let fear = (NEAR + FAR * b.wary) * (0.5 + 0.5 * unit(b.fat / stores(b.kg) / BOLD));
        self.frights.iter().for_each(|f| see(f[0], f[1], sight * fear * f[2]));
        self.fires.iter().for_each(|f| see(f[0], f[1], sight * 0.7));
        if !KINDS[b.kind as usize].meat {
            // Among trees a hunter comes closer before it is seen.
            let far = sight * (0.9 - 0.45 * unit(l.plant[cell(b.x, b.z)]));
            for h in self.all.iter().filter(|h| KINDS[h.kind as usize].meat && h.kg > 10.0) {
                // One with a full belly is no threat, until it comes close.
                see(h.x, h.z, if h.fat > stores(h.kg) * 0.75 { far * 0.4 } else { far });
            }
        }
        near.map(|n| Wish::From(n.0))
    }

    /// How much of its peace somebody finds at a spot, 1 far from people and less the closer they are and the more it fears them.
    fn peace(&self, wary: f32, x: f32, z: f32) -> f32 {
        let near = self.frights.iter().map(|f| apart(x, z, f[0], f[1])).fold(QUIET, f32::min);
        1.0 - wary * (1.0 - near / QUIET)
    }

    fn graze(&mut self, i: usize, l: &mut Island) -> Wish {
        let calm = self.peace(self.all[i].wary, self.all[i].x, self.all[i].z);
        let b = &mut self.all[i];
        let (here, full) = (cell(b.x, b.z), stores(b.kg));
        let there = grazing(l, here, b.kg);
        let hungry = 1.0 - b.fat / full;
        if hungry > 0.02 && there > 0.01 {
            // Where the grass is thick, a part of the day is enough to fill up, and the rest is left for running and resting.
            let bite = (JAWS * burns(b.kg) / MOMENTS * unit(there * THICK)).min(full - b.fat);
            b.fat += bite;
            l.plant[here] = (l.plant[here] - bite / PASTURE).max(0.0);
        }
        if hungry > 0.1 && there < 0.12 || calm < 0.5 {
            // Look around for something greener, or for a quieter place.
            let (x, z, kg, wary) = (b.x, b.z, b.kg, b.wary);
            let mut best = (there * 1.3 * calm + 0.01, None);
            for _ in 0..5 {
                let (way, far) = (self.chance.unit() * 6.3, self.chance.between(2.0, 10.0));
                let to = cell(x + cos(way) * far, z + sin(way) * far);
                let good = grazing(l, to, kg) * self.peace(wary, spot(to).0, spot(to).1);
                if good > best.0 && walkable(l, to) {
                    best = (good, Some(spot(to)));
                }
            }
            return best.1.map_or(Wish::Roam, |(x, z)| Wish::To([x, z], false));
        }
        self.with_others(i)
    }

    /// Nothing pressing: stay near one's own kind but not on top of it, wander a little, or rest.
    fn with_others(&mut self, i: usize) -> Wish {
        let b = &self.all[i];
        let kind = &KINDS[b.kind as usize];
        let (mut near, mut close, mut middle) = (None, 0, [0.0; 2]);
        for o in self.all.iter().filter(|o| o.kind == b.kind && o.id != b.id) {
            let d = apart(b.x, b.z, o.x, o.z);
            if near.is_none_or(|n: (f32, [f32; 2])| d < n.0) {
                near = Some((d, [o.x, o.z]));
            }
            if d < AMONG {
                close += 1;
                middle = [middle[0] + o.x, middle[1] + o.z];
            }
        }
        // Herds that meet would otherwise join and never part.
        let away = |from: [f32; 2]| Wish::To([2.0 * b.x - from[0], 2.0 * b.z - from[1]], false);
        if close > kind.company {
            return away(middle.map(|v| v / close as f32));
        }
        if let Some((d, to)) = near {
            if d < 0.8 + b.kg / 200.0 {
                return away(to);
            }
            if d > 5.0 && d < 40.0 && self.chance.unit() < kind.herd * 0.4 {
                return Wish::To(to, d > 25.0);
            }
        }
        if self.chance.unit() < 0.3 {
            Wish::Roam
        } else {
            Wish::Stay
        }
    }

    fn hunt(&mut self, i: usize, l: &Island, dead: &mut Vec<u32>) -> Wish {
        let (kind, full) = (&KINDS[self.all[i].kind as usize], stores(self.all[i].kg));
        let (x, z, kg, hungry) = {
            let b = &self.all[i];
            (b.x, b.z, b.kg, 1.0 - b.fat / full)
        };
        if hungry < 0.25 {
            return self.with_others(i);
        }
        // Meat that is already dead, unless it stinks.
        let mut best: Option<(f32, usize)> = None;
        for (k, r) in self.remains.iter().enumerate().filter(|(_, r)| r.of[MEAT].foul < 0.5 && r.kg(MEAT) > 0.05) {
            let d = apart(x, z, r.x, r.z);
            if d < kind.sight * 1.6 && best.is_none_or(|b| d < b.0) {
                best = Some((d, k));
            }
        }
        if let Some((d, k)) = best {
            let r = &mut self.remains[k];
            if d > REACH {
                return Wish::To([r.x, r.z], false);
            }
            for (part, worth) in [(FAT, 1.0), (MEAT, MEATY)] {
                let has = r.kg(part);
                let bite = has.min(kg * 0.03).min((full - self.all[i].fat) / worth);
                if bite > 0.0 {
                    self.all[i].fat += bite * worth;
                    r.of[part] = r.of[part].scale(f64::from(1.0 - bite / has));
                }
            }
            return Wish::Stay;
        }
        // Whom is it worth running after? Near, and not too big for as many as are here.
        let pack = self.all.iter().filter(|o| o.kind == self.all[i].kind && apart(x, z, o.x, o.z) < 8.0).map(|o| o.kg).sum::<f32>();
        let mut prey: Option<(f32, usize)> = None;
        for (k, o) in self.all.iter().enumerate().filter(|(_, o)| !KINDS[o.kind as usize].meat && !dead.contains(&o.id)) {
            let d = apart(x, z, o.x, o.z);
            // Small ones are easily overlooked.
            let seen = kind.sight * (0.45 + 0.55 * o.kg / (o.kg + 8.0)) * (1.0 - 0.5 * unit(l.plant[cell(o.x, o.z)]));
            let cost = d * (0.6 + 0.4 * o.breath) * (1.0 + o.kg / pack * 0.5);
            if d < seen && prey.is_none_or(|p| cost < p.0) {
                prey = Some((cost, k));
            }
        }
        let Some((_, k)) = prey else { return Wish::Roam };
        let o = &self.all[k];
        if apart(x, z, o.x, o.z) < REACH {
            // Teeth against weight, helped by the others and by tired prey.
            if self.chance.unit() < 0.3 * unit(pack / o.kg) * (1.4 - o.breath) {
                self.tally.caught += 1;
                dead.push(o.id);
            }
            return Wish::Stay;
        }
        Wish::To([o.x, o.z], self.all[i].breath > 0.15)
    }

    /// Move, around what cannot be crossed. Running costs breath and fat.
    fn go(&mut self, i: usize, kind: &Kind, wish: Wish, l: &Island) {
        let swing = self.chance.between(-0.5, 0.5);
        let b = &mut self.all[i];
        let small = 0.6 + 0.4 * unit(b.kg / kind.kg);
        let (mut dx, mut dz, mut far, run) = match wish {
            Wish::Stay => (0.0, 0.0, 0.0, false),
            Wish::To([x, z], run) => (x - b.x, z - b.z, apart(b.x, b.z, x, z), run),
            Wish::From([x, z]) => (b.x - x, b.z - z, f32::MAX, true),
            Wish::Roam => (cos(b.way + swing), sin(b.way + swing), f32::MAX, false),
        };
        let speed = kind.fast * small * if run { 0.35 + 0.65 * b.breath } else { STROLL };
        far = far.min(speed * SECONDS);
        b.breath = unit(b.breath + if run { -0.09 } else { 0.05 });
        if run {
            b.fat -= burns(b.kg) * 5.0 / MOMENTS;
        }
        let long = sqrt(dx * dx + dz * dz);
        if long < 1e-4 || far < 0.05 {
            return;
        }
        (dx, dz) = (dx / long, dz / long);
        let edge = Land::reach() - 0.5;
        // Straight on, or else a turn to either side, wider and wider.
        for turn in [swing * 0.3, 0.9, -0.9, 1.8, -1.8, 3.1] {
            let (c, s) = (cos(turn), sin(turn));
            let (ex, ez) = (dx * c - dz * s, dx * s + dz * c);
            let (x, z) = ((b.x + ex * far).clamp(-edge, edge), (b.z + ez * far).clamp(-edge, edge));
            let (mx, mz) = ((b.x + x) / 2.0, (b.z + z) / 2.0);
            let stuck = !walkable(l, cell(b.x, b.z));
            if walkable(l, cell(x, z)) && (stuck || walkable(l, cell(mx, mz))) {
                (b.x, b.z) = (x, z);
                b.way = atan2(ez, ex);
                return;
            }
        }
        b.way += 1.5;
    }

    /// Hunger, growth, birth, age and what becomes of the dead.
    pub(super) fn day(&mut self, l: &mut Island) {
        let cold = 1.0 + unit((8.0 - l.sky.heat) / 25.0) * 1.2;
        for i in (0..self.all.len()).rev() {
            let b = &mut self.all[i];
            let kind = &KINDS[b.kind as usize];
            b.age += 1.0;
            b.wary *= 1.0 - FORGETS;
            b.fat -= burns(b.kg) * cold;
            if b.kg < kind.kg && b.fat > stores(b.kg) * 0.25 {
                let more = (kind.kg / kind.grown).min(kind.kg - b.kg);
                b.kg += more;
                b.fat -= more * 0.08;
            }
            let worn = b.age > kind.old && self.chance.unit() < 0.02 * (b.age / kind.old);
            // The ice they stood on is gone.
            let drowned = !l.is_land(cell(b.x, b.z)) && !l.carries(cell(b.x, b.z)) && self.chance.unit() < 0.3;
            if b.fat <= 0.0 || worn || drowned {
                if b.fat <= 0.0 {
                    self.tally.starved += 1;
                } else {
                    self.tally.aged += 1;
                }
                b.fat = b.fat.max(0.0);
                self.die(i);
            }
        }
        self.breed(l);
        let frozen = (0..SIDE * SIDE).filter(|i| l.carries(*i)).count() as f32;
        // Now and then two swim over from another land. Where many of their kind live already, most of them swim on.
        for (k, kind) in KINDS.iter().enumerate() {
            if self.chance.unit() < COMES * l.nature.near * (1.0 + (frozen / 40.0).min(4.0)) / (1.0 + self.count(k) as f32 / 4.0) {
                let shore: Vec<usize> = (0..SIDE * SIDE).filter(|c| l.is_shore(*c) && walkable(l, *c)).collect();
                if !shore.is_empty() {
                    let at = shore[self.chance.below(shore.len())];
                    // Herds come as herds.
                    let many = 2 + (self.chance.unit() * kind.herd * 6.0) as u32;
                    (0..many).for_each(|_| self.put(k, at, kind.grown * 1.5));
                    self.tally.came += many;
                }
            }
        }
        for r in &mut self.remains {
            // What rots feeds the plants there.
            let at = cell(r.x, r.z);
            l.ash[at] = unit(l.ash[at] + r.day(&l.sky, &self.ways) * 0.03);
        }
        self.remains.retain(|r| !r.spent());
    }

    /// Whoever is grown, fat enough and not alone may have young when the days are long and mild.
    fn breed(&mut self, l: &Island) {
        if l.sky.sun < 1.0 && l.dials.seasons > 0.2 || l.sky.heat < 6.0 {
            return;
        }
        for i in 0..self.all.len() {
            let b = self.all[i].clone();
            let kind = &KINDS[b.kind as usize];
            let small = kind.kg * 0.08;
            let cost = small * kind.young as f32 * 0.15;
            let ready = b.kg >= kind.kg && b.age - b.bred > kind.grown * 0.7 && b.fat > stores(b.kg) * FIT + cost;
            // The thinner, the fewer young.
            let fit = unit((b.fat / stores(b.kg) - FIT) / FATTER);
            if !ready || self.chance.unit() > 5.0 / kind.grown * fit {
                continue;
            }
            let mate = |o: &&Beast| o.kind == b.kind && o.id != b.id && o.kg >= kind.kg && apart(b.x, b.z, o.x, o.z) < kind.room.1;
            let mates = self.all.iter().filter(mate).count();
            // Alone there are no young, and in a crowd there is no peace for them.
            if mates == 0 || mates > kind.room.0 {
                continue;
            }
            self.all[i].bred = b.age;
            self.all[i].fat -= cost;
            for _ in 0..kind.young {
                if self.all.len() >= MOST {
                    return;
                }
                self.next += 1;
                self.tally.born += 1;
                self.all.push(Beast {
                    id: self.next,
                    age: 0.0,
                    kg: small,
                    fat: stores(small) * 0.8,
                    bred: 0.0,
                    ..b.clone()
                });
            }
        }
    }
}
