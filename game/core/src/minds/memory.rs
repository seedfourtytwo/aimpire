//! Past tries that somebody goes over again and again. The rare ones that worked are dwelt on.

use super::brain::Brain;
use crate::{chance::Chance, digest::Digest};
use serde::{Deserialize, Serialize};

/// How often going over old tries turns to one that worked, if there is any.
const DWELL: f32 = 0.3;

/// A row of remembered tries of fixed length. When it is full, the oldest is forgotten.
#[derive(Clone, Serialize, Deserialize)]
struct Row {
    keep: usize,
    senses: Vec<f32>,
    truths: Vec<f32>,
    next: usize,
}

impl Row {
    fn new(keep: usize) -> Self {
        Self {
            keep,
            senses: vec![],
            truths: vec![],
            next: 0,
        }
    }
    fn add(&mut self, senses: &[f32], truth: f32) {
        if self.truths.len() < self.keep {
            self.senses.extend_from_slice(senses);
            self.truths.push(truth);
        } else {
            let at = self.next * senses.len();
            self.senses[at..at + senses.len()].copy_from_slice(senses);
            self.truths[self.next] = truth;
        }
        self.next = (self.next + 1) % self.keep;
    }
    fn any(&self, luck: &mut Chance) -> (&[f32], f32) {
        let i = luck.below(self.truths.len());
        let wide = self.senses.len() / self.truths.len();
        (&self.senses[i * wide..(i + 1) * wide], self.truths[i])
    }
    fn digest(&self, digest: &mut Digest) {
        digest.number(self.next as u64);
        for x in self.senses.iter().chain(&self.truths) {
            digest.real(*x);
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Memory {
    all: Row,
    wins: Row,
}

impl Memory {
    pub fn new(keep: usize) -> Self {
        Self {
            all: Row::new(keep),
            wins: Row::new(200.min(keep)),
        }
    }
    pub fn add(&mut self, senses: &[f32], truth: f32, win: bool) {
        self.all.add(senses, truth);
        if win {
            self.wins.add(senses, truth);
        }
    }
    /// Go over old tries once more.
    pub fn go_over(&self, times: usize, brain: &mut Brain, luck: &mut Chance) {
        for _ in 0..times {
            let row = if !self.wins.truths.is_empty() && luck.unit() < DWELL { &self.wins } else { &self.all };
            if row.truths.is_empty() {
                return;
            }
            let (senses, truth) = row.any(luck);
            brain.learn(senses, truth);
        }
    }
    pub fn digest(&self, digest: &mut Digest) {
        self.all.digest(digest);
        self.wins.digest(digest);
    }
}
