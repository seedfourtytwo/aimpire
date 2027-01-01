//! What went through somebody's head when they last thought of a change. Nothing steers by it: it is there to be looked at, so it is neither
//! saved nor part of the world's fingerprint.

use super::choose::Ideas;

/// How many of the changes they imagined are kept.
const KEPT: usize = 5;
/// Brains guess in halves of what a thing gives.
pub const UNIT: f32 = 2.0;

/// One change they imagined.
#[derive(Clone)]
pub struct Glimpse<T> {
    pub thing: T,
    pub senses: Vec<f32>,
    /// How much better than their best they hoped it would be, before they tried.
    pub hope: f32,
    /// What the thing it was changed from gave.
    pub had: f32,
    /// The god sent it in a dream.
    pub dreamt: bool,
}

/// One try: what they hoped and what came.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lesson {
    pub doing: usize,
    pub hope: f32,
    pub came: f32,
}

/// How many lessons are kept for looking back.
const LESSONS: usize = 60;

/// All that is kept of one head.
#[derive(Clone)]
pub struct Head<T> {
    /// What they are trying now, or tried last.
    pub thought: Option<Thought<T>>,
    /// Newest last.
    pub lessons: Vec<Lesson>,
    /// How many thoughts they had since the land was opened, to notice a new one.
    pub count: u32,
}

impl<T> Default for Head<T> {
    fn default() -> Self {
        Self {
            thought: None,
            lessons: vec![],
            count: 0,
        }
    }
}

impl<T> Head<T> {
    pub fn thinks(&mut self, thought: Thought<T>) {
        self.thought = Some(thought);
        self.count += 1;
    }

    /// A change they had weighed turned out this much better than the thing it was changed from, or they could not tell. Nothing is noted if they have thought of something else since.
    pub fn learns(&mut self, doing: usize, senses: &[f32], gained: Option<f32>) {
        let Some(t) = self.thought.as_mut().filter(|t| t.doing == doing && t.ideas[0].senses == senses) else {
            return;
        };
        t.lost = gained.is_none();
        let Some(gained) = gained else { return };
        let came = t.ideas[0].had + gained - t.had;
        t.came = Some(came);
        if self.lessons.len() == LESSONS {
            self.lessons.remove(0);
        }
        self.lessons.push(Lesson { doing, hope: t.ideas[0].hope, came });
    }
}

#[derive(Clone)]
pub struct Thought<T> {
    pub doing: usize,
    /// The thing they wanted to change. None if they started from nothing.
    pub from: Option<T>,
    /// The one they tried comes first, then the others, best first. The last is the one they thought worst of.
    pub ideas: Vec<Glimpse<T>>,
    /// How many they imagined that were possible at all.
    pub many: usize,
    /// They just did something, without weighing it.
    pub blind: bool,
    /// The best they had, when they thought this.
    pub had: f32,
    /// How much better than that it turned out, once they know.
    pub came: Option<f32>,
    /// They tried it where there was nothing to get, and could not tell.
    pub lost: bool,
}

impl<T: Clone> Thought<T> {
    /// `at` is the one they picked.
    pub fn new(doing: usize, from: Option<T>, ideas: &Ideas<T>, at: usize, had: f32) -> Self {
        let blind = ideas.1;
        let mut others: Vec<usize> = (0..ideas.0.len()).filter(|i| ideas.0[*i].good && !blind).collect();
        let many = others.len().max(1);
        others.retain(|i| *i != at && ideas.0[*i].looks != ideas.0[at].looks);
        // A dream is always worth showing.
        others.sort_by(|a, b| ideas.0[*b].dreamt.cmp(&ideas.0[*a].dreamt).then(ideas.0[*b].hope.total_cmp(&ideas.0[*a].hope)));
        let mut seen = vec![];
        others.retain(|i| {
            !seen.contains(&ideas.0[*i].looks) && {
                seen.push(ideas.0[*i].looks);
                true
            }
        });
        if others.len() > KEPT - 1 {
            others.drain(KEPT - 2..others.len() - 1);
        }
        let glimpse = |i: &usize| {
            let idea = &ideas.0[*i];
            Glimpse {
                thing: idea.thing.clone(),
                senses: idea.senses.clone(),
                hope: idea.hope,
                had: idea.had,
                dreamt: idea.dreamt,
            }
        };
        Self {
            doing,
            from,
            ideas: std::iter::once(&at).chain(&others).map(glimpse).collect(),
            many,
            blind,
            had,
            came: None,
            lost: false,
        }
    }
}
