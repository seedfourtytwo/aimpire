//! One body: where it is, what it lacks, how strong it is, and what it is busy with.

use super::{
    beliefs::Belief,
    bonds::PEOPLES,
    ground::WADES,
    speech::Heard,
    stars::Errand,
    strangers::{Dealt, Toward},
};
use crate::{
    craft::{doings::DOINGS, looks, Thing},
    digest::Digest,
    land::Land,
    minds::{
        body::NEEDS,
        person::Known,
        tongue::{Sound, Tongue},
        Plan, Tried,
    },
    weather::DAY_STEPS,
};
use serde::{Deserialize, Serialize};

/// Half the height of a body in the air, in metres. A little more than life, like the people on the page, so a hand can take hold of them.
pub const HALF: f32 = 1.35;
/// How many metres ahead somebody looks for the easiest ground, and how much they prefer well-trodden ground to none.
const LOOKS: f32 = 1.5;
const EASY: f32 = 4.0;
/// Straight on, and turns of 20, 40 and 55 degrees to either side, as cosine and sine.
const ASIDE: [(f32, f32); 7] = [(1.0, 0.0), (0.9397, 0.342), (0.9397, -0.342), (0.766, 0.6428), (0.766, -0.6428), (0.5736, 0.8192), (0.5736, -0.8192)];
/// Metres a second on flat ground.
const PACE: f32 = 1.8;
/// How much thirst and hunger grow in a second, and cold at freezing point.
const DRIES: f32 = 0.0035;
pub(super) const HUNGERS: f32 = 0.004;
const COOLS: f32 = 0.008;
/// How much of the cold is wind, and stays away where nothing blows.
const BITES: f32 = 0.5;
/// How much more food a naked body needs at freezing point, against a mild day: it burns food to stay warm.
const BURNS_MORE: f32 = 1.0;
/// A body feels no cold above this many degrees.
const MILD: f32 = 16.0;
/// How much of a need one unit of good stills.
pub(super) const STILLS: f32 = 0.3;
/// Whoever lacks less food than `FED` puts on fat, at most so much a second, and that makes them hungry sooner. Above `LEAN` they live on it.
/// Fat is counted in hunger: 1 is about a day without food, twice as fast in the cold.
const FED: f32 = 0.45;
const LEAN: f32 = 0.85;
const FATTENS: f32 = 0.0012;
/// The most fat a body of the usual build has.
pub const PLUMP: f32 = 3.0;
/// What keeps less warm than this is not worth wearing.
const RAGS: f32 = 0.15;
/// By how much less a starving body burns at most.
const SLOWS: f32 = 0.35;
/// Above this, bodies do what bodies do without being taught.
const URGE: f32 = 0.7;
/// How a need presses against the others. Thirst and cold kill three times sooner than hunger, so between two that are unbearable they
/// come first. Without this whole peoples sat over poor food and died of thirst beside a stream.
const PRESSES: [f32; NEEDS] = [1.15, 1.0, 1.15];
/// What bare hands and a warm neighbour give when an urge takes over.
pub(super) const BARE: [f32; NEEDS] = [0.5, 0.45, 0.45];

/// What somebody has around the shoulders.
#[derive(Clone, Serialize, Deserialize)]
pub struct Worn {
    pub thing: Thing,
    /// How warm it keeps, in units of good. It thins out from day to day.
    pub warm: f32,
}

/// What somebody is on their way to do.
#[derive(Clone, Serialize, Deserialize)]
pub enum Busy {
    /// Something they thought of.
    Try(Box<Plan<Thing>>),
    /// Drink from the hand, pick what can be eaten raw, or huddle. Every newborn animal can do that much.
    Urge(u8),
}

impl Busy {
    /// What the ground has to give for it, as `Ground::gives` counts.
    pub fn seeks(&self) -> usize {
        match self {
            Busy::Urge(1) => super::ground::RAW,
            _ => self.doing(),
        }
    }
    pub fn doing(&self) -> usize {
        match self {
            Busy::Try(plan) => plan.doing,
            Busy::Urge(need) => [0, 5, 1][*need as usize],
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub enum Goal {
    Think,
    Walk {
        cell: usize,
        tries: u8,
        then: Busy,
    },
    Do {
        cell: usize,
        until: u64,
        then: Busy,
    },
    /// Run from something.
    Flee {
        cell: usize,
        until: u64,
    },
    /// On the way to a star or home from there. In `stars.rs`.
    Trip {
        errand: Errand,
        since: u64,
    },
    /// Go and look at what the god set down there, with an idea what it may be good for.
    Look {
        cell: usize,
        plan: Box<Plan<Thing>>,
    },
    /// Make some moves at a spot, in metres, until a step. `led` is the one who began.
    Rite {
        at: [f32; 2],
        moves: super::rites::Moves,
        lack: u8,
        began: u64,
        until: u64,
        /// How much the one who began believes in it.
        faith: f32,
        led: bool,
        /// Who that is.
        by: u32,
        /// What the one who began holds to, or what may come of this.
        creed: Box<super::creed::Creed>,
        /// What they were at, to go on with afterwards.
        back: Box<Goal>,
    },
    /// Out at sea on a thing that floats. In `adrift.rs`.
    Adrift {
        thing: Box<Thing>,
        since: u64,
        /// No shore was in sight since.
        lost: bool,
    },
    /// Walk to where others live.
    Visit {
        cell: usize,
        until: u64,
    },
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Body {
    pub id: u32,
    pub tribe: u8,
    /// The step it was born at. Below zero for the first people, who wake up grown.
    pub born: i64,
    pub parent: Option<u32>,
    /// Metres from the middle of the land.
    pub at: [f32; 2],
    /// Hunger stilled and grown since this morning, for `fare.rs`.
    pub ate: f32,
    pub used: f32,
    /// Water, food and warmth it lacks, 0 to 1.
    pub wants: [f32; NEEDS],
    /// What they have put on in good days, and live on when there is nothing to eat. From 0 to `PLUMP`.
    pub fat: f32,
    /// Seeds of fruit they ate, which they leave wherever they go in the next day.
    pub seeds: f32,
    /// How tall and broad it is, 1 as usual. It comes from the parent, a little changed, and stays for life.
    pub build: f32,
    /// 1 is healthy. At 0 it dies.
    pub strength: f32,
    /// What they expect of the god, from -1, only harm, to 1, only good. Everybody starts at 0.
    pub trust: f32,
    /// What hurt them last, and whether the god did it.
    pub harmed: Option<(super::How, bool)>,
    /// They fell into deep water and have not reached land yet.
    pub swims: bool,
    pub goal: Goal,
    /// The last thing they tried, with the reasons, and what they did it with.
    pub last: Option<(Tried, Thing)>,
    pub worn: Option<Worn>,
    /// What sounds mean to them.
    pub tongue: Tongue,
    /// What they believe, whether it is so or not.
    pub beliefs: Vec<Belief>,
    /// For each doing: how much better or worse than hoped it usually goes. People hope for the best they ever had.
    pub usual: Vec<f32>,
    /// Food in hand that they could not eat. By morning it is gone.
    pub spare: f32,
    /// How much they like others, by number, from -1 to 1.
    pub bonds: Vec<(u32, f32)>,
    /// The last call they heard or carving they read, until they know what it was about.
    pub heard: Option<Heard>,
    /// What they called out for what they are doing now.
    pub called: Option<Sound>,
    /// Who does the same beside them right now.
    pub with: Option<u32>,
    /// They have a piece of a star in their arms.
    pub carries: bool,
    /// The people they belonged to before the sea brought them to another.
    pub left: Option<u8>,
    /// How they stand to each other people, and what they last did to one of them.
    pub toward: [Toward; PEOPLES],
    /// Whom they go by, in order of birth, and how much.
    pub heed: Vec<(u32, f32)>,
    pub dealt: Option<Dealt>,
    /// For each doing: how often calling others to it brought them help, 0 to 1.
    pub pays: Vec<f32>,
    /// The moves they believe in, and what they hope for.
    pub devout: super::rites::Devout,
    /// The spot and the moves they hold to, if any.
    pub creed: Option<super::creed::Creed>,
    /// What they expect the god to do, and when.
    pub reads: super::guess::Reads,
    /// What they tell of the god.
    pub stories: Vec<super::legends::Story>,
    /// What they call things that have no word.
    pub naming: super::names::Naming,
}

pub fn far(a: [f32; 2], b: [f32; 2]) -> f32 {
    ((a[0] - b[0]) * (a[0] - b[0]) + (a[1] - b[1]) * (a[1] - b[1])).sqrt()
}

impl Body {
    pub fn new(id: u32, tribe: u8, born: i64, parent: Option<u32>, at: [f32; 2]) -> Self {
        Self {
            id,
            tribe,
            born,
            parent,
            at,
            ate: 0.0,
            used: 0.0,
            wants: [0.3; NEEDS],
            fat: 0.0,
            seeds: 0.0,
            build: 1.0,
            strength: 1.0,
            trust: 0.0,
            harmed: None,
            swims: false,
            goal: Goal::Think,
            last: None,
            worn: None,
            tongue: Tongue::default(),
            beliefs: vec![],
            usual: vec![0.0; DOINGS],
            bonds: vec![],
            spare: 0.0,
            heard: None,
            called: None,
            with: None,
            carries: false,
            left: None,
            toward: Default::default(),
            heed: vec![],
            dealt: None,
            pays: vec![0.5; DOINGS],
            devout: Default::default(),
            creed: None,
            reads: Default::default(),
            stories: vec![],
            naming: Default::default(),
        }
    }

    /// Whole days it has lived.
    pub fn days(&self, step: u64) -> i64 {
        (step as i64 - self.born) / DAY_STEPS as i64
    }

    pub fn there(&self, spot: [f32; 2]) -> bool {
        far(self.at, spot) < 0.5
    }

    /// Which way to go for a spot this far off: straight, or a little aside where others have trodden the ground. Nobody plans a way, and
    /// every step still brings them nearer. Trails come of it because those who follow tread them further.
    fn steer(&self, to: [f32; 2], left: f32, land: &Land) -> [f32; 2] {
        let way = [0, 1].map(|k| (to[k] - self.at[k]) / left);
        if left < LOOKS * 1.5 || self.swims {
            return way;
        }
        let mut best = (0.0, way);
        for (c, s) in ASIDE {
            let to = [way[0] * c - way[1] * s, way[0] * s + way[1] * c];
            let good = c * (1.0 + EASY * land.worn(self.at[0] + to[0] * LOOKS, self.at[1] + to[1] * LOOKS));
            if good > best.0 + 1e-4 {
                best = (good, to);
            }
        }
        best.1
    }

    /// One turn towards a spot. False if the sea is in the way.
    pub fn walk(&mut self, to: [f32; 2], land: &Land, seconds: f32) -> bool {
        let left = far(self.at, to);
        if left < 0.5 {
            return true;
        }
        let here = land.footing(self.at[0], self.at[1]);
        // Where a trail leads into the water they go straight.
        if here < -0.1 {
            self.swims = true;
        }
        let straight = [0, 1].map(|k| (to[k] - self.at[k]) / left);
        let mut way = self.steer(to, left, land);
        if way != straight && land.footing(self.at[0] + way[0], self.at[1] + way[1]) < 0.0 {
            way = straight;
        }
        let ahead = |stride: f32| [0, 1].map(|k| self.at[k] + way[k] * stride);
        let near = ahead(0.5);
        let slope = (land.footing(near[0], near[1]) - here).abs() * 2.0;
        // A trodden path is quicker than thicket.
        let path = 1.0 + 0.3 * land.worn(self.at[0], self.at[1]);
        let path = if self.swims || land.island.pool[super::ground::cell(self.at)] > WADES { path * 0.5 } else { path };
        let next = ahead((PACE * path * seconds / (1.0 + slope)).min(left));
        let deep = land.footing(next[0], next[1]);
        if deep > -0.1 {
            self.swims = false;
        }
        if deep < -0.1 && deep < here && !self.swims {
            return false;
        }
        self.at = next;
        true
    }

    /// The same, twice as fast. False once they are there or cannot go on.
    pub fn run(&mut self, to: [f32; 2], land: &Land, seconds: f32) -> bool {
        !self.there(to) && self.walk(to, land, seconds * 2.0)
    }

    /// A strong need that nothing they know of stills better than bare hands would.
    pub fn urge(&self, known: Option<&Vec<Vec<Known>>>) -> Option<u8> {
        let known = known?;
        let strong = |need: &usize| self.wants[*need] > if known.iter().flatten().any(|k| k.gave[*need] > BARE[*need]) { 0.80 } else { URGE };
        (0..NEEDS)
            .filter(strong)
            .max_by(|a, b| (self.wants[*a] * PRESSES[*a]).total_cmp(&(self.wants[*b] * PRESSES[*b])))
            .map(|need| need as u8)
    }

    /// Give in to an urge. Returns the food it took from the land.
    pub fn bare(&mut self, need: u8, much: f32) -> f32 {
        let mut gave = [0.0; NEEDS];
        gave[need as usize] = much;
        self.feel(gave);
        gave[1]
    }

    pub fn feel(&mut self, gave: [f32; NEEDS]) {
        let hungry = self.wants[1];
        for (want, gave) in self.wants.iter_mut().zip(gave) {
            *want = (*want - STILLS * gave).clamp(0.0, 1.0);
        }
        self.ate += hungry - self.wants[1];
    }

    /// Put it on and keep it on, if it keeps warm at all.
    pub fn dress(&mut self, thing: &Thing, warm: f32) {
        self.worn = (warm > RAGS).then(|| Worn { thing: thing.clone(), warm });
    }

    /// A day of walking about wears clothes thin, weak stuff sooner. Rags fall off.
    pub fn fray(&mut self) {
        let Some(worn) = &mut self.worn else { return };
        let weak = worn.thing.kinds.iter().map(|k| k.pull).fold(f32::MAX, f32::min);
        worn.warm *= 1.0 - (0.15 / weak).min(0.5);
        if worn.warm < RAGS {
            self.worn = None;
        }
    }

    /// What its build does to a body: how much it burns, how much fat it can carry, and how fast it cools. Weight grows with the third power
    /// of height and what a body burns a little slower than weight, so a big one lasts longer without food and a small one needs less each day.
    /// Warmth is lost through the skin, which a big body has less of for its weight.
    pub fn frame(build: f32) -> (f32, f32, f32) {
        (build * build * (0.75 + 0.25 * build), build * build * build, 1.0 / build)
    }

    /// Time wears on a body. `heat` is in degrees, `lee` is how much of the wind is kept off, 0 to 1.
    pub fn wear(&mut self, heat: f32, lee: f32, seconds: f32) {
        if self.strength <= 0.0 {
            return;
        }
        // What they wear keeps the cold out wherever they go.
        let chill = ((MILD - heat) / MILD).clamp(0.0, 1.5) * (1.0 - BITES * lee) / (1.0 + self.worn.as_ref().map_or(0.0, |w| w.warm));
        let (burns, holds, cools) = Self::frame(self.build);
        // A body that lives on nothing any more goes slow and cold to last longer.
        let slow = if self.fat > 0.0 { 0.0 } else { SLOWS * ((self.wants[1] - LEAN) / (1.0 - LEAN)).clamp(0.0, 1.0) };
        let (cold, hungers) = (COOLS * chill * cools * (1.0 + slow), HUNGERS * burns * (1.0 + BURNS_MORE * chill) * (1.0 - slow));
        self.used += hungers * seconds;
        for (want, grows) in self.wants.iter_mut().zip([DRIES, hungers, cold - if heat > MILD { COOLS } else { 0.0 }]) {
            *want = (*want + grows * seconds).clamp(0.0, 1.0);
        }
        let food = &mut self.wants[1];
        let puts_on = (FATTENS * burns * (1.0 - *food / FED) * seconds).clamp(0.0, (PLUMP * holds - self.fat).max(0.0));
        let lives_on = (*food - LEAN).clamp(0.0, self.fat);
        *food += puts_on - lives_on;
        self.fat += puts_on - lives_on;
        let worst = self.wants.iter().copied().fold(0.0, f32::max);
        // A day and a half without water or warmth kills, and about eight without food, a big body a little
        // later than a small one; a day of plenty heals.
        let change = if self.wants[0].max(self.wants[2]) > 0.97 {
            -1.0 / 360.0
        } else if worst > 0.97 {
            -1.0 / 1900.0 * burns / holds
        } else if worst < 0.8 {
            1.0 / 240.0
        } else {
            0.0
        };
        self.strength = (self.strength + change * seconds).clamp(0.0, 1.0);
    }

    pub fn digest(&self, digest: &mut Digest) {
        digest.number(u64::from(self.id));
        digest.number(self.born as u64);
        digest.number(u64::from(self.swims));
        digest.number(u64::from(self.parent.map_or(0, |p| p + 1)));
        self.at
            .iter()
            .chain(&self.wants)
            .chain([&self.strength, &self.trust, &self.fat, &self.seeds, &self.build])
            .for_each(|x| digest.real(*x));
        self.reads.digest(digest);
        let (kind, cell, until, then) = match &self.goal {
            Goal::Think => (0, 0, 0, None),
            Goal::Walk { cell, tries, then } => (1, *cell, u64::from(*tries), Some(then)),
            Goal::Do { cell, until, then } => (2, *cell, *until, Some(then)),
            Goal::Flee { cell, until } => (3, *cell, *until, None),
            Goal::Trip { errand, since } => {
                let to = match errand {
                    Errand::Star { cell } => *cell as usize + 1,
                    Errand::Home => 0,
                };
                (7, to, *since, None)
            }
            Goal::Look { cell, plan } => (4, *cell, plan.doing as u64, None),
            Goal::Rite {
                at,
                moves,
                lack,
                began,
                until,
                faith,
                led,
                by,
                creed,
                back,
            } => {
                creed.digest(digest);
                at.iter().chain([faith]).for_each(|x| digest.real(*x));
                digest.number(super::rites::number(*moves, *lack) * 2 + u64::from(*led));
                digest.number(*began);
                digest.number(u64::from(*by));
                digest.number(matches!(**back, Goal::Think).into());
                (5, *lack as usize, *until, None)
            }
            Goal::Visit { cell, until } => (6, *cell, *until, None),
            Goal::Adrift { thing, since, lost } => {
                digest.number(crate::craft::looks(thing));
                (8, usize::from(*lost), *since, None)
            }
        };
        [kind, cell as u64, until].iter().for_each(|n| digest.number(*n));
        if let Some(then) = then {
            digest.number(then.doing() as u64);
            if let Busy::Try(plan) = then {
                digest.number(looks(&plan.thing));
            }
        }
        if let Some(worn) = &self.worn {
            digest.number(looks(&worn.thing));
            digest.real(worn.warm);
        }
        self.tongue.digest(digest);
        self.devout.digest(digest);
        digest.number(u64::from(self.carries));
        digest.number(self.left.map_or(0, |l| u64::from(l) + 1));
        self.beliefs.iter().for_each(|b| b.digest(digest));
        self.pays.iter().chain(&self.usual).for_each(|p| digest.real(*p));
        digest.real(self.spare);
        self.bonds.iter().for_each(|b| digest.real(b.1));
        digest.number(self.heard.as_ref().map_or(0, |h| u64::from(h.sound) + 1));
        digest.number(self.called.map_or(0, |s| u64::from(s) + 1));
        digest.number(self.with.map_or(0, |w| u64::from(w) + 1));
        if let Some((tried, thing)) = &self.last {
            digest.number(u64::from(tried.work));
            digest.number(looks(thing));
        }
    }
}
