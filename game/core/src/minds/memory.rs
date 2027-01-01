//! Past tries that somebody goes over again and again.
//!
//! Every try counts the same. Dwelling on old successes was tried and did not help: what was once a win soon is not.

use super::brain::Brain;
use crate::{chance::Chance, digest::Digest};
use serde::{Deserialize, Serialize};

/// Remembered tries, all of the same length. When there is no more room, the oldest is forgotten.
#[derive(Clone, Serialize, Deserialize)]
pub struct Memory {
    keep: usize,
    doings: Vec<u8>,
    senses: Vec<f32>,
    truths: Vec<f32>,
    next: usize,
}

impl Memory {
    pub fn new(keep: usize) -> Self {
        Self {
            keep,
            doings: vec![],
            senses: vec![],
            truths: vec![],
            next: 0,
        }
    }

    pub fn add(&mut self, doing: usize, senses: &[f32], truth: f32) {
        if self.truths.len() < self.keep {
            self.senses.extend_from_slice(senses);
            self.truths.push(truth);
            self.doings.push(doing as u8);
        } else {
            let at = self.next * senses.len();
            self.senses[at..at + senses.len()].copy_from_slice(senses);
            self.truths[self.next] = truth;
            self.doings[self.next] = doing as u8;
        }
        self.next = (self.next + 1) % self.keep;
    }

    /// Go over old tries once more.
    pub fn go_over(&self, times: usize, brain: &mut Brain, luck: &mut Chance) {
        if self.truths.is_empty() {
            return;
        }
        let wide = self.senses.len() / self.truths.len();
        for _ in 0..times {
            let i = luck.below(self.truths.len());
            brain.learn(self.doings[i] as usize, &self.senses[i * wide..(i + 1) * wide], self.truths[i]);
        }
    }

    pub fn digest(&self, digest: &mut Digest) {
        digest.number(self.next as u64);
        for x in self.senses.iter().chain(&self.truths) {
            digest.real(*x);
        }
    }
}
