//! What people leave on the land as time goes by: trails that feet wear, and heaps of what they ate.

use aimpire_core::{
    marks::METRES,
    people::{body::far, heaps::KINDS},
    weather::DAY_STEPS,
    World,
};

const LOOKS: [u64; 6] = [20, 60, 100, 140, 200, 260];
/// Worn enough to see, and metres from a home within which it is just the home.
const SHOWS: f32 = 0.4;
const HOME: f32 = 6.0;

fn middle(i: usize) -> [f32; 2] {
    [i % METRES, i / METRES].map(|v| v as f32 + 0.5 - METRES as f32 / 2.0)
}

/// Land by land: cells of trail away from homes, how many of them have a trail on two sides or fewer (a line, not a patch),
/// cells worn at homes, and the heaps of every kind.
fn look(w: &World) -> Vec<f32> {
    let worn = &w.land.marks.worn;
    let at_home = |i: usize| w.people.tribes.iter().any(|t| far(t.home, middle(i)) < HOME);
    let shows: Vec<usize> = (0..METRES * METRES).filter(|i| worn[*i] > SHOWS).collect();
    let trail: Vec<usize> = shows.iter().copied().filter(|i| !at_home(*i)).collect();
    let beside = |i: usize| {
        [i.wrapping_sub(1), i + 1, i.wrapping_sub(METRES), i + METRES]
            .iter()
            .filter(|j| worn.get(**j).is_some_and(|v| *v > SHOWS))
            .count()
    };
    let lines = trail.iter().filter(|i| beside(**i) <= 2).count();
    let mut out = vec![trail.len() as f32, lines as f32, (shows.len() - trail.len()) as f32, w.people.bodies.len() as f32];
    out.extend((0..KINDS).map(|k| w.people.heaps.all.iter().filter(|h| h.kind as usize == k).map(|h| h.much).sum::<f32>()));
    out.push(w.people.heaps.all.len() as f32);
    out
}

fn draw(w: &World) {
    for z in 0..METRES {
        let row: String = (0..METRES)
            .map(|x| {
                let i = z * METRES + x;
                let h = w.land.height(middle(i)[0], middle(i)[1]);
                let v = w.land.marks.worn[i];
                if w.people.tribes.iter().any(|t| far(t.home, middle(i)) < 0.8) {
                    'H'
                } else if h < 0.0 {
                    ' '
                } else if v < 0.1 {
                    '.'
                } else {
                    char::from(b'0' + (v * 10.0) as u8)
                }
            })
            .collect();
        println!("{row}");
    }
}

pub fn run(lands: u64, days: u64) {
    let live = |k: u64| {
        let mut w = World::new((k + 200) * 7919 + 1);
        let mut out = vec![];
        for d in 1..=days {
            (0..DAY_STEPS).for_each(|_| w.pass());
            if LOOKS.contains(&d) {
                out.push(look(&w));
                if k == 0 {
                    println!("day {d}");
                    draw(&w);
                }
            }
        }
        out
    };
    let live = &live;
    let all: Vec<Vec<Vec<f32>>> = std::thread::scope(|s| {
        let work: Vec<_> = (0..4).map(|c| s.spawn(move || (c..lands).step_by(4).map(live).collect::<Vec<_>>())).collect();
        work.into_iter().flat_map(|w| w.join().expect("a land")).collect()
    });
    for (n, d) in LOOKS.iter().filter(|d| **d <= days).enumerate() {
        let mean = |c: usize| all.iter().map(|a| a[n][c]).sum::<f32>() / lands as f32;
        println!(
            "day {d}: trail {:.0} cells, {:.0} of them in lines; worn at home {:.0}; people {:.0}; heaps {:.1}: fishbones {:.0}, bones {:.0}, root tops {:.0}, fruit {:.0}, husks {:.0}",
            mean(0),
            mean(1),
            mean(2),
            mean(3),
            mean(9),
            mean(4),
            mean(5),
            mean(6),
            mean(7),
            mean(8)
        );
    }
}
