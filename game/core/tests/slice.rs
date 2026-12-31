//! Chains of cause and effect that must appear by themselves. Each test sets up two scenes that differ in ONE thing.
//! Run with `-- --nocapture` to see the numbers. The same questions are asked of the prototype in `world-lab/slice-check.js`.

use aimpire_core::{
    digest::Digest,
    matter::{
        hands::{heat, Fire},
        laws::Sign,
        nature,
        Block::*,
        Lump, Ways,
    },
    slice::{fill, Sky, Slice, DT, FAST},
};

const WIDE: usize = 40;
const HIGH: usize = 26;

fn kilo(t: Lump) -> Lump {
    t.scale(1.0 / t.dry())
}
fn coal() -> Lump {
    Lump {
        wet: 0.0,
        ..kilo(heat(&nature::wood(), Fire::CAMP.shut(), &Ways::earth()).0)
    }
}

/// What a letter in a drawing stands for.
fn cell(c: char) -> Option<Lump> {
    let of = |t: Lump| Some(fill(&t, &Ways::earth()));
    let (wood, clay) = (kilo(nature::wood()), kilo(nature::clay()));
    match c {
        'g' => of(kilo(nature::granite())),
        'd' => of(Lump { wet: 0.0, bond: 0.6, ..clay }),
        'w' => of(Lump { wet: 0.08, ..wood }),
        'W' => of(Lump { wet: 0.35, ..wood }),
        'f' => of(Lump { wet: 0.0, heat: 650.0, ..wood }),
        'c' => of(coal()),
        'k' => of(Lump { heat: 800.0, ..coal() }),
        'm' => of(kilo(nature::meat())),
        'l' => of(kilo(nature::chalk())),
        'o' => {
            let (ore, coal) = (kilo(nature::greenstone()), coal());
            let mut t = Lump {
                wet: 0.0,
                bond: 0.1,
                ..ore.scale(0.7)
            };
            t.of.iter_mut().zip(coal.of).for_each(|(kg, c)| *kg += 0.3 * c);
            of(t)
        }
        _ => None,
    }
}

/// Two rows of granite, and the drawing on it. Rows are written top first.
fn scene_at(rows: &[&str], x0: usize, sky: Sky) -> Slice {
    let mut s = Slice::new(WIDE, HIGH, sky, Ways::earth());
    (0..2 * WIDE).for_each(|i| s.set(i, cell('g')));
    for (y, row) in rows.iter().rev().enumerate() {
        for (x, c) in row.chars().enumerate().filter(|(_, c)| *c != '.') {
            s.set((y + 2) * WIDE + x0 + x, cell(c));
        }
    }
    s
}
fn scene(rows: &[&str]) -> Slice {
    scene_at(rows, 16, Sky::default())
}

/// What a watcher could measure. `hot` is the greatest heat the hottest fuel holds for about twenty minutes.
#[derive(Default, Debug)]
struct Seen {
    hot: f64,
    air: f64,
    smoke: f64,
}
fn run(s: &mut Slice, hours: f64, mut each: impl FnMut(&mut Slice, u64)) -> Seen {
    let n = (hours * 3600.0 / (FAST * DT)).round() as u64;
    let (mut o, mut slow) = (Seen::default(), s.sky.heat);
    for k in 0..n {
        s.pass();
        let (mut peak, mut up, mut count) = (0.0f64, 0.0, 0.0);
        for i in (0..s.matter.len()).filter(|i| s.open[*i]) {
            o.smoke += s.smoke[i] / n as f64;
            if s.matter[i].is_some() {
                peak = peak.max(s.heat[i]);
                if s.heat[i] > 300.0 {
                    up += s.up[i].max(0.0);
                    count += 1.0;
                }
            }
        }
        slow += (peak - slow) * FAST * DT / 1200.0;
        o.hot = o.hot.max(slow);
        o.air += if count > 0.0 { up / count } else { 0.0 } / n as f64;
        each(s, k);
    }
    o
}
fn quiet(_: &mut Slice, _: u64) {}
/// Someone keeps the fire going: every few minutes empty places are filled from the top.
fn feed(cols: std::ops::Range<usize>, top: usize, what: char, minutes: f64) -> impl FnMut(&mut Slice, u64) {
    let every = (minutes * 60.0 / (FAST * DT)).round() as u64;
    let more = cell(what);
    move |s, k| {
        if k % every == 0 {
            for c in cols.clone() {
                if s.matter[top * WIDE + c].is_none() {
                    s.set(top * WIDE + c, more);
                }
            }
        }
    }
}
fn sum(s: &Slice, f: impl Fn(&Lump, usize) -> f64) -> f64 {
    s.matter.iter().enumerate().filter_map(|(i, t)| t.as_ref().map(|t| f(t, i))).sum()
}
fn ember(s: &Slice) -> f64 {
    sum(s, |t, _| t[Ember] + t[Life])
}

#[test]
fn fire_walks_along_a_woodpile_and_does_not_jump_a_gap() {
    let burnt = |rows: &[&str]| {
        let mut s = scene_at(rows, 12, Sky::default());
        let far = |s: &Slice| sum(s, |t, i| if i % WIDE > 17 { t[Ember] + t[Life] } else { 0.0 });
        let was = far(&s);
        run(&mut s, 2.0, quiet);
        1.0 - far(&s) / was
    };
    let (touching, gap) = (burnt(&[".wwwwwwwww", "fwwwwwwwww", "ffwwwwwwww"]), burnt(&[".w....wwwwwww", "fw....wwwwwww", "ff....wwwwwww"]));
    println!("part of the far end burnt: touching {touching:.2}, with a gap {gap:.2}");
    assert!(touching > 0.5 && gap < 0.1);
}

#[test]
fn damp_wood_burns_cooler_and_smokes_more_for_what_it_burns() {
    let fire = |rows: &[&str]| {
        let mut s = scene(rows);
        let was = ember(&s);
        let o = run(&mut s, 0.7, quiet);
        (o.hot, o.smoke / (was - ember(&s)))
    };
    let (dry, damp) = (fire(&[".wwww.", ".wffw.", "wwffww"]), fire(&[".WWWW.", ".WffW.", "WWffWW"]));
    println!("heat and smoke per kg: dry {dry:.2?}, damp {damp:.2?}");
    assert!(damp.0 < dry.0 - 30.0 && damp.1 > dry.1 * 1.1);
}

#[test]
fn walls_make_a_fire_hotter_and_a_chimney_hotter_still() {
    let mut open = scene(&[".cccc.", ".cccc.", ".ckkc.", "..cc.."]);
    let low = ["dccccd", "dccccd", "dckkcd", "..cc.."];
    let tall: Vec<&str> = std::iter::repeat_n("d....d", 8).chain(low).collect();
    let (a, b, c) = (run(&mut open, 3.0, quiet), run(&mut scene(&low), 3.0, quiet), run(&mut scene(&tall), 3.0, quiet));
    println!(
        "heat: open {:.0}, walled {:.0}, chimney {:.0}; air drawn: walled {:.3}, chimney {:.3}",
        a.hot, b.hot, c.hot, b.air, c.air
    );
    assert!(b.hot > a.hot + 20.0 && c.hot > b.hot + 20.0 && c.air > b.air * 1.1);
}

#[test]
fn covered_wood_turns_to_charcoal_and_open_wood_to_ash() {
    let coals = |rows: &[&str]| {
        let mut s = scene(rows);
        run(&mut s, 5.0, quiet);
        sum(&s, |t, _| if t[Ember] > 0.6 * t.dry() { t.dry() } else { 0.0 })
    };
    let open = coals(&["........", ".wwwwww.", ".wwwwww.", ".wwffww.", ".wwffww."]);
    let covered = coals(&["ddd.dddd", "dwwwwwwd", "dwwwwwwd", "dwwffwwd", "dwwffww."]);
    println!("kg of charcoal: open {open:.2}, covered {covered:.2}");
    assert!(covered > 2.0 * open && covered > 0.3);
}

#[test]
fn a_clay_lump_in_a_fed_bonfire_is_baked_for_good() {
    let mut s = scene(&[".wwwww.", "wwwdwww", "wwfffww", "wwfffww"]);
    // Clay is the only thing here with that much clay in it; it may sink as the wood burns.
    let locked = |s: &Slice| s.matter.iter().skip(2 * WIDE).flatten().find(|t| t[Clay] > 0.3 * t.dry()).map(|t| t[Water] / t.dry());
    let raw = locked(&s).unwrap();
    run(&mut s, 4.0, feed(17..22, 6, 'w', 10.0));
    let after = locked(&s).unwrap();
    println!("water locked in the clay: raw {raw:.3}, after {after:.4}");
    assert!(after < 0.4 * raw);
}

#[test]
fn smoke_gathers_under_a_roof() {
    let above = |rows: &[&str]| {
        let mut sum = 0.0;
        run(&mut scene(rows), 0.6, |s, _| sum += s.smoke[6 * WIDE + 18]);
        sum
    };
    let (open, roofed) = (above(&["..ww..", "..ff.."]), above(&["dddddd", "d....d", "d....d", "d.....", "d.ww..", "d.ff.."]));
    println!("smoke above the fire: open {open:.0}, roofed {roofed:.0}");
    assert!(roofed > open * 1.3);
}

#[test]
fn rain_puts_a_fire_out_and_carries_a_salt_from_the_ash() {
    let fire = |rain: f64| {
        let mut s = scene(&[".wwww.", ".wffw.", "wwffww"]);
        run(&mut s, 0.3, quiet);
        s.sky.rain = rain;
        (run(&mut s, 0.5, quiet).hot, s.seen.has(Sign::Hiss))
    };
    let (dry, wet) = (fire(0.0), fire(0.25));
    let mut s = scene(&[".wwww.", "dwffwd", "dwffwd"]);
    run(&mut s, 2.0, quiet);
    s.sky.rain = 0.1;
    run(&mut s, 1.0, quiet);
    let salt = sum(&s, |t, i| if s.looks[i].water { t[Salt] } else { 0.0 });
    println!("heat after: dry {:.0}, rain {:.0}; salt in the water {salt:.4} kg", dry.0, wet.0);
    assert!(wet.0 < dry.0 - 100.0 && wet.1 && salt > 1e-3);
}

#[test]
fn meat_hung_over_a_fire_dries() {
    let top = ["gggggggggg", "g...mm...g", "g........g", "g........g", "g........g", "g........g"];
    let wetness = |s: &Slice| {
        let all: Vec<f64> = s
            .matter
            .iter()
            .flatten()
            .filter(|t| t[Slick] > 0.08 * t.dry() && t[Life] > 0.3 * t.dry())
            .map(|t| t.wet / t.dry())
            .collect();
        all.iter().sum::<f64>() / all.len() as f64
    };
    let (mut fire, mut none) = (
        scene(&[&top[..], &["g..wwww...", "g..wffw...", "g..wffw..."]].concat()),
        scene(&[&top[..], &["g........."; 3]].concat()),
    );
    run(&mut fire, 5.0, feed(19..23, 4, 'w', 10.0));
    run(&mut none, 5.0, quiet);
    println!("wetness after five hours: over a fire {:.2}, without {:.2}", wetness(&fire), wetness(&none));
    assert!(wetness(&fire) < 0.85 * wetness(&none));
}

#[test]
fn chalk_in_a_fed_kiln_turns_to_thirsty_lime() {
    let rows: Vec<&str> = std::iter::repeat_n("d....d", 6).chain(["dccccd", "dcllcd", "dccccd", "dckkcd", ".cccc."]).collect();
    let mut s = scene(&rows);
    run(&mut s, 9.0, feed(17..21, 7, 'c', 5.0));
    let left = s.matter.iter().flatten().filter(|t| t[Lime] > 0.35 * t.dry()).map(|t| t.fizz / t[Lime]).fold(9.0, f64::min);
    println!("gas left in the chalk {left:.2} (0.78 when raw)");
    assert!(left < 0.4);
}

#[test]
fn the_same_scene_gives_the_same_slice_and_nothing_appears_from_nowhere() {
    let go = || {
        let mut s = scene(&[".wwww.", "dwffwd", "dwffwd"]);
        let earth = |s: &Slice| sum(s, |t, _| t[Rock] + t[Clay] + t[Lime] + t[Grey]);
        let was = earth(&s);
        run(&mut s, 0.5, quiet);
        assert!((earth(&s) - was).abs() < was * 0.01, "{was} became {}", earth(&s));
        assert!(s.heat.iter().chain(&s.gas).chain(&s.breath).all(|v| v.is_finite()));
        let mut d = Digest::new();
        s.digest(&mut d);
        d.end()
    };
    assert_eq!(go(), go());
}

#[test]
fn a_fresh_wind_fans_a_fire() {
    let fire = |wind| {
        let mut s = scene_at(&[".cccc.", "ccckcc", "cckkcc"], 16, Sky { wind, ..Sky::default() });
        let hot = run(&mut s, 1.0, quiet).hot;
        (hot, sum(&s, |t, _| t[Ember]))
    };
    let (calm, windy) = (fire(0.0), fire(8.0));
    println!("heat and kg of coal left: calm {calm:.1?}, in a wind of 8 m/s {windy:.1?}");
    assert!(windy.0 > calm.0 + 60.0 && windy.1 < calm.1 * 0.9);
}

#[test]
fn stones_under_a_fire_stay_warm_for_hours() {
    let mut s = scene(&["...wwww...", "..wwffww..", "..wwffww..", "..gggggg.."]);
    let i = 2 * WIDE + 20;
    run(&mut s, 1.0, quiet);
    let first = s.heat[i];
    run(&mut s, 3.0, quiet);
    println!("stone under a fire: {first:.0} after an hour, {:.0} after four; air {:.0}", s.heat[i], s.gas[i + 2 * WIDE]);
    assert!(s.heat[i] > 60.0);
}

#[test]
fn ore_gives_metal_in_a_blown_furnace_and_not_on_a_wood_fire() {
    let rows: Vec<&str> = std::iter::repeat_n("d....d", 5).chain(["dccccd", "dcoocd", "dccccd", "dccccd", "dkkkkd", "kkkkkd"]).collect();
    // Clean metal: cells that are mostly red metal, bare of breath.
    let metal = |s: &Slice| sum(s, |t, _| if t.parts().bare[Red as usize] > 0.6 * t.dry() { t.dry() } else { 0.0 });
    let mut blown = scene_at(&rows, 16, Sky { wind: 14.0, ..Sky::default() });
    let mut wood = scene(&["..oo..", "wwwwww", "wwffww", "wwffww"]);
    let red = |s: &Slice| sum(s, |t, _| t[Red]);
    let was = red(&blown);
    let o = run(&mut blown, 9.0, feed(17..21, 7, 'c', 5.0));
    run(&mut wood, 4.0, quiet);
    println!("clean metal: blown furnace {:.2} of {was:.2} kg at {:.0} degrees, wood fire {:.2}", metal(&blown), o.hot, metal(&wood));
    assert!((red(&blown) - was).abs() < 1e-6 && metal(&blown) > 0.05 && metal(&wood) == 0.0);
}
