//! Past tries that somebody goes over again and again.
//!
//! Every try counts the same. Dwelling on old successes was tried and did not help: what was once a win soon is not.

use super::brain::Brain;
use crate::{chance::Chance, digest::Digest};
use serde::{Deserialize, Serialize};

/// How many tries come to mind when somebody starts to tell.
const COME_TO_MIND: usize = 3;

/// Who lived through a try, and on which step. Stories keep that, however many have told them since.
pub type Lived = (u32, u64);

/// Remembered tries, all of the same length. When there is no more room, the oldest is forgotten.
#[derive(Clone, Serialize, Deserialize)]
pub struct Memory {
    keep: usize,
    doings: Vec<u8>,
    senses: Vec<f32>,
    truths: Vec<f32>,
    lived: Vec<Lived>,
    next: usize,
}

impl Memory {
    pub fn new(keep: usize) -> Self {
        Self {
            keep,
            doings: vec![],
            senses: vec![],
            truths: vec![],
            lived: vec![],
            next: 0,
        }
    }

    pub fn add(&mut self, doing: usize, senses: &[f32], truth: f32, lived: Lived) {
        if self.truths.len() < self.keep {
            self.senses.extend_from_slice(senses);
            self.truths.push(truth);
            self.lived.push(lived);
            self.doings.push(doing as u8);
        } else {
            let at = self.next * senses.len();
            self.senses[at..at + senses.len()].copy_from_slice(senses);
            self.truths[self.next] = truth;
            self.lived[self.next] = lived;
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

    /// What they would tell: of a few tries that come to mind, the one that turned out most out of the ordinary.
    pub fn story(&self, luck: &mut Chance) -> Option<(usize, &[f32], f32, Lived)> {
        if self.truths.is_empty() {
            return None;
        }
        let i = (0..COME_TO_MIND)
            .map(|_| luck.below(self.truths.len()))
            .max_by(|a, b| self.truths[*a].abs().total_cmp(&self.truths[*b].abs()))?;
        let wide = self.senses.len() / self.truths.len();
        Some((self.doings[i] as usize, &self.senses[i * wide..(i + 1) * wide], self.truths[i], self.lived[i]))
    }

    /// Who lived through each try they remember, and when.
    pub fn lived(&self) -> &[Lived] {
        &self.lived
    }

    pub fn digest(&self, digest: &mut Digest) {
        digest.number(self.next as u64);
        self.lived.iter().for_each(|l| digest.number(u64::from(l.0) << 40 | l.1));
        for x in self.senses.iter().chain(&self.truths) {
            digest.real(*x);
        }
    }
}
