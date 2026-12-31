//! Loose things that fall, roll, pile up and can be held. Stones for now.
//! Whole things are moved by Rapier; bending and breaking of things made of cells is in `knock`.

use crate::{
    chance::Chance,
    deed::Deed,
    digest::Digest,
    land::{Land, GAP, SIDE},
    maths,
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
}

#[derive(Serialize, Deserialize)]
struct Hand {
    thing: u32,
    to: [f32; 3],
}

#[derive(Serialize, Deserialize)]
pub struct Things {
    chance: Chance,
    physics: PhysicsWorld,
    pub all: Vec<Thing>,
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
        let body = RigidBodyBuilder::dynamic().translation(Vector::new(x, y, z)).rotation(turned).angular_damping(0.4).ccd_enabled(true);
        let (body, _) = self.physics.insert(body, shape.density(2600.0).friction(0.8).restitution(0.08));
        self.all.push(Thing {
            body,
            corners: corners.iter().flat_map(|p| [p.x, p.y, p.z]).collect(),
            shade,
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

    pub fn held(&self) -> Option<u32> {
        self.hand.as_ref().map(|h| h.thing)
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
                if let Some(t) = self.all.get(*thing as usize) {
                    let at = self.physics.bodies[t.body].translation();
                    self.hand = Some(Hand {
                        thing: *thing,
                        to: [at.x, at.y, at.z],
                    });
                }
            }
            Deed::Carry { to } => {
                if let Some(hand) = &mut self.hand {
                    hand.to = place(to, 0.3);
                }
            }
            Deed::Drop => self.hand = None,
            Deed::Stone { at } => {
                let [x, y, z] = place(at, 1.2);
                let size = self.chance.between(0.6, 1.5);
                self.stone(x, y, z, size);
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
        if let Some(hand) = &self.hand {
            let body = &mut self.physics.bodies[self.all[hand.thing as usize].body];
            let mut speed = (Vector::new(hand.to[0], hand.to[1], hand.to[2]) - body.translation()) * PULL;
            let fast = speed.length();
            if fast > FASTEST {
                speed *= FASTEST / fast;
            }
            body.set_linvel(speed, true);
            body.set_angvel(body.angvel() * 0.94, true);
        }
        self.physics.step();
        // A big stone in flight or rolling fast kills what it hits.
        for t in &self.all {
            let body = &self.physics.bodies[t.body];
            let at = body.translation();
            if body.linvel().length_squared() > 16.0 && at.y - shared.land.height(at.x, at.z) < 1.8 {
                shared.land.beasts.strike(at.x, at.z, 1.1);
            }
        }
    }

    fn digest(&self, digest: &mut Digest) {
        for i in 0..self.all.len() {
            let b = self.body(i);
            let (p, r, v, w) = (b.translation(), b.rotation(), b.linvel(), b.angvel());
            [p.x, p.y, p.z, r.x, r.y, r.z, r.w, v.x, v.y, v.z, w.x, w.y, w.z].iter().for_each(|x| digest.real(*x));
        }
        digest.number(self.held().map_or(u64::MAX, u64::from));
        self.hand.iter().flat_map(|h| h.to).for_each(|x| digest.real(x));
        digest.number(self.chance.clone().draw());
    }
}
