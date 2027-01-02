//! Loose things that fall, roll, pile up and can be held. Stones for now.
//! Whole things are moved by Rapier; bending and breaking of things made of cells is in `knock`.

use crate::{
    chance::Chance,
    deed::Deed,
    digest::Digest,
    land::{Land, GAP, SIDE},
    maths,
    meet::{Being, Blow},
    part::{Part, Shared},
    weather::DAY_STEPS,
    STEPS_PER_SECOND,
};
use rapier3d::{parry::utils::Array2, prelude::*};
use serde::{Deserialize, Serialize};

/// The most things that may exist at once. About 1,000 awake at once is the limit of a good computer.
pub const MOST: usize = 300;
/// How hard the hand pulls towards where it wants to be: the share of the way covered in a second, and a top speed in m/s.
const PULL: f32 = 12.0;
const FASTEST: f32 = 22.0;

#[derive(Serialize, Deserialize)]
pub struct Thing {
    pub body: RigidBodyHandle,
    /// Corners in metres around the middle, three numbers each. The look builds its shape from these.
    pub corners: Vec<f32>,
    /// 0 to 1, so the look can tell stones apart. It has no effect on anything.
    pub shade: f32,
    /// Metres from the middle to the farthest corner.
    pub wide: f32,
    /// The step at which the god last let go of it or made it. What it hits soon after is the god's doing.
    pub let_go: Option<u64>,
}

#[derive(Serialize, Deserialize)]
struct Hand {
    what: Being,
    /// Where it pulls to. Empty until the hand moves.
    to: Option<[f32; 3]>,
}

#[derive(Serialize, Deserialize)]
pub struct Things {
    chance: Chance,
    pub(crate) physics: PhysicsWorld,
    pub all: Vec<Thing>,
    /// The bodies of people and animals who are off their feet, see `flight.rs`.
    pub(crate) flying: Vec<(Being, RigidBodyHandle)>,
    hand: Option<Hand>,
    ground: ColliderHandle,
    /// The shape of the land that `ground` was built from.
    shaped: u32,
}

impl Things {
    pub fn new(seed: u64, land: &Land) -> Self {
        let mut physics = PhysicsWorld::new();
        physics.integration_parameters.dt = 1.0 / STEPS_PER_SECOND as f32;
        let across = (SIDE - 1) as f32 * GAP;
        let (_, ground) = physics.insert(RigidBodyBuilder::fixed(), ColliderBuilder::new(ground(land)).friction(0.9));
        // Nothing leaves the land: an unseen wall stands along each side, far higher than a stone can be thrown.
        let edge = across / 2.0 + 1.0;
        for (x, z, wide, deep) in [(edge, 0.0, 1.0, edge + 1.0), (-edge, 0.0, 1.0, edge + 1.0), (0.0, edge, edge + 1.0, 1.0), (0.0, -edge, edge + 1.0, 1.0)] {
            physics.insert(RigidBodyBuilder::fixed().translation(Vector::new(x, 0.0, z)), ColliderBuilder::cuboid(wide, 200.0, deep));
        }
        let mut things = Self {
            chance: Chance::new(seed, "things", 0),
            physics,
            all: vec![],
            flying: vec![],
            hand: None,
            ground,
            shaped: land.shaped,
        };
        for _ in 0..16 {
            let (x, z) = (things.chance.between(-11.0, 11.0), things.chance.between(-11.0, 11.0));
            let size = things.chance.between(0.6, 1.5);
            things.stone(x, land.height(x, z) + size, z, size);
        }
        things
    }

    /// A lump of rock about `size` metres from middle to edge: chance points on a ball, pushed in and out.
    fn stone(&mut self, x: f32, y: f32, z: f32, size: f32) {
        if self.all.len() >= MOST {
            return;
        }
        let c = &mut self.chance;
        let (wide, flat) = (c.between(0.8, 1.15), c.between(0.6, 0.95));
        let corners: Vec<Vector> = (0..18)
            .map(|i| {
                // An even spiral over the ball, so no stone comes out as a sliver.
                let up = 1.0 - (i as f32 + 0.5) / 9.0;
                let round = maths::sqrt(1.0 - up * up);
                let turn = i as f32 * 2.399_963;
                let r = size * c.between(0.78, 1.08);
                Vector::new(maths::cos(turn) * round * r * wide, up * r * flat, maths::sin(turn) * round * r)
            })
            .collect();
        let shade = c.unit();
        let turned = Vector::new(c.between(-1.0, 1.0), c.between(-1.0, 1.0), c.between(-1.0, 1.0));
        let Some(shape) = ColliderBuilder::convex_hull(&corners) else { return };
        let body = RigidBodyBuilder::dynamic().translation(Vector::new(x, y, z)).rotation(turned).angular_damping(1.5).ccd_enabled(true);
        let (body, _) = self.physics.insert(body, shape.density(2600.0).friction(0.8).restitution(0.08));
        self.all.push(Thing {
            body,
            corners: corners.iter().flat_map(|p| [p.x, p.y, p.z]).collect(),
            shade,
            wide: corners.iter().map(|p| p.length()).fold(0.0, f32::max),
            let_go: None,
        });
    }

    /// Wake things up and add to their speed.
    fn each(&mut self, push: impl Fn(usize) -> Vector) {
        for (i, t) in self.all.iter().enumerate() {
            let body = &mut self.physics.bodies[t.body];
            body.set_linvel(body.linvel() + push(i), true);
        }
    }

    pub fn body(&self, thing: usize) -> &RigidBody {
        &self.physics.bodies[self.all[thing].body]
    }

    pub fn held(&self) -> Option<Being> {
        self.hand.as_ref().map(|h| h.what)
    }
}

/// For so long the stones of a new land roll into place.
const SETTLES: u64 = 10 * STEPS_PER_SECOND;

impl Things {
    /// The hand closes around something, and lets go of what it had.
    fn grip(&mut self, what: Being, shared: &mut Shared) {
        self.let_go(shared);
        self.hand = Some(Hand { what, to: None });
    }

    fn let_go(&mut self, shared: &mut Shared) {
        match self.hand.take().map(|h| h.what) {
            Some(Being::Stone(i)) => self.all[i as usize].let_go = Some(shared.step),
            Some(being) => shared.land.meet.flung.iter_mut().filter(|f| f.who == being).for_each(|f| f.held = false),
            None => {}
        }
    }

    /// Whatever hangs from the hand is pulled towards it.
    fn pull(&mut self, body: RigidBodyHandle) {
        let body = &mut self.physics.bodies[body];
        let Some([x, y, z]) = self.hand.as_ref().and_then(|h| h.to) else { return };
        let mut speed = (Vector::new(x, y, z) - body.translation()) * PULL;
        let fast = speed.length();
        if fast > FASTEST {
            speed *= FASTEST / fast;
        }
        body.set_linvel(speed, true);
        body.set_angvel(body.angvel() * 0.94, true);
    }

    /// A stone in flight, or one that rolls fast, hurts whom it hits.
    fn crush(&mut self, shared: &mut Shared) {
        let land = &mut *shared.land;
        for (i, t) in self.all.iter().enumerate() {
            let body = &self.physics.bodies[t.body];
            let (at, v) = (body.translation(), body.linvel());
            let fast = v.length();
            if fast < 4.0 || at.y - land.height(at.x, at.z) > t.wide + 1.2 {
                continue;
            }
            // On a new land the stones still roll into place. Nobody should die of that before anything has happened.
            let held = self.held() == Some(Being::Stone(i as u32));
            if shared.step < SETTLES && !held && t.let_go.is_none() {
                continue;
            }
            land.beasts.strike(at.x, at.z, t.wide + 0.2);
            land.meet.blows.push(Blow {
                at: [at.x, at.z],
                wide: t.wide + 0.25,
                // A big one reaches them sooner, so slower, yet has far more weight behind it.
                force: (fast * t.wide.max(1.0) - 2.5) / 4.0,
                speed: [v.x, v.y, v.z],
                god: held || t.let_go.is_some_and(|s| shared.step < s + 15 * STEPS_PER_SECOND),
            });
        }
        for c in &mut land.meet.carved {
            if let Some(t) = self.all.get(c.stone as usize) {
                let at = self.physics.bodies[t.body].translation();
                c.at = [at.x, at.z];
                // A carved stone is meant to stay: once it lies, it sinks in a little.
                if self.physics.bodies[t.body].linvel().length_squared() < 4.0 {
                    self.physics.bodies[t.body].set_angular_damping(40.0);
                }
            }
        }
    }
}

/// Rapier's rows run along z and its columns along x, which is how `Land` counts too.
fn ground(land: &Land) -> SharedShape {
    let across = (SIDE - 1) as f32 * GAP;
    SharedShape::heightfield(Array2::from_fn(SIDE, SIDE, |z, x| land.heights[z * SIDE + x]), Vector::new(across, 1.0, across))
}

const METRE: f32 = 1000.0;

impl Part for Things {
    fn deed(&mut self, deed: &Deed, shared: &mut Shared) {
        // A message may come from anywhere, so nothing in it is trusted to be on the land.
        let place = |at: &[i32; 3], low: f32| {
            let edge = Land::reach() - 1.5;
            let (x, z) = ((at[0] as f32 / METRE).clamp(-edge, edge), (at[2] as f32 / METRE).clamp(-edge, edge));
            [x, (at[1] as f32 / METRE).clamp(shared.land.height(x, z) + low, 30.0), z]
        };
        match deed {
            Deed::Lift { thing } => {
                if (*thing as usize) < self.all.len() {
                    self.grip(Being::Stone(*thing), shared);
                }
            }
            Deed::Carry { to } => {
                if let Some(hand) = &mut self.hand {
                    hand.to = Some(place(to, 0.3));
                }
            }
            Deed::HoldPerson { who } => self.grip(Being::Person(*who), shared),
            Deed::HoldBeast { id } => {
                self.grip(Being::Beast(*id), shared);
                Self::hold_beast(shared.land, *id);
            }
            Deed::Drop => self.let_go(shared),
            Deed::Stone { at } => {
                let [x, y, z] = place(at, 1.2);
                let size = self.chance.between(0.6, 1.5);
                let had = self.all.len();
                self.stone(x, y, z, size);
                self.all[had..].iter_mut().for_each(|t| t.let_go = Some(shared.step));
            }
            // Everything else is for other parts.
            _ => {}
        }
    }

    fn turn(&mut self, shared: &mut Shared) {
        if self.shaped != shared.land.shaped {
            self.shaped = shared.land.shaped;
            self.physics.colliders[self.ground].set_shape(ground(shared.land));
            self.each(|_| Vector::ZERO);
        }
        // An earthquake throws what lies about, once, on the day it comes.
        let shake = shared.land.island.below.shake;
        if shake > 0.0 && shared.step.is_multiple_of(DAY_STEPS) {
            let c = &mut self.chance;
            let throws: Vec<Vector> = self
                .all
                .iter()
                .map(|_| Vector::new(c.between(-1.0, 1.0), c.between(0.5, 1.5), c.between(-1.0, 1.0)) * shake * 2.0)
                .collect();
            self.each(|i| throws[i]);
        }
        self.embody(&shared.land.meet);
        let held = self.hand.as_ref().and_then(|h| match h.what {
            Being::Stone(i) => self.all.get(i as usize).map(|t| t.body),
            being => self.flying.iter().find(|f| f.0 == being).map(|f| f.1),
        });
        match held {
            // Whoever it was died, or never was.
            None => self.hand = None,
            Some(body) => self.pull(body),
        }
        self.buoy(shared.land);
        let before = self.speeds();
        self.physics.step();
        self.land_them(&before, shared.land);
        self.crush(shared);
    }

    fn digest(&self, digest: &mut Digest) {
        for i in 0..self.all.len() {
            let b = self.body(i);
            let (p, r, v, w) = (b.translation(), b.rotation(), b.linvel(), b.angvel());
            [p.x, p.y, p.z, r.x, r.y, r.z, r.w, v.x, v.y, v.z, w.x, w.y, w.z].iter().for_each(|x| digest.real(*x));
        }
        digest.number(match self.held() {
            None => u64::MAX,
            Some(Being::Stone(i)) => u64::from(i),
            Some(Being::Person(i)) => 1 << 32 | u64::from(i),
            Some(Being::Beast(i)) => 2 << 32 | u64::from(i),
        });
        self.hand.iter().filter_map(|h| h.to).flatten().for_each(|x| digest.real(x));
        digest.number(self.chance.clone().draw());
    }
}
