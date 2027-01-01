//! The watcher. It names what already happened and what can be seen coming. The land never reads these names.

use super::island::Island;
use crate::maths::sqrt;
use serde::{Deserialize, Serialize};

/// Add new ones at the end: saves count on the order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Event {
    Storm,
    Flood,
    Drought,
    Wildfire,
    Slide,
    Frost,
    Quake,
    Lava,
    Blight,
    SeaIce,
    Veil,
    Star,
}
pub const EVENTS: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct News {
    pub day: u32,
    pub what: Event,
    /// How big: the share of the land for a flood, drought, wildfire or frost; otherwise 0.
    pub size: f32,
}

/// Old news is dropped beyond this many.
const KEPT: usize = 200;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Watcher {
    pub burnt: u32,
    pub slid: u32,
    dry_days: u32,
    /// The share of land usually under water, such as lakes.
    usual: Option<f32>,
    last: [Option<u32>; EVENTS],
}

pub fn watch(l: &mut Island) {
    let all = l.order.len().max(1) as f32;
    let share = |test: &dyn Fn(usize) -> bool| l.order.iter().filter(|i| test(**i as usize)).count() as f32 / all;
    let flood = share(&|i| l.pool[i] > 0.55);
    let dry = share(&|i| l.damp[i] < 0.14 * l.soil[i]);
    let snow = share(&|i| l.snow[i] > 0.05);
    let ill = share(&|i| l.ill[i] > 0.0);
    let over = (0..l.ice.len()).filter(|i| l.carries(*i)).count() as f32 / all;
    let burning = l.fire.iter().any(|f| *f > 0.0);
    let [wx, wy] = l.sky.wind;
    let gust = sqrt(wx * wx + wy * wy);

    let (w, news, day) = (&mut l.watcher, &mut l.news, l.day);
    w.dry_days = if dry > 0.35 { w.dry_days + 1 } else { w.dry_days.saturating_sub(2) };
    // The same thing is not told again until `gap` days after it ended.
    let last = &mut w.last;
    let mut say = |what: Event, on: bool, size: f32, gap: u32| {
        if on {
            if last[what as usize].is_none_or(|d| day - d >= gap) {
                news.push(News { day, what, size });
            }
            last[what as usize] = Some(day);
        }
    };
    if day > 40 {
        say(Event::Flood, flood - w.usual.unwrap_or(flood) > 0.035, flood, 25);
        say(Event::Drought, w.dry_days > 14, dry, 40);
        let burnt = w.burnt as f32 / all;
        say(Event::Wildfire, burnt > 0.03, burnt, 12);
        if burnt > 0.03 || !burning {
            w.burnt = 0;
        }
        say(Event::Slide, w.slid >= 3, 0.0, 12);
        say(Event::Storm, gust > 1.35 && l.sky.rain > 0.1, 0.0, 15);
        say(Event::Frost, snow > 0.6 && l.sky.heat < -4.0, snow, 40);
    }
    say(Event::Blight, ill > 0.02, ill, 60);
    say(Event::SeaIce, over > 0.08, over, 60);
    say(Event::Veil, l.sky.veil > 0.1, l.sky.veil, 90);
    say(Event::Quake, l.below.shake > 0.0, 0.0, 0);
    say(Event::Lava, l.below.open > 0, 0.0, 40);
    say(Event::Star, l.stars.iter().any(|s| s.day == day), 0.0, 0);
    w.usual = Some(w.usual.map_or(flood, |u| u * 0.98 + flood * 0.02));
    let extra = l.news.len().saturating_sub(KEPT);
    l.news.drain(..extra);
}
