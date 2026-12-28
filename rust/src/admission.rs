//! Which performances reach her at all (`src/motion/performanceLifecycle.ts`): not one of a turn
//! gone by, one of a line cut off, or one she was already given.

use std::collections::VecDeque;

/// Why one does not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Refused {
    Stale,
    Cancelled,
    Duplicate,
}

/// A performance as it comes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Arriving<'a> {
    /// Which turn it is of; none belongs to whichever is live.
    pub generation: Option<u32>,
    /// Where it is from: a reply, something she says unasked, a preview.
    pub source: &'a str,
    /// The line it is for.
    pub message: Option<&'a str>,
    /// The run it is of, when it is for no line.
    pub run: Option<&'a str>,
    /// Its own name, if its sender gave it one.
    pub intent: Option<&'a str>,
    /// All it asks for, as text.
    pub content: &'a str,
    /// Whether the same thing asked again for its line is the same performance: a reply's, or
    /// something she says unasked.
    pub once: bool,
}

/// How many performances, and lines cut off, she remembers.
const REMEMBERED: usize = 128;
const CANCELLED: usize = 32;

/// How one is known again: by its name or by what it asks, within its turn, source and line.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Key {
    generation: u32,
    source: String,
    of: String,
    named: bool,
    what: String,
}

#[derive(Debug, Clone, Default)]
pub struct Admission {
    live: u32,
    /// The line she last performed for, and that performance.
    active: Option<(Option<String>, Key)>,
    given: VecDeque<Vec<Key>>,
    cancelled: VecDeque<String>,
}

impl Admission {
    /// The turn that is live now.
    pub fn turn(&mut self, generation: u32) {
        self.live = generation;
    }

    /// Whether she is to perform `it`. If she then does, say so with [`Self::performed`].
    pub fn admits(&self, it: &Arriving) -> Result<(), Refused> {
        if it.generation.is_some_and(|of| of > 0 && of != self.live) {
            return Err(Refused::Stale);
        }
        if it
            .message
            .is_some_and(|line| !line.is_empty() && self.cancelled.iter().any(|gone| gone == line))
        {
            return Err(Refused::Cancelled);
        }
        let known = keys(it);
        let active = self.active.as_ref().map(|(_, key)| key);
        let given = |key: &Key| self.given.iter().flatten().any(|other| other == key);
        if active == known.first() || kept(it, &known).iter().any(given) {
            return Err(Refused::Duplicate);
        }
        Ok(())
    }

    /// She performs `it`.
    pub fn performed(&mut self, it: &Arriving) {
        let known = keys(it);
        let kept = kept(it, &known).to_vec();
        if !kept.is_empty() {
            self.given.push_back(kept);
            if self.given.len() > REMEMBERED {
                self.given.pop_front();
            }
        }
        self.active = known.into_iter().next().map(|key| (it.message.map(str::to_owned), key));
    }

    /// The line `message` was cut off. True when she was performing for it: she then stops.
    pub fn cancel(&mut self, message: &str) -> bool {
        if !self.cancelled.iter().any(|gone| gone == message) {
            self.cancelled.push_back(message.to_owned());
            if self.cancelled.len() > CANCELLED {
                self.cancelled.pop_front();
            }
        }
        let hers = |(line, _): &(Option<String>, Key)| line.as_deref() == Some(message);
        self.active.take_if(|active| hers(active)).is_some()
    }
}

/// How it is known, best first: by its name if it has one, and by what it asks.
fn keys(it: &Arriving) -> Vec<Key> {
    let key = |named, what: &str| Key {
        generation: it.generation.unwrap_or(0),
        source: it.source.to_owned(),
        of: it.message.or(it.run).unwrap_or_default().to_owned(),
        named,
        what: what.to_owned(),
    };
    let named = it.intent.filter(|name| !name.is_empty()).map(|name| key(true, name));
    named.into_iter().chain([key(false, it.content)]).collect()
}

/// Those of them she remembers: what it asks only for a line of hers.
fn kept<'k>(it: &Arriving, known: &'k [Key]) -> &'k [Key] {
    let by_content = it.once && it.message.is_some_and(|line| !line.is_empty());
    let count = if by_content { known.len() } else { known.len() - 1 };
    &known[..count]
}
