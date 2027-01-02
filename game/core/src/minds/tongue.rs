//! What sounds mean to one person. It starts empty: no sound means anything until people have used it with each other.
//!
//! A sound is a number that the page spells as two syllables. For each sound somebody knows, there is one link to each
//! doing, from 0 to 1. Links grow when the sound and the doing are met together, and grow most when it helped.
//! Nothing here knows a dictionary, and nothing makes two tribes choose the same sounds.

use crate::{chance::Chance, digest::Digest};
use serde::{Deserialize, Serialize};

pub type Sound = u16;

/// A syllable is one of twelve starts and one of five vowels; a sound is two syllables.
const STARTS: [&str; 12] = ["b", "d", "g", "h", "k", "l", "m", "n", "r", "s", "t", "w"];
const VOWELS: [&str; 5] = ["a", "e", "i", "o", "u"];
const SYLLABLES: u16 = 60;
/// A sound has two halves, and this many sounds share the first.
pub const HALF: u16 = SYLLABLES;
pub const SOUNDS: u16 = SYLLABLES * SYLLABLES;
/// How many sounds somebody remembers. The weakest is forgotten first.
const REMEMBERS: usize = 32;
/// Links weaker than this are as good as none.
const FAINT: f32 = 0.05;

/// How a sound is written for the player.
pub fn spell(sound: Sound) -> String {
    let part = |s: u16| [STARTS[(s / 5) as usize % 12], VOWELS[(s % 5) as usize]].concat();
    [part(sound / SYLLABLES), part(sound % SYLLABLES)].concat()
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Word {
    pub sound: Sound,
    /// How strongly it is linked to each doing.
    pub links: Vec<f32>,
}

impl Word {
    /// The doing it is linked to most.
    pub fn most(&self) -> (usize, f32) {
        self.links.iter().copied().enumerate().fold((0, 0.0), |best, l| if l.1 > best.1 { l } else { best })
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tongue {
    pub words: Vec<Word>,
}

impl Tongue {
    /// The sound that means this doing most clearly to them, if any does. Nobody uses a sound that they would take for something else
    /// themselves, so words drift apart instead of piling up on one sound.
    pub fn word_for(&self, doing: usize) -> Option<(Sound, f32)> {
        let clear = self.words.iter().filter(|w| w.most().0 == doing).map(|w| (w.sound, w.links[doing])).filter(|w| w.1 > FAINT);
        clear.fold(None, |best: Option<(Sound, f32)>, w| if best.is_none_or(|b| w.1 > b.1) { Some(w) } else { best })
    }

    /// What to call out for this doing. Without a word for it they babble something, and may stick to it.
    pub fn say(&mut self, doing: usize, doings: usize, luck: &mut Chance) -> Sound {
        if let Some((sound, _)) = self.word_for(doing) {
            return sound;
        }
        let sound = luck.below(SOUNDS as usize) as Sound;
        self.link(sound, doing, doings, 0.2);
        sound
    }

    /// What they take a sound to mean, and how sure they are, 0 to 1. A sound with two meanings leaves them in doubt.
    pub fn understand(&self, sound: Sound) -> Option<(usize, f32)> {
        let word = self.words.iter().find(|w| w.sound == sound)?;
        let (doing, link) = word.most();
        let all: f32 = word.links.iter().sum();
        (link > FAINT).then(|| (doing, link * link / all))
    }

    /// The sound and the doing were met together. Other meanings of the sound and other sounds for the doing fade a little.
    pub fn link(&mut self, sound: Sound, doing: usize, doings: usize, much: f32) {
        if !self.words.iter().any(|w| w.sound == sound) {
            self.words.push(Word { sound, links: vec![0.0; doings] });
        }
        for w in &mut self.words {
            if w.sound == sound {
                for (d, l) in w.links.iter_mut().enumerate() {
                    *l = if d == doing { *l + (1.0 - *l) * much } else { *l * (1.0 - much * 0.5) };
                }
            } else {
                w.links[doing] *= 1.0 - much * 0.5;
            }
        }
        if self.words.len() > REMEMBERS {
            let weak = (0..self.words.len())
                .filter(|i| self.words[*i].sound != sound)
                .min_by(|a, b| self.words[*a].most().1.total_cmp(&self.words[*b].most().1));
            weak.map(|i| self.words.remove(i));
        }
    }

    /// They acted on the sound and it was not that.
    pub fn doubt(&mut self, sound: Sound, doing: usize) {
        if let Some(w) = self.words.iter_mut().find(|w| w.sound == sound) {
            w.links[doing] *= 0.8;
        }
    }

    pub fn digest(&self, digest: &mut Digest) {
        for w in &self.words {
            digest.number(u64::from(w.sound));
            w.links.iter().for_each(|l| digest.real(*l));
        }
    }
}
