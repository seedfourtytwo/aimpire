//! The laws of one day, in order.

use super::{
    fertile,
    island::{around, Island, SIDE, YEAR},
    seldom, star,
};
use crate::maths::{cos, pow, sin, sqrt};

type Law = fn(&mut Island);
pub const DAY: [(&str, Law); 16] = [
    ("sky", sky),
    ("years", seldom::years),
    ("rain", rain),
    ("water", water),
    ("springs", springs),
    ("growth", growth),
    ("woods", super::woods::woods),
    ("fire", fire),
    ("slide", slide),
    ("below", below),
    ("cooling", cooling),
    ("ice", ice),
    ("sea ice", seldom::sea_ice),
    ("sickness", seldom::sickness),
    ("ground", fertile::fades),
    ("stars", star::falls),
];

pub(super) fn unit(v: f32) -> f32 {
    v.clamp(0.0, 1.0)
}

/// Degrees that wind from the cold side takes away in the middle of winter, how much of that wind from the warm side brings, and degrees
/// that a land all under snow is colder because it throws the sunlight back.
const POLE: f32 = 1.5;
const MILDER: f32 = 0.35;
const WHITE: f32 = 0.5;

/// Degrees by which a clear spell in winter is colder than the usual, and a cloudy one warmer: clear nights let the warmth out. The swing
/// that brings them lasts about a week.
const SPELLS: f32 = 8.0;

/// Sun and seasons. A slow drift in sea warmth and a restless daily swing decide how dry or wet it is.
///
/// The wind turns slowly. Where it comes from decides whether a winter is soft or hard, so no two winters are alike.
fn sky(l: &mut Island) {
    let white = l.order.iter().filter(|i| l.snow[**i as usize] > 0.02).count() as f32 / l.order.len().max(1) as f32;
    let (d, year) = (l.dials, l.day as f32 / YEAR as f32 * std::f32::consts::TAU);
    let (s, c) = (&mut l.sky, &mut l.chance);
    let mut swing = |by: f32| (c.unit() - 0.5) * by;
    s.drift += swing(0.24) * d.temper - s.drift * 0.012;
    s.mood += swing(0.62) * sqrt(d.temper + 0.05) - s.mood * 0.14;
    s.sun = 1.0 + 0.45 * d.seasons * sin(year);
    s.heat = 14.0 + d.warmth + 9.0 * d.seasons * sin(year - 0.4) - s.cloud * 2.5 + s.drift * 1.5 + swing(5.0);
    let (far, from) = ((1.0 - sin(year - 0.4)) / 2.0 * d.seasons, cos(s.way));
    s.heat -= POLE * far * if from > 0.0 { from } else { from * MILDER } + WHITE * white;
    s.heat += SPELLS * far * s.mood;
    s.way += swing(0.7);
    let gust = 0.3 + s.mood.abs() * 0.9 + (swing(1.0) + 0.5) * 0.5 * d.temper;
    s.wind = [cos(s.way) * gust, sin(s.way) * gust];
    s.cloud = unit(0.47 + swing(0.36) + s.mood * 0.3 + s.drift * 0.2 + 0.08 * sin(year + 3.0));
    let warm = 1.0 + unit((s.heat - 5.0) / 25.0) * 0.8;
    s.rain = pow((s.cloud - 0.5).max(0.0), 1.4) * 0.62 * d.rain * warm * (0.4 + (swing(1.0) + 0.5) * 1.5);
}

/// Air pushed uphill drops its water, so the side facing the wind is green. Cold turns rain to snow.
fn rain(l: &mut Island) {
    let last = (SIDE - 1) as f32;
    let upwind = |v: usize, wind: f32| (v as f32 - wind * 2.0 + 0.5).clamp(0.0, last) as usize;
    for &i in &l.order {
        let i = i as usize;
        let from = upwind(i / SIDE, l.sky.wind[1]) * SIDE + upwind(i % SIDE, l.sky.wind[0]);
        let lift = ((l.rock[i] - l.rock[from].max(0.0)) / 5.0).clamp(-0.6, 1.2);
        let (heat, falls) = (l.sky.heat - l.rock[i] * 0.6, l.sky.rain * (1.0 + lift));
        if heat < 0.0 {
            l.snow[i] += falls;
        } else {
            l.pool[i] += falls;
        }
        if heat > 1.0 && l.snow[i] > 0.0 {
            let melt = l.snow[i].min(0.03 * heat);
            l.snow[i] -= melt;
            l.pool[i] += melt;
        }
    }
}

/// How often in a day water finds its way one cell further, and how much soil it takes along.
const SWEEPS: usize = 6;
const BITES: f32 = 0.004;

/// Water runs downhill and takes soil along, so many times over.
pub(super) fn runs(l: &mut Island, sweeps: usize) {
    let pull = sqrt(l.dials.gravity);
    for _ in 0..sweeps {
        for k in 0..l.order.len() {
            let i = l.order[k] as usize;
            if l.pool[i] <= 0.0 {
                continue;
            }
            let Some((j, drop)) = l.down(i) else { continue };
            // Never more than makes both as high, or a whole lake would jump to and fro and pile up into a tower.
            let level = (l.ground(i) + l.pool[i] - l.ground(j).max(0.0) - l.pool[j]) / 2.0;
            let run = l.pool[i].min((0.25 + drop * 0.35) * pull * l.pool[i]).min(level);
            l.pool[i] -= run;
            l.flow[i] += run;
            let roots = 1.0 - 0.94 * unit(l.plant[i] * 1.6);
            let bite = (l.soil[i] * 0.02).min(BITES * run * drop.min(2.0) * pull * roots);
            l.soil[i] -= bite;
            if l.is_land(j) {
                l.pool[j] += run;
                l.soil[j] += bite;
            }
        }
    }
}

/// Gravity pulls water down. Roots and soil drink first; what is left runs off, carries soil and floods the low ground.
fn water(l: &mut Island) {
    l.flow.fill(0.0);
    for i in l.order.iter().map(|i| *i as usize) {
        let room = (l.soil[i] - l.damp[i]).max(0.0);
        let drink = l.pool[i].min(room).min(0.05 + 0.3 * l.plant[i] * l.soil[i]) * (1.0 - l.baked[i]);
        l.damp[i] += drink;
        l.pool[i] -= drink;
        // Rock slowly turns to soil under roots.
        l.soil[i] += 0.000012 * l.plant[i];
    }
    runs(l, SWEEPS);
    for &i in &l.order {
        let i = i as usize;
        let dries = 0.0135 * l.sky.sun * ((l.sky.heat - l.rock[i] * 0.5 + 3.0) / 18.0).clamp(0.0, 1.8) * (1.0 - l.sky.cloud * 0.6);
        l.pool[i] = (l.pool[i] - dries).max(0.0);
        // Sand lets water through to the depths, clay keeps it.
        let sinks = l.damp[i] * (0.001 + 0.02 * l.sandy[i] * l.sandy[i]);
        l.deep[i] += sinks;
        l.damp[i] = (l.damp[i] - sinks - dries * (0.3 + 0.55 * l.plant[i])).min(l.soil[i]).max(0.0);
    }
}

/// How much of the water below moves on in a day, how much the ground holds, and how fast the rest wells up.
const CREEPS: f32 = 0.03;
const HOLDS: f32 = 1.0;
const WELLS: f32 = 0.1;

/// Water below the roots creeps downhill for months. Where much of it meets, it wells up: a spring, which a drought
/// weakens only slowly.
fn springs(l: &mut Island) {
    for k in 0..l.order.len() {
        let i = l.order[k] as usize;
        if let Some((j, _)) = l.down(i) {
            let moves = l.deep[i] * CREEPS;
            l.deep[i] -= moves;
            if l.is_land(j) {
                l.deep[j] += moves;
            }
        }
        let wells = (l.deep[i] - HOLDS).max(0.0) * WELLS;
        l.deep[i] -= wells;
        l.pool[i] += wells;
    }
}

/// How much what grows all around a spot helps what comes up there.
const SEEDS: f32 = 0.15;

/// Plants need warmth, water and soil. Ash feeds them.
fn growth(l: &mut Island) {
    let was = l.plant.clone();
    for &i in &l.order {
        let i = i as usize;
        // A little comes up from seeds the wind brings, and much more beside a wood, so bare ground greens over from its edges.
        let seeds = 0.015 + SEEDS * around(i).map(|(j, ..)| was[j]).sum::<f32>() / 8.0;
        let (heat, wet, p) = (l.sky.heat - l.rock[i] * 0.7, l.damp[i] / l.soil[i].max(0.05), l.plant[i]);
        let food = (l.soil[i] * 1.2).min(1.0) * (1.0 - 0.85 * unit(l.sandy[i] * 1.6 - 0.6)) * (1.0 + l.ash[i] + 0.6 * l.rich[i] + 0.6 * l.fresh[i]) * (1.0 - 0.9 * l.baked[i]);
        let mut now = p;
        if l.pool[i] > 0.5 {
            now -= 0.03 * p;
        } else if wet > 0.12 && heat > 4.0 {
            now += 0.03 * l.vigour(i) * (p + seeds) * (1.0 - p / food.clamp(0.05, 1.2)) * unit(wet * 2.2) * unit((heat - 4.0) / 12.0) * l.sky.sun;
        } else if wet < 0.05 && heat > 8.0 {
            now -= 0.018 * p;
            l.dead[i] += 0.018 * p;
        }
        l.plant[i] = now.clamp(0.0, 1.1);
        l.dead[i] *= 0.996;
        l.ash[i] *= 0.992;
    }
}

/// Lightning comes with warm storms. Fire jumps between dry plants, further with the wind, and leaves ash.
fn fire(l: &mut Island) {
    let (s, temper) = (&l.sky, l.dials.temper);
    let storm = s.rain > 0.03 && s.heat > 12.0 && l.chance.unit() < 0.16 * temper;
    let sultry = s.cloud > 0.4 && s.heat > 20.0 && l.chance.unit() < 0.05 * temper;
    l.sky.bolt = None;
    if (storm || sultry) && !l.order.is_empty() {
        let bolt = l.order[(l.chance.unit() * l.order.len() as f32) as usize];
        l.sky.bolt = Some(bolt);
        if l.tinder(bolt as usize) > 0.62 && l.plant[bolt as usize] > 0.08 {
            l.fire[bolt as usize] = 1.0;
        }
    }
    if l.fire.iter().all(|f| *f <= 0.0) {
        return;
    }
    let (wind, quench) = (l.sky.wind, unit(1.0 - l.sky.rain * 12.0));
    // Six rounds of spreading in a day.
    for _ in 0..6 {
        let mut next = vec![];
        for k in 0..l.order.len() {
            let i = l.order[k] as usize;
            if l.fire[i] <= 0.0 {
                continue;
            }
            for (j, a, b) in around(i) {
                if l.is_land(j) && l.fire[j] == 0.0 && l.plant[j] > 0.06 {
                    let along = 0.55 + 0.5 * (a as f32 * wind[0] + b as f32 * wind[1]);
                    if l.chance.unit() < unit(l.tinder(j) - 0.42) * along * quench {
                        next.push(j);
                    }
                }
            }
            l.ash[i] = unit(l.ash[i] + l.plant[i] * 0.4);
            l.plant[i] *= 0.45;
            l.fell(i, 0.5);
            l.dead[i] *= 0.3;
            l.fire[i] -= 0.34;
            if l.plant[i] < 0.03 || l.fire[i] < 0.0 {
                l.fire[i] = 0.0;
            }
        }
        l.watcher.burnt += next.len() as u32;
        next.into_iter().for_each(|j| l.fire[j] = 1.0);
    }
}

/// Steep, soaked soil without roots lets go.
fn slide(l: &mut Island) {
    l.watcher.slid = 0;
    for k in 0..l.order.len() {
        let i = l.order[k] as usize;
        if l.soil[i] < 0.3 || l.damp[i] < 0.8 * l.soil[i] {
            continue;
        }
        let Some((j, drop)) = l.down(i) else { continue };
        let push = drop * l.dials.gravity * (0.6 + l.damp[i] / l.soil[i] * 0.6) * (1.0 + l.below.shake);
        if push > 3.5 + 4.2 * unit(l.plant[i] * 1.5) {
            let gone = l.soil[i] * 0.7;
            l.soil[i] -= gone;
            l.damp[i] *= 0.3;
            l.plant[i] *= 0.15;
            l.fell(i, 0.8);
            if l.is_land(j) {
                l.soil[j] += gone;
                l.plant[j] *= 0.3;
            }
            l.watcher.slid += 1;
        }
    }
}

/// Strain builds in the ground and lets go. Heat builds under the peak and breaks out.
fn below(l: &mut Island) {
    let (c, b) = (&mut l.chance, &mut l.below);
    b.strain += 0.0025 * l.dials.below * c.unit();
    b.magma += 0.00066 * l.dials.below * c.unit();
    b.shake = 0.0;
    if b.strain > 0.35 && c.unit() < b.strain * 0.006 {
        b.shake = b.strain * 2.0;
        b.strain = 0.0;
    }
    if b.magma > 0.4 && c.unit() < b.magma * 0.004 {
        b.open = 12 + (c.unit() * 20.0) as u32;
        b.magma = 0.0;
    }
    if l.below.open == 0 {
        return;
    }
    l.below.open -= 1;
    let mut i = l.below.vent as usize;
    for _ in 0..14 {
        l.lava[i] = 1.0;
        l.rock[i] += 0.12;
        l.plant[i] = 0.0;
        if l.fire[i] == 0.0 {
            for (j, ..) in around(i) {
                if l.plant[j] > 0.2 && l.is_land(j) {
                    l.fire[j] = 1.0;
                }
            }
        }
        match l.down(i) {
            Some((j, _)) if l.is_land(j) && l.chance.unit() >= 0.08 => i = j,
            _ => break,
        }
    }
    for &i in &l.order {
        l.ash[i as usize] = unit(l.ash[i as usize] + 0.01);
    }
}

/// Lava cools and slowly breaks down into soil.
fn cooling(l: &mut Island) {
    for &i in &l.order {
        let i = i as usize;
        if l.lava[i] > 0.0 {
            l.lava[i] = (l.lava[i] - 0.02).max(0.0);
            l.soil[i] += 0.0005;
        }
    }
}

/// Square metres of thickness that one day at one degree below freezing adds, from Stefan's law: thick ice keeps the cold from the water
/// below, so it grows ever slower. And metres that a day at one degree above it melts.
const STEFAN: f32 = 0.0012;
const MELTS: f32 = 0.008;
/// Salt water freezes at this many degrees.
const SALTY: f32 = -1.8;
/// Water standing on the land freezes over if it is deeper than this.
const STANDS: f32 = 0.05;

/// How thick ice is a day later in this warmth. `fast` is how fast it grows, 1 where the water is shallow.
pub(super) fn freezes(had: f32, heat: f32, salt: bool, fast: f32) -> f32 {
    let above = heat - if salt { SALTY } else { 0.0 };
    if above < 0.0 {
        sqrt(had * had - STEFAN * fast * above)
    } else {
        (had - MELTS * above).max(0.0)
    }
}

/// Pools freeze before the sea does, and high ones first.
fn ice(l: &mut Island) {
    for k in 0..l.order.len() {
        let i = l.order[k] as usize;
        let pool = l.pool[i] > STANDS;
        if !pool && !l.is_shore(i) {
            l.ice[i] = 0.0;
            continue;
        }
        l.ice[i] = freezes(l.ice[i], l.sky.heat - l.rock[i] * 0.6, !pool, 1.0);
    }
}
