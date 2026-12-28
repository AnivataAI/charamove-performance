//! What a director's scores ask of her, laid over time (`src/anime25drig/actingField.ts`).
//!
//! Nothing here takes a control and gives it back: each beat rises, stays and settles by itself,
//! and a control goes where the beats on it pull, each by how strongly it plays. What she does
//! while nothing else is going on plays as strongly as she is free for it: it fades back as she
//! speaks or answers, and comes up again after. The look her face holds has a life of its own over
//! it, a little different each time round.

use std::collections::BTreeMap;

use crate::chance::{Chance, unit};
use crate::controls::{Control, PerControl, Range};
use crate::score::{BodyPose, Move, Placed, Score, smooth};

/// What her face does by itself while it holds a look.
#[derive(Debug, Clone, PartialEq)]
pub struct Life {
    /// How long one time round is, above 0.
    pub period_ms: f64,
    /// In it.
    pub beats: Vec<LifeBeat>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LifeBeat {
    pub at_ms: f64,
    pub pose: Option<BodyPose>,
    pub motion: Option<Move>,
}

/// Where the beats on a control pull it, in the driver's units, and how strongly.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Pull {
    pub value: f64,
    pub weight: f64,
}

/// A beat with no length of its own stays this long.
const HOLD_SECONDS: f64 = 3.0;
const MIN_RELEASE_SECONDS: f64 = 0.4;
/// Of the rounds missed while no one looked, as a machine slept, those longer ago than this are not
/// laid out: nothing of them would still be playing.
const CATCHES_UP_SECONDS: f64 = 60.0;
/// No round is shorter.
const SHORTEST_ROUND_SECONDS: f64 = 1.0;
/// How quickly she is taken up by speaking or answering, is free again, and turns from one standing
/// score to the next, a second.
const TAKEN_UP_RATE: f64 = 5.0;
const FREE_RATE: f64 = 1.6;
const STANDING_RATE: f64 = 2.5;

/// Whose a beat is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Of {
    /// A reply's score's, or a single move's.
    Reply,
    Standing,
    /// The life's of the look her face holds: it neither takes her up nor waits for her.
    Face,
}

/// Which beat: its score, its place in it, and which time round.
type Which = (i64, usize, u32);

#[derive(Debug, Clone)]
struct Posing {
    which: Which,
    of: Of,
    control: Control,
    value: f64,
    at: f64,
    attack: f64,
    hold: f64,
    release: f64,
}

#[derive(Debug, Clone)]
struct Moving {
    which: Which,
    of: Of,
    at: f64,
    motion: Move,
}

/// Beats played again and again.
#[derive(Debug, Clone)]
struct Round {
    score: i64,
    /// In milliseconds from the start of a round.
    beats: Vec<Placed>,
    seconds: f64,
    /// When the last one laid out started, which it was, and how long it takes.
    at: f64,
    count: u32,
    length: f64,
}

#[derive(Debug, Clone)]
pub(crate) struct ActingField {
    ranges: PerControl<Range>,
    posing: Vec<Posing>,
    moving: Vec<Moving>,
    reply: i64,
    standing: i64,
    round: Option<Round>,
    face: Option<(String, Round)>,
    faces: i64,
    speaking: bool,
    taken_up: f64,
    /// How far each standing score is still the one playing.
    shares: BTreeMap<i64, f64>,
    pulls: PerControl<Pull>,
    offsets: PerControl<Option<f64>>,
    move_weights: PerControl<f64>,
}

impl ActingField {
    pub fn new(ranges: PerControl<Range>) -> ActingField {
        ActingField {
            ranges,
            posing: Vec::new(),
            moving: Vec::new(),
            reply: 0,
            standing: 0,
            round: None,
            face: None,
            faces: 0,
            speaking: false,
            taken_up: 0.0,
            shares: BTreeMap::new(),
            pulls: PerControl::default(),
            offsets: PerControl::default(),
            move_weights: PerControl::default(),
        }
    }

    pub fn set_speaking(&mut self, speaking: bool) {
        self.speaking = speaking;
    }

    /// Where the held poses pull `control`.
    pub fn pull(&self, control: Control) -> Pull {
        self.pulls[control]
    }

    /// How far the moves take it, in its own units; none if none is on it.
    pub fn offset(&self, control: Control) -> Option<f64> {
        self.offsets[control]
    }

    /// How strongly a pose or a move is on it.
    pub fn weight(&self, control: Control) -> f64 {
        self.pulls[control].weight.max(self.move_weights[control])
    }

    /// Plays `score`, whose times are on the clock that says `now_ms` at `time`. The same one again
    /// moves its beats that have not started; a new one drops those of the one it follows, and what
    /// is under way plays out.
    pub fn play(&mut self, score: &Score, time: f64, now_ms: f64) {
        let of = if score.standing.is_some() {
            Of::Standing
        } else {
            Of::Reply
        };
        let current = if of == Of::Standing {
            &mut self.standing
        } else {
            &mut self.reply
        };
        if *current != score.id {
            *current = score.id;
            self.posing.retain(|item| item.of != of || item.at <= time);
            self.moving.retain(|item| item.of != of || item.at <= time);
            if let Some(again_ms) = score.standing {
                self.shares.entry(score.id).or_insert(0.0);
                self.round = (again_ms > 0.0).then(|| Round {
                    score: score.id,
                    beats: score
                        .beats
                        .iter()
                        .map(|beat| Placed {
                            at_ms: beat.at_ms - now_ms,
                            ..beat.clone()
                        })
                        .collect(),
                    seconds: again_ms / 1000.0,
                    at: time,
                    count: 0,
                    length: (again_ms / 1000.0).max(SHORTEST_ROUND_SECONDS),
                });
            }
        }
        self.lay(
            (score.id, 0),
            of,
            &score.beats,
            |at_ms| time + (at_ms - now_ms) / 1000.0,
            time,
        );
    }

    /// The look her face holds now, by name, and its life; without one, none. What the last look's
    /// life was moving is left where it is, and given back for whoever carries on from there.
    pub fn hold(&mut self, look: Option<(&str, &Life)>, time: f64, chance: Chance) -> Vec<Control> {
        if self.face.as_ref().map(|(name, _)| name.as_str()) == look.map(|(name, _)| name) {
            return Vec::new();
        }
        let started = |of: Of, at: f64| of == Of::Face && at <= time;
        let posed = self
            .posing
            .iter()
            .filter(|item| started(item.of, item.at))
            .map(|item| item.control);
        let moved = self.moving.iter().filter(|item| started(item.of, item.at));
        let mut left: Vec<Control> = Vec::new();
        for control in posed.chain(moved.flat_map(|item| item.motion.kind.controls().iter().copied())) {
            if !left.contains(&control) {
                left.push(control);
            }
        }
        self.posing.retain(|item| item.of != Of::Face);
        self.moving.retain(|item| item.of != Of::Face);
        self.face = look.map(|(name, life)| {
            self.faces -= 1;
            let beats = life.beats.iter().enumerate().map(|(index, beat)| Placed {
                index,
                at_ms: beat.at_ms,
                pose: beat.pose.clone(),
                motion: beat.motion,
            });
            let seconds = life.period_ms / 1000.0;
            let round = Round {
                score: self.faces,
                beats: beats.collect(),
                seconds,
                at: time,
                count: 0,
                length: seconds.max(SHORTEST_ROUND_SECONDS),
            };
            (name.to_owned(), round)
        });
        if let Some((_, round)) = &self.face {
            let score = round.score;
            let beats = varied(round, &self.ranges, chance, true);
            self.lay((score, 0), Of::Face, &beats, |at_ms| time + at_ms / 1000.0, time);
        }
        left
    }

    /// One move from now on, such as the start of a change of face.
    pub fn add(&mut self, motion: Move, time: f64) {
        self.moving.push(Moving {
            which: (0, 0, 0),
            of: Of::Reply,
            at: time,
            motion,
        });
    }

    /// On to `time`, `dt` seconds after the last; `has`, which controls she can show.
    pub fn step(&mut self, dt: f64, time: f64, has: &PerControl<bool>, chance: Chance) {
        self.go_round(time);
        self.live_on(time, chance);
        self.posing
            .retain(|item| time < item.at + item.attack + item.hold + item.release);
        self.moving.retain(|item| time < item.at + item.motion.seconds());

        let answering = self.posing.iter().filter(|item| item.of == Of::Reply);
        let answering = answering.map(|item| item.strength(time)).fold(0.0, f64::max);
        let taken_up = if self.speaking { 1.0 } else { answering };
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        let rate = if taken_up > self.taken_up {
            TAKEN_UP_RATE
        } else {
            FREE_RATE
        };
        self.taken_up += (taken_up - self.taken_up) * (1.0 - (-rate * dt).exp());
        let (standing, posing) = (self.standing, &self.posing);
        self.shares.retain(|&id, share| {
            let goal = if id == standing { 1.0 } else { 0.0 };
            *share += (goal - *share) * (1.0 - (-STANDING_RATE * dt).exp());
            goal > 0.0 || *share >= 0.001 || posing.iter().any(|item| item.which.0 == id)
        });

        let (shares, free) = (&self.shares, 1.0 - self.taken_up);
        let gain = |of: Of, (score, ..): Which| match of {
            Of::Standing => shares.get(&score).copied().unwrap_or(0.0) * free,
            _ => 1.0,
        };
        self.pulls = PerControl::default();
        for item in self.posing.iter().filter(|item| has[item.control]) {
            let strength = item.strength(time) * gain(item.of, item.which);
            if strength > 0.0 {
                let pull = &mut self.pulls[item.control];
                pull.weight += strength;
                pull.value += strength * item.value;
            }
        }
        for pull in self.pulls.0.iter_mut().filter(|pull| pull.weight > 0.0) {
            pull.value /= pull.weight;
            pull.weight = pull.weight.min(1.0);
        }
        self.offsets = PerControl::default();
        self.move_weights = PerControl::default();
        for item in self.moving.iter().filter(|item| time >= item.at) {
            let strength = gain(item.of, item.which);
            let mut moved = [None; 4];
            let mut count = 0;
            let share = item.motion.at(time - item.at, |control, offset| {
                moved[count] = Some((control, offset));
                count += 1;
            });
            for (control, offset) in moved.into_iter().flatten().filter(|(control, _)| has[*control]) {
                *self.offsets[control].get_or_insert(0.0) += offset * strength;
                let weight = &mut self.move_weights[control];
                *weight = weight.max(share * strength);
            }
        }
    }

    /// A standing score's next round, before the last ends.
    fn go_round(&mut self, time: f64) {
        let Some(mut round) = self.round.take() else { return };
        round.skip_to(time - CATCHES_UP_SECONDS);
        while time >= round.at + round.length - 1.0 {
            round.count += 1;
            round.at += round.length;
            let at = round.at;
            let which = (round.score, round.count);
            self.lay(which, Of::Standing, &round.beats, |at_ms| at + at_ms / 1000.0, time);
        }
        self.round = Some(round);
    }

    /// The same for her look's life, no two rounds alike.
    fn live_on(&mut self, time: f64, chance: Chance) {
        let Some((name, mut round)) = self.face.take() else {
            return;
        };
        round.skip_to(time - CATCHES_UP_SECONDS);
        while time >= round.at + round.length - 1.0 {
            round.count += 1;
            round.at += round.length;
            round.length = (round.seconds * around(chance, 0.25)).max(SHORTEST_ROUND_SECONDS);
            let at = round.at;
            let beats = varied(&round, &self.ranges, chance, false);
            let which = (round.score, round.count);
            self.lay(which, Of::Face, &beats, |at_ms| at + at_ms / 1000.0, time);
        }
        self.face = Some((name, round));
    }

    /// Lays out `beats`, each to start at `at` its own time; one laid out before moves, unless it
    /// has started.
    fn lay(&mut self, (score, round): (i64, u32), of: Of, beats: &[Placed], at: impl Fn(f64) -> f64, time: f64) {
        for beat in beats {
            let which = (score, beat.index, round);
            let start = at(beat.at_ms);
            for &(control, value) in beat.pose.iter().flat_map(|pose| &pose.targets) {
                if !value.is_finite() {
                    continue;
                }
                let known = self.posing.iter_mut();
                if let Some(known) = known
                    .into_iter()
                    .find(|item| item.which == which && item.control == control)
                {
                    if known.at > time {
                        known.at = start;
                    }
                    continue;
                }
                let (transition_ms, hold_ms) = beat
                    .pose
                    .as_ref()
                    .map_or((0.0, 0.0), |pose| (pose.transition_ms, pose.hold_ms));
                let attack = transition_ms / 1000.0;
                self.posing.push(Posing {
                    which,
                    of,
                    control,
                    value: control.driven(value),
                    at: start,
                    attack,
                    hold: if hold_ms > 0.0 { hold_ms / 1000.0 } else { HOLD_SECONDS },
                    release: attack.max(MIN_RELEASE_SECONDS),
                });
            }
            if let Some(motion) = beat.motion {
                match self.moving.iter_mut().find(|item| item.which == which) {
                    Some(known) if known.at > time => known.at = start,
                    Some(_) => {}
                    None => self.moving.push(Moving {
                        which,
                        of,
                        at: start,
                        motion,
                    }),
                }
            }
        }
    }
}

impl Posing {
    /// How strongly it plays at `time`, 0 to 1.
    fn strength(&self, time: f64) -> f64 {
        let t = time - self.at;
        if t < 0.0 {
            0.0
        } else if t < self.attack {
            let share = t / self.attack.max(1e-6);
            if self.control.swings() {
                1.0 - (1.0 - share).powi(3)
            } else {
                smooth(share)
            }
        } else if t < self.attack + self.hold {
            1.0
        } else {
            1.0 - smooth((t - self.attack - self.hold) / self.release)
        }
    }
}

/// Up to `spread` more or less than 1.
fn around(chance: Chance, spread: f64) -> f64 {
    1.0 - spread + 2.0 * spread * unit(chance)
}

impl Round {
    /// Goes past the whole rounds that were over by `time`.
    fn skip_to(&mut self, time: f64) {
        let missed = ((time - self.at) / self.length).floor();
        if missed.is_finite() && missed > 1.0 {
            self.count = self.count.saturating_add(missed as u32);
            self.at += missed * self.length;
        }
    }
}

/// One time round of a look's life: each beat a little early or late, larger or smaller, quicker or
/// slower, with fewer repeats; and, unless `whole`, now and then left out.
fn varied(round: &Round, ranges: &PerControl<Range>, chance: Chance, whole: bool) -> Vec<Placed> {
    let mut beats = Vec::with_capacity(round.beats.len());
    for beat in &round.beats {
        if !whole && unit(chance) < 0.25 {
            continue;
        }
        let at_ms = (beat.at_ms + (unit(chance) * 2.0 - 1.0) * 0.12 * round.seconds * 1000.0).max(0.0);
        let pose = beat.pose.as_ref().map(|pose| {
            let size = around(chance, 0.3);
            let targets = pose.targets.iter().map(|&(control, value)| {
                let rest = ranges[control].rest;
                (control, rest + (value - rest) * size)
            });
            BodyPose {
                targets: targets.collect(),
                transition_ms: pose.transition_ms * around(chance, 0.25),
                hold_ms: pose.hold_ms * around(chance, 0.4),
            }
        });
        let motion = beat.motion.map(|motion| Move {
            amount: (motion.amount * around(chance, 0.3)).clamp(0.1, 1.0),
            tempo: motion.tempo * around(chance, 0.15),
            count: if motion.count > 1.0 {
                1.0 + (unit(chance) * motion.count).floor()
            } else {
                1.0
            },
            ..motion
        });
        beats.push(Placed {
            index: beat.index,
            at_ms,
            pose,
            motion,
        });
    }
    beats
}
