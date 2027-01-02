//! `lab replay FILE` replays a save from its first moment and says whether it ends in the same world.
//! `lab script SEED STEPS` plays a fixed busy script and prints the fingerprint, to compare machines.
//! `lab whole WORLDS DAYS` lets whole worlds pass, with stones and all, and says who is left and what they died of.
//! `lab each SEEDS STEPS | lab whole WORLDS DAYS | lab many WORLDS STEPS` runs many worlds at once on every core, to see how fast that goes.
//! `lab tribes WORLDS DAYS` lets people live in many lands and says how they fared; one land shows its days.
//! `lab beliefs WORLDS DAYS` says what people come to believe, whether it is so, and what believing it costs them.
//! `lab carved WORLDS DAYS [TRUST]` says how much more of a doing a tribe does once the god carved its word for it by its home.
//! `lab grows WORLDS DAYS` says what builds up inside a people: trust, agreement, opposite beliefs, and habits that last.
//! `lab splits WORLDS DAYS [HOW]` says whether peoples split, when and over what, against lands where likings fall on anybody.
//! `lab rites LANDS DAYS FROM [god]` says which moves people make against a lack, which last, and what they cost.
//! `lab winter LANDS` says what winter costs, how much Grow saves, and whether the warning was right.
//! `lab apart LANDS DAYS [FROM]` says how different the stories of many lands are.
//! `lab lands LANDS` shows what kinds of land there are, and `lab events LANDS YEARS` what happens there.
//! `lab traces LANDS DAYS` says how trails and heaps grow, and draws the worn ground of the first land.
//! `lab grazing LANDS YEARS` is the quick count of the same without people, `lab hunted LANDS DAYS` shows the herds beside people.
//! `lab herds LANDS FROM` says whether animals and plants keep a balance over three years.
//! `lab keep WORLDS FROM` says whether peoples come upon keeping food, and whether it feeds them in winter.
//! `lab skills LANDS FROM [few]` takes one skill away or teaches it to everybody, and says who lives through winter.
//! `lab lively LANDS FROM` says what becomes of lands without a god in two years: inventions, differences, skills that last.
//! `lab paths LANDS FROM DAYS` says how far apart lands, and the same land with other luck, go in days, things and order of skills.
//! `lab heads LANDS DAYS` says how well people judge changes as they grow older, and which rules they live by.
//! `lab science LANDS DAYS` says which rules whole peoples share and where they hold the opposite.
//! `lab guess LANDS DAYS FROM [cost]` says whether people learn to read a god who answers, one who does as it pleases and one who scolds.
//! `lab legends LANDS YEARS FROM [on|off|kind]` says whether what a god did in the first year still counts when nobody is left who saw it.
//! `lab curve LANDS FROM SKILLS` says how many can do something, day by day, with each kind of teacher. Skills are doings, such as 2,6.
//! `lab taught LANDS FROM SKILLS DAY DAY OPEN` lets only some doings give food on hard days and asks whether being taught saves lives.
//! `lab causes LANDS FROM` changes one thing on day 80 of the same lands and says what would have saved people.
//! `lab warm WORLDS FROM [one]` says the same of clothes and fire, and with `one` only what winter costs.
//! `lab years WORLDS YEARS` counts the living before and after each of the first winters.
//! `lab praise WORLDS DAYS` compares gods who praise nothing, everything, what is useful, or one thing, and one who scolds.
//! `lab speech WORLDS DAYS` compares lands with words, with one sound for everything, and without calls.

mod apart;
mod beliefs;
mod carved;
mod causes;
mod chill;
mod coin;
mod creed;
mod ends;
mod grows;
mod guess;
mod habit;
mod hard;
mod heads;
mod heaps;
mod herds;
mod homes;
mod keep;
mod ladder;
mod lasts;
mod legends;
mod lively;
mod meet;
mod names;
mod parched;
mod paths;
mod praise;
mod rites;
mod science;
mod shores;
mod skills;
mod speech;
mod splits;
mod stars;
mod taught;
mod teacher;
mod traces;
mod tribes;
mod voice;
mod warm;
mod winter;
mod woods;

use aimpire_core::{save, world::Replay, Deed, World, STEPS_PER_SECOND};
use std::{process::exit, time::Instant};

/// The same script as `page/same.mjs`, which runs it in the browser's version of the simulator.
fn script(seed: u64, steps: u64) -> World {
    let mut w = World::new(seed);
    for s in 0..steps as i32 {
        match s % 90 {
            5 => w.act(Deed::Stone {
                at: [(s * 37) % 9000, 9000, (s * 53) % 9000 - 4000],
            }),
            20 => w.act(Deed::Lift { thing: (s / 90 % 16) as u32 }),
            21..=60 => w.act(Deed::Carry {
                to: [s % 90 * 180 - 8000, 5000, 1500],
            }),
            61 => w.act(Deed::Drop),
            70 if !w.people.bodies.is_empty() => {
                let who = w.people.bodies[(s / 90) as usize % w.people.bodies.len()].id;
                w.act(Deed::Praise {
                    who,
                    much: if s % 180 < 90 { 800 } else { -800 },
                });
            }
            72 if s % 270 < 90 => {
                if let Some(who) = w.people.bodies.get((s / 270) as usize % 9).map(|b| b.id) {
                    w.act(Deed::HoldPerson { who });
                }
            }
            72 => {
                if let Some(id) = w.land.beasts.all.get((s / 90) as usize % 20).map(|b| b.id) {
                    w.act(Deed::HoldBeast { id });
                }
            }
            73..=85 => w.act(Deed::Carry {
                to: [(s % 90 - 80) * 900, 3000 + s % 3600 * 2, 2500],
            }),
            86 => w.act(Deed::Drop),
            87 => w.act(Deed::Word {
                x: (s * 13) % 30000 - 15000,
                z: (s * 7) % 30000 - 15000,
                sound: (s % 3600) as u16,
            }),
            88 if !w.people.bodies.is_empty() => {
                let who = w.people.bodies[(s / 90) as usize % w.people.bodies.len()].id;
                w.act(Deed::Heal { who });
                w.act(Deed::Carve { stone: (s / 90 % 16) as u32, who });
            }
            89 => {
                let at = [(s * 71) % 40000 - 20000, 0, (s * 29) % 40000 - 20000];
                w.act([Deed::Rain { at }, Deed::Grow { at }, Deed::Bolt { at }][(s / 90 % 3) as usize].clone());
            }
            _ => {}
        }
        w.pass();
    }
    w
}

/// Large seeds, as the page picks them.
fn scattered(n: u64) -> u64 {
    n * 2_654_435_761 % 4_294_967_291
}

fn quiet(seed: u64, steps: u64) -> World {
    let mut w = World::new(seed);
    (0..steps).for_each(|_| w.pass());
    w
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let number = |i: usize| args.get(i).and_then(|a| a.parse::<u64>().ok()).unwrap_or_else(|| usage());
    match args.first().map(String::as_str) {
        Some("replay") => {
            let path = args.get(1).unwrap_or_else(|| usage());
            let bytes = std::fs::read(path).unwrap_or_else(|e| fail(&format!("Can't read {path}: {e}")));
            let world = save::open(&bytes).unwrap_or_else(|e| fail(&format!("Can't open {path}: {e:?}")));
            let (seconds, deeds) = (world.step / STEPS_PER_SECOND, world.deeds.len());
            let mut replay = Replay::new(world.seed, world.deeds.clone(), world.step);
            while replay.pass() {}
            if replay.world.digest() != world.digest() {
                fail("The replay ended in a DIFFERENT world.");
            }
            println!("Same world: {:016x}, {seconds} s, {deeds} deeds, {} bytes", world.digest(), bytes.len());
        }
        Some("script") => println!("{:016x}", script(number(1), number(2)).digest()),
        // Lands nobody touches, one fingerprint each, to compare with the browser's version.
        Some("each") => (1..=number(1)).for_each(|n| println!("{:016x}", quiet(scattered(n), number(2)).digest())),
        Some("whole") => {
            let (worlds, days) = (number(1), number(2));
            std::thread::scope(|s| {
                (1..=worlds).for_each(|n| {
                    s.spawn(move || {
                        // Large and scattered, as the page picks them.
                        let seed = scattered(n);
                        let (mut w, mut died, mut told) = (World::new(seed), vec![], 0);
                        for _ in 0..days * aimpire_core::weather::DAY_STEPS {
                            w.pass();
                            for t in w.people.tales.iter().filter(|t| t.step >= told) {
                                if let aimpire_core::people::What::Died { how, .. } = &t.what {
                                    died.push(format!("{}{}{how:?}", ["R", "B"][t.tribe as usize], t.step / aimpire_core::weather::DAY_STEPS));
                                }
                            }
                            told = w.step;
                        }
                        let left = [0, 1].map(|t| w.people.bodies.iter().filter(|b| b.tribe == t).count());
                        println!("land {seed}: {left:?} left, died: {}", died.join(" "));
                    });
                });
            });
        }
        Some("many") => {
            let (worlds, steps) = (number(1), number(2));
            let cores = std::thread::available_parallelism().map_or(1, |n| n.get() as u64);
            let start = Instant::now();
            std::thread::scope(|s| {
                for c in 0..cores {
                    s.spawn(move || (c..worlds).step_by(cores as usize).for_each(|seed| drop(script(seed, steps))));
                }
            });
            let took = start.elapsed().as_secs_f64();
            let lived = (worlds * steps) as f64 / STEPS_PER_SECOND as f64;
            println!("{worlds} worlds on {cores} cores: {lived:.0} s of world time in {took:.2} s, {:.0} times real time", lived / took);
        }
        Some("tribes") => tribes::run(number(1), number(2), args.get(3).is_some_and(|a| a == "blind")),
        Some("beliefs") => beliefs::run(number(1), number(2)),
        Some("praise") => praise::run(number(1), number(2), args.get(3).map(String::as_str)),
        Some("speech") => speech::run(number(1), number(2)),
        Some("coin") => coin::run(),
        Some("names") => names::run(number(1), number(2), number(3), args.get(4).map(String::as_str)),
        Some("carved") => carved::run(number(1), number(2), args.get(3).and_then(|t| t.parse().ok())),
        Some("herds") => herds::run(number(1)),
        Some("hunted") => herds::hunted(number(1), number(2)),
        Some("events") => apart::events(number(1), number(2) as u32),
        Some("hard") => hard::run(number(1) as usize, number(2) == 1),
        Some("lasts") => lasts::run(number(1)),
        Some("woods") => woods::run(number(1), number(2)),
        Some("matters") => ladder::worlds(number(1)),
        Some("ladder") => ladder::run(number(1), number(2) as f64 / 10.0),
        Some("parched") => parched::run(number(1), number(2), number(3)),
        Some("chill") => chill::run(number(1), number(2) as u32),
        Some("shores") => shores::run(number(1), number(2)),
        Some("homes") => homes::run(number(1), number(2)),
        Some("heaps") => heaps::run(number(1), number(2)),
        Some("ends") => ends::run(number(1), number(2), args.get(3).and_then(|a| a.parse().ok()).unwrap_or(300), args.get(4).is_some()),
        Some("stars") => stars::run(number(1), number(2), args.get(3).is_some()),
        Some("gardens") => apart::gardens(number(1), number(2)),
        Some("lands") => apart::lands(number(1)),
        Some("apart") => apart::run(number(1), number(2)),
        Some("traces") => traces::run(number(1), number(2)),
        Some("grazing") => herds::alone(number(1), number(2) as u32),
        Some("causes") => causes::run(number(1)),
        Some("winter") => winter::run(number(1)),
        Some("keep") => keep::run(number(1), number(2)),
        Some("lively") => lively::run(number(1), number(2)),
        Some("heads") => heads::run(number(1), number(2), args.get(3).is_some()),
        Some("science") if args.len() < 4 => science::grows(number(1)),
        Some("science") => science::run(number(1), number(2)),
        Some("habit") => habit::run(number(1), number(2), number(3) as usize),
        Some("peace") => voice::peace(number(1), number(2)),
        Some("legends") => legends::run(number(1), number(2), number(3), args.get(4).map(String::as_str)),
        Some("guess") => guess::run(number(1), number(2), number(3), args.get(4).is_some()),
        Some("creed") => creed::run(number(1), number(2), number(3), args.get(4).map(String::as_str)),
        Some("voice") => voice::run(number(1), number(2), args.get(3).is_some()),
        Some("meet") => meet::run(number(1), number(2), args.get(3).and_then(|a| a.parse().ok()).unwrap_or(500), args.get(4).is_some()),
        Some("dump") => heads::dump(number(1), number(2)),
        Some("paths") => paths::run(number(1), number(2), number(3)),
        Some("curve") => taught::curve(number(1), number(2), &list(args.get(3))),
        Some("taught") => taught::run(number(1), number(2), &list(args.get(3)), number(4)..number(5), &list(args.get(6))),
        Some("skills") => skills::run(number(1), number(2), args.get(3).is_some()),
        Some("warm") => warm::run(number(1), number(2), args.get(3).is_some_and(|a| a == "one")),
        Some("years") => warm::years(number(1), number(2)),
        Some("splits") => splits::run(number(1), number(2), args.get(3).and_then(|h| h.parse().ok())),
        Some("rites") => rites::run(number(1), number(2), number(3), args.get(4).is_some()),
        Some("grows") => grows::run(number(1), number(2)),
        _ => usage(),
    }
}

/// Numbers with commas between them.
fn list(arg: Option<&String>) -> Vec<usize> {
    arg.map_or(vec![], |a| a.split(',').filter_map(|n| n.parse().ok()).collect())
}

fn fail(why: &str) -> ! {
    eprintln!("{why}");
    exit(1)
}
fn usage() -> ! {
    fail("Use: lab replay FILE | lab script SEED STEPS | lab each SEEDS STEPS | lab whole WORLDS DAYS | lab many WORLDS STEPS | lab tribes WORLDS DAYS | lab speech WORLDS DAYS | lab beliefs WORLDS DAYS | lab praise WORLDS DAYS | lab carved WORLDS DAYS | lab grows WORLDS DAYS | lab splits WORLDS DAYS | lab keep WORLDS FROM | lab skills LANDS FROM [few] | lab lively LANDS FROM | lab curve LANDS FROM SKILLS | lab taught LANDS FROM SKILLS DAY DAY OPEN | lab warm WORLDS FROM | lab years WORLDS YEARS | lab herds LANDS FROM | lab apart LANDS DAYS [FROM] | lab lands LANDS | lab gardens LANDS DAYS | lab heaps LANDS DAYS | lab ends LANDS DAYS [FROM [apart]] | lab stars LANDS DAYS [none] | lab meet LANDS DAYS [FROM [apart]] | lab events LANDS YEARS | lab traces LANDS DAYS | lab grazing LANDS YEARS | lab heads LANDS DAYS [silent] | lab science LANDS DAYS | lab rites LANDS DAYS FROM [god] | lab paths LANDS FROM DAYS | lab voice LANDS DAYS [off] | lab creed LANDS DAYS FROM [rain|strike|off|rainoff] | lab peace LANDS DAYS | lab habit LANDS DAYS DOING | lab hunted LANDS DAYS")
}
