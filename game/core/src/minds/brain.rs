//! For each doing one small network: a row of senses in, eight cells in the middle, one guess out.
//! They start with random weights and know nothing. One large network for all doings learned more slowly: what is true of rafts is not true
//! of cloaks, and every lesson about one unsettled the other.

use crate::{chance::Chance, digest::Digest, maths};
use serde::{Deserialize, Serialize};

pub const CELLS: usize = 8;
/// How far one lesson moves the weights.
const PACE: f32 = 0.02;

#[derive(Clone, Serialize, Deserialize)]
pub struct Brain(Vec<Part>);

impl Brain {
    pub fn new(doings: usize, senses: usize, luck: &mut Chance) -> Self {
        Self((0..doings).map(|_| Part::new(senses, luck)).collect())
    }
    pub fn guess(&self, doing: usize, senses: &[f32]) -> f32 {
        self.0[doing].think(senses).1
    }
    /// What they expect, and how far off that may be.
    pub fn weigh(&self, doing: usize, senses: &[f32]) -> (f32, f32) {
        let part = &self.0[doing];
        let (cells, guess) = part.think(senses);
        (guess, part.doubt(&cells))
    }
    /// Learn that these senses should have led to `truth`. Returns how surprising that was.
    pub fn learn(&mut self, doing: usize, senses: &[f32], truth: f32) -> f32 {
        self.0[doing].learn(senses, truth)
    }
    pub fn digest(&self, digest: &mut Digest) {
        self.0.iter().for_each(|p| p.digest(digest));
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct Part {
    /// The weights of one sense lie next to each other, so the processor handles many cells at once.
    from_senses: Vec<[f32; CELLS]>,
    rest: [f32; CELLS],
    to_guess: [f32; CELLS],
    base: f32,
    /// From the same cells: how far off the guess may be.
    to_doubt: [f32; CELLS],
    doubts: f32,
}

impl Part {
    fn new(senses: usize, luck: &mut Chance) -> Self {
        let size = 1.0 / maths::sqrt(senses as f32);
        Self {
            from_senses: (0..senses).map(|_| std::array::from_fn(|_| luck.between(-size, size))).collect(),
            rest: [0.0; CELLS],
            to_guess: [0.0; CELLS],
            base: 0.0,
            to_doubt: [0.0; CELLS],
            doubts: 0.5,
        }
    }

    fn think(&self, senses: &[f32]) -> ([f32; CELLS], f32) {
        let mut cells = self.rest;
        for (sense, weights) in senses.iter().zip(&self.from_senses) {
            if *sense != 0.0 {
                for (cell, weight) in cells.iter_mut().zip(weights) {
                    *cell += weight * sense;
                }
            }
        }
        let mut guess = self.base;
        for (cell, weight) in cells.iter_mut().zip(&self.to_guess) {
            *cell = maths::tanh(*cell);
            guess += *cell * weight;
        }
        (cells, guess)
    }

    fn doubt(&self, cells: &[f32; CELLS]) -> f32 {
        (self.doubts + cells.iter().zip(&self.to_doubt).map(|(c, w)| c * w).sum::<f32>()).max(0.0)
    }

    fn learn(&mut self, senses: &[f32], truth: f32) -> f32 {
        let (cells, guess) = self.think(senses);
        let wrong = truth - guess;
        let off = PACE * (wrong.abs() - self.doubt(&cells));
        self.doubts += off;
        self.to_doubt.iter_mut().zip(&cells).for_each(|(w, c)| *w += off * c);
        let mut push = [0.0; CELLS];
        for j in 0..CELLS {
            push[j] = PACE * wrong * self.to_guess[j] * (1.0 - cells[j] * cells[j]);
            self.to_guess[j] += PACE * wrong * cells[j];
            self.rest[j] += push[j];
        }
        for (sense, weights) in senses.iter().zip(&mut self.from_senses) {
            if *sense != 0.0 {
                for (weight, push) in weights.iter_mut().zip(&push) {
                    *weight += push * sense;
                }
            }
        }
        self.base += PACE * wrong;
        wrong.abs()
    }

    fn digest(&self, digest: &mut Digest) {
        for x in self
            .from_senses
            .iter()
            .flatten()
            .chain(&self.rest)
            .chain(&self.to_guess)
            .chain(&self.to_doubt)
            .chain([&self.base, &self.doubts])
        {
            digest.real(*x);
        }
    }
}
