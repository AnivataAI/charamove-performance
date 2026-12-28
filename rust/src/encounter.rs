//! What is told of touches on her: one that goes on, once for each thing it means
//! (`src/interaction/touchAppraisal.ts`), and, a moment after they stop, all that came of them
//! (`src/interaction/touchEncounter.ts`). A summary, never where the pointer was.

use crate::gesture::{Gesture, Moment, Observation, Region};
use crate::touch::Reaction;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Summary {
    pub region: Region,
    pub gesture: Gesture,
    pub duration_ms: f64,
    pub repeats: u32,
}

const LONGEST_MS: f64 = 600_000.0;
const MOST_REPEATS: u32 = 8;

fn whole(ms: f64) -> f64 {
    (ms + 0.5).floor()
}

/// A question about a touch under way: which one, for the answer to name, and what is known.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Question {
    pub number: u32,
    pub touch: Summary,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Asked {
    number: u32,
    revision: u32,
    at_ms: f64,
}

const ASKS_AFTER_MS: f64 = 400.0;
const ASKS_EVERY_MS: f64 = 5000.0;
const ANSWERS_WITHIN_MS: f64 = 3200.0;

/// Asks about a touch that goes on: once for each `revision`, which is what it means, one question
/// at a time, and not often.
#[derive(Debug, Clone, Default)]
pub struct Appraisal {
    /// What the touch means now, while there is one.
    revision: Option<u32>,
    /// What was last asked about, and when.
    last: Option<(u32, f64)>,
    /// The question not yet answered.
    open: Option<Asked>,
    count: u32,
}

impl Appraisal {
    /// The touch is now `touch`, meaning `revision`. The question to ask of it, if there is one.
    pub fn observe(&mut self, touch: &Observation, revision: u32, now_ms: f64) -> Option<Question> {
        self.open.take_if(|asked| now_ms - asked.at_ms >= ANSWERS_WITHIN_MS);
        if self.revision != Some(revision) {
            self.open = None;
        }
        self.revision = Some(revision);
        if matches!(touch.moment, Moment::End | Moment::Cancel) {
            self.cancel();
            return None;
        }
        let asked = |(about, at_ms): (u32, f64)| about == revision || now_ms - at_ms < ASKS_EVERY_MS;
        if touch.duration_ms < ASKS_AFTER_MS
            || !touch.gesture.sustained()
            || self.open.is_some()
            || self.last.is_some_and(asked)
        {
            return None;
        }
        self.last = Some((revision, now_ms));
        self.count += 1;
        self.open = Some(Asked {
            number: self.count,
            revision,
            at_ms: now_ms,
        });
        Some(Question {
            number: self.count,
            touch: Summary {
                region: touch.region,
                gesture: touch.gesture,
                duration_ms: whole(touch.duration_ms).min(LONGEST_MS),
                repeats: touch.repeats.clamp(1, MOST_REPEATS),
            },
        })
    }

    /// Question `number` is answered: the `revision` it was about, unless the touch has since ended,
    /// come to mean something else, or waited too long.
    pub fn answered(&mut self, number: u32, now_ms: f64) -> Option<u32> {
        let asked = self.open.take_if(|asked| asked.number == number)?;
        (now_ms - asked.at_ms < ANSWERS_WITHIN_MS && self.revision == Some(asked.revision)).then_some(asked.revision)
    }

    /// The touch is over, or called off.
    pub fn cancel(&mut self) {
        self.revision = None;
        self.open = None;
    }
}

/// What came of touches that followed on one another, and how she was last seen to take them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Completion {
    pub touch: Summary,
    pub shown: Option<Reaction>,
}

const SETTLES_MS: f64 = 700.0;
const WORTH_TELLING_MS: f64 = 1200.0;
const TELLS_EVERY_MS: f64 = 30_000.0;

/// Gathers holds and strokes on one part of her until they stop.
#[derive(Debug, Clone, Default)]
pub struct Encounter {
    pending: Option<Completion>,
    /// When it is over, if no more follows.
    due_ms: Option<f64>,
    contact: Option<u32>,
    completed: Option<u32>,
    told_ms: Option<f64>,
}

impl Encounter {
    /// A touch is now `touch`, she being seen to take it as `shown`. Ask [`Self::over`] first: touches
    /// that had stopped by then, not yet asked after, would be told of as one with this.
    pub fn observe(&mut self, touch: &Observation, shown: Option<Reaction>, now_ms: f64) {
        match touch.moment {
            Moment::Cancel => self.cancel(),
            Moment::Start => {
                self.pending.take_if(|pending| pending.touch.region != touch.region);
                self.due_ms = None;
                self.contact = Some(touch.id);
            }
            Moment::End if self.contact == Some(touch.id) && self.completed != Some(touch.id) => {
                self.completed = Some(touch.id);
                if touch.duration_ms.is_finite() && touch.duration_ms >= 0.0 && touch.gesture.sustained() {
                    let prior = self
                        .pending
                        .map(|pending| pending.touch)
                        .filter(|prior| prior.region == touch.region);
                    let stroked =
                        touch.gesture == Gesture::Stroke || prior.is_some_and(|prior| prior.gesture == Gesture::Stroke);
                    let touch = Summary {
                        region: touch.region,
                        gesture: if stroked { Gesture::Stroke } else { Gesture::Hold },
                        duration_ms: LONGEST_MS
                            .min(prior.map_or(0.0, |prior| prior.duration_ms) + whole(touch.duration_ms)),
                        repeats: MOST_REPEATS.min(prior.map_or(0, |prior| prior.repeats) + 1),
                    };
                    self.pending = Some(Completion { touch, shown });
                }
                self.due_ms = Some(now_ms + SETTLES_MS);
            }
            Moment::End | Moment::Update => {}
        }
    }

    /// What came of the touches, once they have stopped, if it is worth telling.
    pub fn over(&mut self, now_ms: f64) -> Option<Completion> {
        let over_ms = self.due_ms.take_if(|due| now_ms >= *due)?;
        let worth = |over: &Completion| over.touch.duration_ms >= WORTH_TELLING_MS;
        let over = self.pending.take().filter(worth)?;
        if self.told_ms.is_some_and(|told| over_ms - told < TELLS_EVERY_MS) {
            return None;
        }
        self.told_ms = Some(over_ms);
        Some(over)
    }

    pub fn cancel(&mut self) {
        self.pending = None;
        self.due_ms = None;
        self.contact = None;
    }
}
