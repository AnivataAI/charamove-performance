//! A director's score: the poses and moves it asks of her, each on a word she says or at a time,
//! and when each comes (`src/motion/scoreTimeline.ts`, `src/anime25drig/scoreMoves.ts`).

use std::collections::BTreeMap;
use std::f64::consts::PI;

use unicode_normalization::UnicodeNormalization;

use crate::controls::Control;

/// Where some of her is to be held, in the controls' own units.
#[derive(Debug, Clone)]
pub struct BodyPose {
    /// Each control once.
    pub targets: Vec<(Control, f64)>,
    pub transition_ms: f64,
    /// How long it is held; 0 until told otherwise.
    pub hold_ms: f64,
}

impl PartialEq for BodyPose {
    /// The same whatever order its targets are in.
    fn eq(&self, other: &Self) -> bool {
        self.transition_ms == other.transition_ms
            && self.hold_ms == other.hold_ms
            && self.targets.len() == other.targets.len()
            && self.targets.iter().all(|target| other.targets.contains(target))
    }
}

impl BodyPose {
    pub fn target(&self, control: Control) -> Option<f64> {
        self.targets
            .iter()
            .find(|(own, _)| *own == control)
            .map(|(_, value)| *value)
    }
}

/// A movement that goes and comes back by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Nod,
    Shake,
    Glance,
    Blink,
    Wink,
    Beat,
    Shrug,
    Sigh,
    Bounce,
    Startle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Side {
    Left,
    Right,
    Both,
}

impl Side {
    pub fn parse(name: &str) -> Option<Side> {
        match name {
            "left" => Some(Side::Left),
            "right" => Some(Side::Right),
            "both" => Some(Side::Both),
            _ => None,
        }
    }
}

/// Which way a word points, across and up.
pub fn direction(name: &str) -> Option<[f64; 2]> {
    Some(match name {
        "left" => [-1.0, 0.0],
        "right" => [1.0, 0.0],
        "up" => [0.0, 1.0],
        "down" => [0.0, -1.0],
        "up-left" => [-0.75, 0.75],
        "up-right" => [0.75, 0.75],
        "down-left" => [-0.75, -0.75],
        "down-right" => [0.75, -0.75],
        _ => return None,
    })
}

/// One move, within what the performance contract allows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Move {
    pub kind: Kind,
    /// Her right unless given.
    pub side: Option<Side>,
    /// Which way a glance goes ([`direction`]); to her image's right unless given.
    pub direction: Option<[f64; 2]>,
    pub amount: f64,
    pub count: f64,
    pub tempo: f64,
}

/// One go and back, at the usual tempo, in seconds: rise, stay, settle, and a rest before the next.
struct Pulse {
    attack: f64,
    hold: f64,
    release: f64,
    gap: f64,
}

impl Pulse {
    fn at(&self, seconds: f64) -> f64 {
        if seconds < self.attack {
            smooth(seconds / self.attack)
        } else if seconds < self.attack + self.hold {
            1.0
        } else if self.release > 0.0 && seconds < self.attack + self.hold + self.release {
            1.0 - smooth((seconds - self.attack - self.hold) / self.release)
        } else {
            0.0
        }
    }
}

pub(crate) fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Kind {
    pub fn parse(name: &str) -> Option<Kind> {
        Some(match name {
            "nod" => Kind::Nod,
            "shake" => Kind::Shake,
            "glance" => Kind::Glance,
            "blink" => Kind::Blink,
            "wink" => Kind::Wink,
            "beat" => Kind::Beat,
            "shrug" => Kind::Shrug,
            "sigh" => Kind::Sigh,
            "bounce" => Kind::Bounce,
            "startle" => Kind::Startle,
            _ => return None,
        })
    }

    /// Everything it may move.
    pub fn controls(self) -> &'static [Control] {
        use Control::{
            BrowLift, EyeOpenLeft, EyeOpenRight, EyeWide, GazeHorizontal, GazeVertical, HeadNod, HeadTurn,
            LeftArmRaise, RightArmRaise, TorsoRise,
        };
        match self {
            Kind::Nod => &[HeadNod],
            Kind::Shake => &[HeadTurn],
            Kind::Glance => &[GazeHorizontal, GazeVertical],
            Kind::Blink | Kind::Wink => &[EyeOpenLeft, EyeOpenRight],
            Kind::Beat => &[LeftArmRaise, RightArmRaise],
            Kind::Shrug => &[LeftArmRaise, RightArmRaise, TorsoRise, BrowLift],
            Kind::Sigh => &[TorsoRise, HeadNod, EyeOpenLeft, EyeOpenRight],
            Kind::Bounce => &[TorsoRise, HeadNod],
            Kind::Startle => &[TorsoRise, EyeWide, BrowLift, HeadNod],
        }
    }

    /// Slow enough that her head does not swing at a twitch's speed; a blink, a wink and a startle
    /// are quick in life.
    fn pulse(self) -> Pulse {
        let [attack, hold, release, gap] = match self {
            Kind::Nod => [0.25, 0.0, 0.3, 0.025],
            Kind::Shake => [0.62, 0.0, 0.0, 0.0],
            Kind::Glance => [0.15, 0.62, 0.38, 0.18],
            Kind::Blink => [0.08, 0.06, 0.16, 0.12],
            Kind::Wink => [0.12, 0.34, 0.22, 0.18],
            Kind::Beat => [0.12, 0.05, 0.35, 0.1],
            Kind::Shrug => [0.25, 0.44, 0.5, 0.12],
            Kind::Sigh => [0.62, 1.25, 1.0, 0.25],
            Kind::Bounce => [0.2, 0.0, 0.2, 0.025],
            Kind::Startle => [0.08, 0.3, 0.85, 0.18],
        };
        Pulse {
            attack,
            hold,
            release,
            gap,
        }
    }
}

impl Move {
    fn period(&self) -> f64 {
        let Pulse {
            attack,
            hold,
            release,
            gap,
        } = self.kind.pulse();
        (attack + hold + release + gap) / self.tempo
    }

    /// How long it takes, in seconds.
    pub fn seconds(&self) -> f64 {
        self.period() * self.count - self.kind.pulse().gap / self.tempo
    }

    /// What it asks of her `elapsed` seconds in, in the controls' own units, to `add`; and how much
    /// of her it moves now, 0 to 1.
    pub fn at(&self, elapsed: f64, mut add: impl FnMut(Control, f64)) -> f64 {
        if elapsed.is_nan() || elapsed < 0.0 || elapsed >= self.seconds() {
            return 0.0;
        }
        let pulse = self.kind.pulse();
        let period = self.period();
        let repetition = (self.count - 1.0).min((elapsed / period).floor());
        let local = (elapsed - repetition * period) * self.tempo;
        // Nods, shakes and hops are each a little smaller than the one before.
        let fading = if matches!(self.kind, Kind::Nod | Kind::Shake | Kind::Bounce) {
            0.8_f64.powf(repetition)
        } else {
            1.0
        };
        let amount = self.amount * fading;
        let shape = pulse.at(local);
        let shut = -(amount * 1.6).min(1.0) * shape;
        let (left, right) = match self.side {
            Some(Side::Left) => (true, false),
            Some(Side::Both) => (true, true),
            Some(Side::Right) | None => (false, true),
        };
        match self.kind {
            Kind::Nod => {
                add(Control::HeadNod, -0.5 * amount * shape);
                1.0
            }
            Kind::Shake => {
                add(
                    Control::HeadTurn,
                    0.35 * amount * ((2.0 * PI * local) / pulse.attack).sin(),
                );
                1.0
            }
            Kind::Glance => {
                let [x, y] = self.direction.unwrap_or([1.0, 0.0]);
                add(Control::GazeHorizontal, 0.9 * amount * x * shape);
                add(Control::GazeVertical, 0.9 * amount * y * shape);
                shape
            }
            Kind::Blink => {
                add(Control::EyeOpenLeft, shut);
                add(Control::EyeOpenRight, shut);
                shape
            }
            Kind::Wink => {
                if left {
                    add(Control::EyeOpenLeft, shut);
                }
                if right {
                    add(Control::EyeOpenRight, shut);
                }
                shape
            }
            Kind::Beat => {
                if left {
                    add(Control::LeftArmRaise, 0.4 * amount * shape);
                }
                if right {
                    add(Control::RightArmRaise, 0.4 * amount * shape);
                }
                shape
            }
            Kind::Shrug => {
                add(Control::LeftArmRaise, 0.35 * amount * shape);
                add(Control::RightArmRaise, 0.35 * amount * shape);
                add(Control::TorsoRise, 0.5 * amount * shape);
                add(Control::BrowLift, 0.6 * amount * shape);
                shape
            }
            Kind::Sigh => {
                // A breath in, then a long settle down and out, then back.
                let (inhale, exhale) = if local < pulse.attack {
                    (smooth(local / pulse.attack), 0.0)
                } else {
                    (0.0, shape)
                };
                add(Control::TorsoRise, amount * (0.3 * inhale - 0.5 * exhale));
                add(Control::HeadNod, -0.25 * amount * exhale);
                add(Control::EyeOpenLeft, -0.35 * amount * exhale);
                add(Control::EyeOpenRight, -0.35 * amount * exhale);
                inhale.max(exhale)
            }
            // Her chest lifting alone reads as a shrug: her head carries the hop.
            Kind::Bounce => {
                add(Control::TorsoRise, 0.2 * amount * shape);
                add(Control::HeadNod, 0.3 * amount * shape);
                1.0
            }
            Kind::Startle => {
                add(Control::TorsoRise, 0.55 * amount * shape);
                add(Control::EyeWide, amount * shape);
                add(Control::BrowLift, 0.7 * amount * shape);
                add(Control::HeadNod, 0.25 * amount * shape);
                shape
            }
        }
    }
}

/// One beat, within what the performance contract allows: on words, `offset_ms` from them, or
/// `at_ms` after its score comes.
#[derive(Debug, Clone, PartialEq)]
pub struct Beat {
    /// The words, in compatibility form (NFKC).
    pub text: Option<String>,
    pub at_ms: f64,
    pub offset_ms: f64,
    pub pose: Option<BodyPose>,
    pub motion: Option<Move>,
}

/// A beat with its moment, in milliseconds on the clock scores come by.
#[derive(Debug, Clone, PartialEq)]
pub struct Placed {
    /// Which of its score's it is.
    pub index: usize,
    pub at_ms: f64,
    pub pose: Option<BodyPose>,
    pub motion: Option<Move>,
}

/// The beats of a score that have found their moment so far.
#[derive(Debug, Clone, PartialEq)]
pub struct Score {
    /// From 1 up, a later one's the greater.
    pub id: i64,
    pub beats: Vec<Placed>,
    /// What she does while nothing else is going on, played again each so many milliseconds; 0 once.
    pub standing: Option<f64>,
}

/// One stretch of a reply as her voice times it.
#[derive(Debug, Clone, PartialEq)]
pub struct Utterance {
    /// The reply it is of.
    pub message: String,
    pub id: String,
    pub text: String,
    pub started_ms: f64,
    /// 0 while not known.
    pub duration_ms: f64,
    /// Where in its text (UTF-16 units, in compatibility form) she is when, in milliseconds into it.
    pub accents: Vec<(usize, f64)>,
}

impl Utterance {
    /// When she says what is at `offset` in its text, in milliseconds into it.
    pub fn said_at(&self, offset: usize) -> f64 {
        time_at(self, self.text.nfkc().map(char::len_utf16).sum(), offset)
    }
}

/// The score under way.
#[derive(Debug, Clone)]
struct Current {
    id: i64,
    message: Option<String>,
    beats: Vec<Beat>,
    /// Which utterance each beat on words was found in, and where.
    found: BTreeMap<usize, (String, usize)>,
    placed: BTreeMap<usize, Placed>,
    /// How far each utterance is used up: the next beat on the same words is a later saying of them.
    used: BTreeMap<String, usize>,
}

/// Gives a score's beats their moments: one at a time, as the score comes; one on words, as her
/// voice says them, moved with better timing until it is about to start.
#[derive(Debug, Clone, Default)]
pub struct Timeline {
    current: Option<Current>,
    last_id: i64,
    utterances: Vec<Utterance>,
    published: Option<Score>,
}

/// This close to its moment, a beat stays there.
const COMMITTED_MS: f64 = 250.0;
/// Its words said this long ago, a beat is past and not late.
const PAST_MS: f64 = 150.0;
/// How long a character takes to say, when nothing better is known.
const CHARACTER_MS: f64 = 200.0;
const MAX_UTTERANCES: usize = 12;

impl Timeline {
    /// A score for the reply `message`, come at `now_ms`; `standing`, what she does while nothing
    /// else is going on, apart from any reply's. Gives back the score to play, if there is one.
    pub fn set(
        &mut self,
        beats: Vec<Beat>,
        message: Option<String>,
        now_ms: f64,
        standing: Option<f64>,
    ) -> Option<Score> {
        if beats.is_empty() {
            return None;
        }
        self.last_id += 1;
        let id = self.last_id;
        // On words, a beat waits for them; a standing score is about none.
        let timed = beats.iter().enumerate().filter(|(_, beat)| beat.text.is_none());
        let placed = timed.map(|(index, beat)| (index, beat.placed(index, now_ms + beat.at_ms)));
        if standing.is_some() {
            return Some(Score {
                id,
                beats: placed.map(|(_, beat)| beat).collect(),
                standing,
            });
        }
        let mut current = Current {
            id,
            placed: placed.collect(),
            message,
            beats,
            found: BTreeMap::new(),
            used: BTreeMap::new(),
        };
        for utterance in &self.utterances {
            if Some(&utterance.message) == current.message.as_ref() {
                current.place(utterance, now_ms);
            }
        }
        self.current = Some(current);
        self.publish()
    }

    /// Her voice's latest timing of an utterance, come at `now_ms`. Gives back the score to play, if
    /// it changed.
    pub fn note(&mut self, utterance: Utterance, now_ms: f64) -> Option<Score> {
        self.utterances.retain(|known| known.id != utterance.id);
        if self.utterances.len() == MAX_UTTERANCES {
            self.utterances.remove(0);
        }
        let current = self
            .current
            .as_mut()
            .filter(|current| current.message.as_ref() == Some(&utterance.message));
        let placed = current.map(|current| current.place(&utterance, now_ms));
        self.utterances.push(utterance);
        placed.and_then(|()| self.publish())
    }

    /// Lets go of the reply's score: later timing does not bring it back.
    pub fn clear(&mut self) {
        self.current = None;
        self.published = None;
    }

    fn publish(&mut self) -> Option<Score> {
        let current = self.current.as_ref()?;
        let score = Score {
            id: current.id,
            beats: current.placed.values().cloned().collect(),
            standing: None,
        };
        if self.published.as_ref() == Some(&score) {
            return None;
        }
        self.published = Some(score.clone());
        Some(score)
    }
}

impl Beat {
    fn placed(&self, index: usize, at_ms: f64) -> Placed {
        Placed {
            index,
            at_ms,
            pose: self.pose.clone(),
            motion: self.motion,
        }
    }
}

impl Current {
    fn place(&mut self, utterance: &Utterance, now_ms: f64) {
        let text: Vec<u16> = utterance.text.nfkc().collect::<String>().encode_utf16().collect();
        let said =
            |offset: usize, beat: &Beat| utterance.started_ms + time_at(utterance, text.len(), offset) + beat.offset_ms;
        // What this utterance already placed moves, unless it is about to start.
        for (&index, (id, offset)) in &self.found {
            let placed = self.placed.get(&index).map(|beat| beat.at_ms);
            if *id != utterance.id || placed.is_some_and(|at_ms| at_ms - now_ms <= COMMITTED_MS) {
                continue;
            }
            let beat = &self.beats[index];
            let at_ms = said(*offset, beat);
            if placed.is_none_or(|placed| (placed - at_ms).abs() >= 1.0) {
                self.placed.insert(index, beat.placed(index, at_ms));
            }
        }
        // Then those on words not found yet, in order, on from where the last was.
        let used = self.used.entry(utterance.id.clone()).or_default();
        for (index, beat) in self.beats.iter().enumerate() {
            let Some(words) = beat.text.as_ref().filter(|_| !self.found.contains_key(&index)) else {
                continue;
            };
            let words: Vec<u16> = words.encode_utf16().collect();
            let Some(offset) = find(&text, &words, *used) else {
                continue;
            };
            *used = offset + 1;
            self.found.insert(index, (utterance.id.clone(), offset));
            let at_ms = said(offset, beat);
            if at_ms >= now_ms - PAST_MS {
                self.placed.insert(index, beat.placed(index, at_ms));
            }
        }
    }
}

/// Where `words` are in `text`, from `from` on.
fn find(text: &[u16], words: &[u16], from: usize) -> Option<usize> {
    let from = from.min(text.len());
    if words.is_empty() {
        return Some(from);
    }
    let at = text[from..].windows(words.len()).position(|window| window == words)?;
    Some(from + at)
}

/// When she says what is at `offset` in the utterance's text, `length` units long: between the times
/// around it, or past them as fast as so far.
fn time_at(utterance: &Utterance, length: usize, offset: usize) -> f64 {
    let mut points = vec![(0.0, 0.0)];
    let mut reach = |at: usize, ms: f64| {
        let last = points.last().copied().unwrap_or((0.0, 0.0));
        if at as f64 > last.0 && ms >= last.1 {
            points.push((at as f64, ms));
        }
    };
    for &(at, ms) in &utterance.accents {
        reach(at, ms);
    }
    if utterance.duration_ms > 0.0 {
        let last = points.last().copied().unwrap_or((0.0, 0.0));
        if length as f64 > last.0 {
            points.push((length as f64, utterance.duration_ms));
        }
    }
    let offset = offset as f64;
    for pair in points.windows(2) {
        let ((x0, y0), (x1, y1)) = (pair[0], pair[1]);
        if offset <= x1 {
            return y0 + ((offset - x0) / (x1 - x0).max(1.0)) * (y1 - y0);
        }
    }
    let (x, y) = points.last().copied().unwrap_or((0.0, 0.0));
    let pace = if points.len() > 1 && x > 0.0 {
        y / x
    } else {
        CHARACTER_MS
    };
    y + (offset - x) * pace
}
