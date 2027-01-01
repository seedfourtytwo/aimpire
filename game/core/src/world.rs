//! The world: its land, its parts, and the list of everything the god ever did in it.

use crate::{
    beasts::Wild,
    deed::{Deed, Done},
    digest::Digest,
    fires::Burning,
    land::Land,
    marks::Wear,
    part::{Part, Shared},
    people::People,
    things::Things,
    weather::{Dials, Weather},
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct World {
    pub seed: u64,
    /// Steps since the world began.
    pub step: u64,
    pub land: Land,
    pub things: Things,
    pub people: People,
    /// Everything done so far, oldest first. With the seed, this is the whole history of the world.
    pub deeds: Vec<Done>,
}

/// The parts that keep nothing for themselves: what they work on is in the land.
type Nature = (Weather, Wild, Burning, Wear);

impl World {
    pub fn new(seed: u64) -> Self {
        let land = Land::wild(seed, Dials::default());
        let things = Things::new(seed, &land);
        let people = People::new(seed, &land);
        Self {
            seed,
            step: 0,
            land,
            things,
            people,
            deeds: vec![],
        }
    }

    /// The one list of parts. Order matters: earlier parts take their turn first.
    fn parts<'a>(&'a mut self, (weather, wild, fires, wear): &'a mut Nature) -> ([&'a mut dyn Part; 6], Shared<'a>) {
        (
            [weather, wild, fires, &mut self.things, wear, &mut self.people],
            Shared {
                step: self.step,
                land: &mut self.land,
            },
        )
    }

    /// A god does something, now. It is written down and takes effect before the next step.
    pub fn act(&mut self, deed: Deed) {
        let mut nature = (Weather, Wild, Burning, Wear);
        let (parts, mut shared) = self.parts(&mut nature);
        for part in parts {
            part.deed(&deed, &mut shared);
        }
        self.deeds.push(Done { step: self.step, deed });
    }

    /// Let one step of time pass.
    pub fn pass(&mut self) {
        let mut nature = (Weather, Wild, Burning, Wear);
        let (parts, mut shared) = self.parts(&mut nature);
        for part in parts {
            if shared.step % part.every() == 0 {
                part.turn(&mut shared);
            }
        }
        self.step += 1;
    }

    pub fn digest(&self) -> u64 {
        let mut digest = Digest::new();
        digest.number(self.seed);
        digest.number(self.step);
        self.land.digest(&mut digest);
        // Listed here as well as in `parts`, because reading must not need a changeable world.
        let parts: [&dyn Part; 2] = [&self.things, &self.people];
        parts.iter().for_each(|p| p.digest(&mut digest));
        digest.end()
    }
}

/// Plays a history again from the very beginning.
pub struct Replay {
    pub world: World,
    deeds: std::vec::IntoIter<Done>,
    next: Option<Done>,
    pub until: u64,
}

impl Replay {
    pub fn new(seed: u64, deeds: Vec<Done>, until: u64) -> Self {
        let mut deeds = deeds.into_iter();
        let next = deeds.next();
        Self {
            world: World::new(seed),
            deeds,
            next,
            until,
        }
    }

    /// One step. Returns false once the end is reached.
    pub fn pass(&mut self) -> bool {
        while let Some(done) = self.next.take_if(|d| d.step <= self.world.step) {
            self.world.act(done.deed);
            self.next = self.deeds.next();
        }
        if self.world.step >= self.until {
            return false;
        }
        self.world.pass();
        true
    }
}
