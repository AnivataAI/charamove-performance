//! Her mouth along a line whose text is known, with no sound to lay it on (`src/anime25drig/speechMotion.ts`): its
//! row of shapes at a pace that drifts, how far she is in a phrase, and her brow and head on a stressed vowel.
//!
//! The web's two stand-ins are not here: a mouth for a line with no text, and one while the text's shapes are still
//! being worked out.

use crate::Viseme;
use crate::chance::{Chance, within};
use crate::ease::{mix, moment, smootherstep};
use crate::jaw::{Mouth, articulation};
use crate::speaking::pulse;
use crate::timing::{MINOR_PAUSE_SECONDS, is_major_pause, pause_activity};
use crate::visemes::Cue;

/// A stressed vowel lifts her brow and lets it settle over this long, in seconds.
const STRESS: (f64, f64) = (0.11, 0.18);
/// The nearest two of them are, in seconds.
const STRESSES_APART: f64 = 0.48;

/// Where the line has her.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Said {
    pub mouth: Mouth,
    /// How far she is in a phrase.
    pub phrase: f64,
    /// Her brow and head on a stressed vowel.
    pub brow: f64,
    pub head: f64,
}

/// A shape as it is held, in seconds from the line's start.
#[derive(Debug, Clone, Copy)]
struct Held {
    cue: Cue,
    at: f64,
    seconds: f64,
    /// Where its phrase began.
    phrase: f64,
    /// Her brow and head go with it.
    stressed: bool,
}

/// A line being said.
#[derive(Debug, Clone)]
pub struct Line {
    held: Vec<Held>,
    seconds: f64,
    /// On her clock; none until it is first seen.
    started: Option<f64>,
    /// The shape she was in when last asked of a pause.
    asked: usize,
}

impl Line {
    /// The line whose shapes are `cues`, begun when it is first sampled.
    pub fn new(cues: &[Cue], chance: Chance) -> Line {
        let mut held: Vec<Held> = Vec::with_capacity(cues.len());
        let (mut at, mut phrase, mut next_stress) = (0.0, 0.0, 0.0);
        let mut pace = Pace::default();
        for (i, cue) in cues.iter().enumerate() {
            let scale = pace.next(cue, cues.get(i + 1), chance);
            let seconds = (cue.duration * scale.clamp(0.78, 1.32)).max(0.025);
            let stressed = cue.emphasis && at >= next_stress;
            if stressed {
                next_stress = at + STRESSES_APART;
            }
            held.push(Held {
                cue: *cue,
                at,
                seconds,
                phrase,
                stressed,
            });
            at += seconds;
            if stops(cue) {
                (phrase, next_stress) = (at, at);
            }
        }
        Line {
            held,
            seconds: at,
            started: None,
            asked: 0,
        }
    }

    /// Her voice is `offset` UTF-16 units into the text at `now`: she goes on from there.
    pub fn reached(&mut self, offset: usize, now: f64) {
        let held = self.held.iter().rev().find(|held| held.cue.offset <= offset);
        self.started = Some(moment(now) - held.map_or(0.0, |held| held.at));
    }

    /// The shape she is in at `now`, and how long she has been; none before the line and after it.
    fn place(&self, now: f64) -> Option<(usize, f64)> {
        let at = moment(now) - self.started?;
        let within = at >= 0.0 && at < self.seconds;
        let index = self.held.partition_point(|held| held.at <= at);
        within.then(|| (index - 1, at - self.held[index - 1].at))
    }

    pub fn sample(&mut self, now: f64) -> Said {
        self.started.get_or_insert(moment(now));
        let Some((index, elapsed)) = self.place(now) else {
            return Said::default();
        };
        let Held {
            cue,
            at,
            seconds,
            phrase,
            stressed,
        } = self.held[index];
        let previous = index.checked_sub(1).map(|before| &self.held[before].cue);
        let next = self.held.get(index + 1).map(|held| &held.cue);
        let progress = (elapsed / seconds).clamp(0.0, 1.0);
        // Lips shut quickly; they round for the next early.
        let onset = if cue.viseme == Viseme::Closed { 0.12 } else { 0.24 };
        let release = if next.is_some_and(|next| next.viseme == Viseme::Round) {
            0.42
        } else {
            0.28
        };
        let mouth = if progress < onset {
            between(shape(previous), shape(Some(&cue)), smootherstep(progress / onset))
        } else if progress > 1.0 - release {
            let blend = smootherstep((progress - (1.0 - release)) / release);
            between(shape(Some(&cue)), shape(next), blend)
        } else {
            shape(Some(&cue))
        };
        let brow = if stressed {
            pulse(elapsed, STRESS.0, STRESS.1)
        } else {
            0.0
        };
        let held = if cue.viseme == Viseme::Rest {
            pause_activity(cue.duration)
        } else {
            1.0
        };
        Said {
            mouth,
            phrase: smootherstep((at + elapsed - phrase) / 0.14) * held,
            brow,
            head: brow * smootherstep(progress),
        }
    }

    /// Whether a full stop's pause has begun since last asked, once each.
    pub fn take_pause(&mut self, now: f64) -> bool {
        let Some((index, _)) = self.place(now) else {
            return false;
        };
        let since = std::mem::replace(&mut self.asked, index) + 1;
        self.held
            .get(since..=index)
            .is_some_and(|passed| passed.iter().any(|held| stops(&held.cue)))
    }
}

/// How long she holds each shape against how long it is written.
struct Pace {
    phrase: f64,
    local: f64,
    /// A phrase starts with the next shape.
    starts: bool,
}

impl Default for Pace {
    fn default() -> Self {
        Pace {
            phrase: 1.0,
            local: 1.0,
            starts: true,
        }
    }
}

impl Pace {
    fn next(&mut self, cue: &Cue, next: Option<&Cue>, chance: Chance) -> f64 {
        let starts = std::mem::replace(&mut self.starts, stops(cue));
        if starts {
            self.phrase = within(chance, 0.92..1.08);
            self.local = mix(self.local, 1.0, 0.65);
        }
        if cue.viseme == Viseme::Rest {
            let spread = if is_major_pause(cue.duration) {
                0.88..1.22
            } else if cue.duration >= MINOR_PAUSE_SECONDS {
                0.86..1.18
            } else {
                0.78..1.24
            };
            return self.phrase.sqrt() * within(chance, spread);
        }
        self.local += (within(chance, 0.94..1.06) - self.local) * 0.38;
        let mut pace = self.phrase * self.local;
        if starts {
            pace *= within(chance, 1.015..1.07);
        }
        if cue.emphasis {
            pace *= within(chance, 1.035..1.095);
        }
        // She slows into a pause.
        if let Some(next) = next.filter(|next| next.viseme == Viseme::Rest) {
            pace *= within(chance, if stops(next) { 1.055..1.12 } else { 1.02..1.07 });
        }
        pace
    }
}

/// A full stop's pause.
fn stops(cue: &Cue) -> bool {
    cue.viseme == Viseme::Rest && is_major_pause(cue.duration)
}

/// The mouth in a shape; at rest in none.
fn shape(cue: Option<&Cue>) -> Mouth {
    // Here a u's own opening does count for its jaw, unlike along a sound.
    let Some(cue) = cue else { return Mouth::default() };
    let mouth = articulation(cue.viseme, 1.0, 1.0);
    Mouth {
        jaw: mouth.jaw * cue.openness,
        ..mouth
    }
}

fn between(from: Mouth, to: Mouth, amount: f64) -> Mouth {
    Mouth {
        jaw: mix(from.jaw, to.jaw, amount),
        wide: mix(from.wide, to.wide, amount),
        round: mix(from.round, to.round, amount),
        narrow: mix(from.narrow, to.narrow, amount),
        seal: mix(from.seal, to.seal, amount),
    }
}
