//! The short things she is asked to do in a performance: greet, ask, delight, cry
//! (`src/anime25drig/performanceCueDefinitions.ts`, `src/motion/{performanceCueTiming,performanceBehaviorPlan}.ts`):
//! what each does to her, how long it takes, and several laid out so that they do not fight.

use crate::beats::Timing;
use crate::compose::{Acting, Pose, Stickers};
use crate::quality::Quality;

/// What a cue asks of her.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Intent {
    Greet,
    Respond,
    Question,
    Delight,
    Emphasize,
    Listen,
    Notify,
    Think,
    Dizzy,
    Cry,
    Angry,
    Speechless,
    Maniac,
    Silly,
    Lovestruck,
}

impl Intent {
    pub const ALL: [Intent; 15] = [
        Intent::Greet,
        Intent::Respond,
        Intent::Question,
        Intent::Delight,
        Intent::Emphasize,
        Intent::Listen,
        Intent::Notify,
        Intent::Think,
        Intent::Dizzy,
        Intent::Cry,
        Intent::Angry,
        Intent::Speechless,
        Intent::Maniac,
        Intent::Silly,
        Intent::Lovestruck,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Intent::Greet => "greet",
            Intent::Respond => "respond",
            Intent::Question => "question",
            Intent::Delight => "delight",
            Intent::Emphasize => "emphasize",
            Intent::Listen => "listen",
            Intent::Notify => "notify",
            Intent::Think => "think",
            Intent::Dizzy => "dizzy",
            Intent::Cry => "cry",
            Intent::Angry => "angry",
            Intent::Speechless => "speechless",
            Intent::Maniac => "maniac",
            Intent::Silly => "silly",
            Intent::Lovestruck => "lovestruck",
        }
    }

    pub fn parse(name: &str) -> Option<Intent> {
        Intent::ALL.into_iter().find(|intent| intent.name() == name)
    }

    /// Drawn as a sticker face, a comic one.
    pub fn sticker(self) -> bool {
        matches!(
            self,
            Intent::Dizzy
                | Intent::Cry
                | Intent::Angry
                | Intent::Speechless
                | Intent::Maniac
                | Intent::Silly
                | Intent::Lovestruck
        )
    }

    /// Part of how she talks (a reply's greeting, question or stress), not a feeling.
    pub fn conversational(self) -> bool {
        matches!(
            self,
            Intent::Greet | Intent::Respond | Intent::Question | Intent::Emphasize | Intent::Listen
        )
    }

    /// What of her it occupies.
    pub fn resources(self) -> &'static [Resource] {
        use Resource::{Bust, Expression, Gaze, Head, LeftArm, RightArm, Torso};
        match self {
            Intent::Dizzy | Intent::Cry => &[Expression],
            Intent::Think => &[Expression, Gaze, Head],
            Intent::Speechless | Intent::Maniac | Intent::Lovestruck => &[Expression, Gaze, Head, Torso],
            Intent::Greet => &[Expression, Head, Torso, LeftArm, RightArm],
            Intent::Delight => &[Expression, Head, Torso, LeftArm, RightArm, Bust],
            Intent::Respond
            | Intent::Question
            | Intent::Emphasize
            | Intent::Listen
            | Intent::Notify
            | Intent::Angry
            | Intent::Silly => &[Expression, Head, Torso],
        }
    }

    /// What it asks of her, `intensity` strong, before it is made to show ([`Intent::shown`]).
    pub fn acting(self, intensity: f64) -> Acting {
        let amount = intensity.clamp(0.2, 1.4);
        let posed = 0.72 + (amount - 0.2) / 1.2 * 0.68;
        // A strong greeting, joy or stress takes her body with it, not more of her head or face.
        let t = ((posed - 0.9) / 0.5).clamp(0.0, 1.0);
        let whole = 1.0 + 0.5 * t * t * (3.0 - 2.0 * t);
        match self {
            Intent::Greet => Acting {
                pose: Pose {
                    angle_z: -0.11 * posed,
                    brow: 0.17 * amount,
                    body: 0.22 * posed * whole,
                    arm_y: 0.3 * posed * whole,
                    ..Pose::default()
                },
                ..Acting::default()
            },
            Intent::Respond => Acting {
                pose: Pose {
                    angle_y: -0.12 * posed,
                    angle_z: -0.045 * posed,
                    brow: 0.15 * amount,
                    body: 0.2 * posed,
                    ..Pose::default()
                },
                ..Acting::default()
            },
            Intent::Question => Acting {
                pose: Pose {
                    angle_z: 0.15 * posed,
                    brow: 0.26 * amount,
                    body: 0.18 * posed,
                    ..Pose::default()
                },
                eye_open: 0.05 * amount,
                eye_wide: 0.2 * amount,
                ..Acting::default()
            },
            // A smile that reaches her eyes, not the squeezed drawing, which is a comic one.
            Intent::Delight => Acting {
                pose: Pose {
                    angle_y: -0.12 * posed,
                    brow: 0.22 * amount,
                    body: 0.16 * posed * whole,
                    arm_y: 0.4 * posed * whole,
                    ..Pose::default()
                },
                eye_open: -0.12 * amount,
                eye_smile: 0.9 * amount,
                mouth_form: 0.18 * amount,
                bust: 0.26 * posed,
                ..Acting::default()
            },
            Intent::Emphasize => Acting {
                pose: Pose {
                    angle_y: 0.12 * posed,
                    brow: 0.2 * amount,
                    body: 0.4 * posed * whole,
                    ..Pose::default()
                },
                ..Acting::default()
            },
            Intent::Listen => Acting {
                pose: Pose {
                    angle_y: 0.15 * posed,
                    brow: 0.12 * amount,
                    body: 0.12 * posed,
                    ..Pose::default()
                },
                ..Acting::default()
            },
            Intent::Notify => Acting {
                pose: Pose {
                    angle_z: -0.11 * posed,
                    brow: 0.22 * amount,
                    body: 0.32 * posed,
                    ..Pose::default()
                },
                eye_open: 0.055 * amount,
                eye_wide: 0.35 * amount,
                ..Acting::default()
            },
            Intent::Think => Acting {
                pose: Pose {
                    angle_z: -0.2 * posed,
                    brow: 0.24 * amount,
                    eye_x: 0.5 * amount,
                    eye_y: -0.36 * amount,
                    ..Pose::default()
                },
                brow_tilt: -0.18 * amount,
                eye_open: -0.16 * amount,
                iris: -0.06 * amount,
                mouth_form: -0.16 * amount,
                ..Acting::default()
            },
            Intent::Dizzy => Acting {
                eye_dizzy: 1.0,
                ..Acting::default()
            },
            Intent::Cry => Acting {
                pose: Pose {
                    brow: 0.2 * amount,
                    ..Pose::default()
                },
                brow_tilt: -0.3 * amount,
                eye_cry: 1.0,
                mouth_form: -0.12 * amount,
                ..Acting::default()
            },
            Intent::Angry => face(
                0.22 * posed,
                Stickers {
                    anger: amount,
                    ..Stickers::default()
                },
            ),
            Intent::Speechless => face(
                -0.18 * posed,
                Stickers {
                    speechless: amount,
                    ..Stickers::default()
                },
            ),
            Intent::Maniac => face(
                0.17 * posed,
                Stickers {
                    maniac: amount,
                    ..Stickers::default()
                },
            ),
            Intent::Silly => face(
                -0.15 * posed,
                Stickers {
                    silly: amount,
                    ..Stickers::default()
                },
            ),
            Intent::Lovestruck => face(
                -0.14 * posed,
                Stickers {
                    lovestruck: amount,
                    ..Stickers::default()
                },
            ),
        }
    }

    /// The same with her head moving far enough to be seen, as it plays.
    pub fn shown(self, intensity: f64) -> Acting {
        let mut acting = self.acting(intensity);
        acting.pose.angle_y *= HEAD_SHOWS;
        acting.pose.angle_z *= HEAD_SHOWS;
        acting
    }

    /// How it is carried out, `intensity` strong at `tempo`, with `energy` (1 is her usual).
    pub fn quality(self, intensity: f64, tempo: f64, energy: f64) -> Quality {
        let forceful = matches!(self, Intent::Emphasize | Intent::Angry | Intent::Maniac);
        let buoyant = matches!(self, Intent::Delight | Intent::Greet | Intent::Maniac);
        let energy = energy.clamp(0.2, 1.4);
        Quality {
            extent: ((0.78 + intensity * 0.32) * (0.72 + energy * 0.32)).clamp(0.68, 1.4),
            tempo: tempo.clamp(0.5, 1.6),
            power: (((if forceful { 0.92 } else { 0.7 }) + intensity * 0.22) * (0.76 + energy * 0.28)).clamp(0.58, 1.4),
            fluidity: if forceful { 0.58 } else { 0.82 },
            directness: if forceful { 0.9 } else { 0.72 },
            rebound: if buoyant { 0.68 } else { 0.36 },
            asymmetry: if matches!(self, Intent::Question | Intent::Think) {
                0.46
            } else {
                0.2
            },
            density: 1.0,
        }
    }
}

/// As the gate and the rest of what moves her leave it, a cue's turn of her head came to half a
/// degree.
const HEAD_SHOWS: f64 = 3.5;

fn face(body: f64, stickers: Stickers) -> Acting {
    Acting {
        pose: Pose {
            body,
            ..Pose::default()
        },
        stickers,
        ..Acting::default()
    }
}

/// A part of her something occupies (`BehaviorResource`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Resource {
    Voice,
    Mouth,
    Expression,
    Gaze,
    Head,
    Torso,
    LeftArm,
    RightArm,
    Bust,
}

/// What a cue does to one already playing when it comes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Interrupt {
    /// Cuts it short.
    Replace,
    /// Cuts it short if that one matters less, and gives way otherwise.
    IfLower,
    /// Waits for it to end.
    Queue,
}

/// One cue of a performance, within what the performance contract allows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cue {
    pub intent: Intent,
    pub at_ms: f64,
    pub intensity: f64,
    pub tempo: f64,
    pub fade_in_ms: f64,
    pub fade_out_ms: f64,
    pub interrupt: Interrupt,
    /// How much it matters against another (the contract's `cuePriorities`).
    pub priority: f64,
}

/// Shorter, her head reaching a pose is a jolt and not acting.
const MIN_FADE_IN: f64 = 0.22;
const MIN_FADE_OUT: f64 = 0.45;

impl Cue {
    /// How long it takes to come in, holds, and takes to go, in seconds.
    pub fn envelope(&self) -> [f64; 3] {
        let strength = ((self.intensity - 0.5) / 0.9).clamp(0.0, 1.0);
        // It starts at once, but a larger move of her body is not squeezed into a snap.
        let travel = if matches!(self.intent, Intent::Greet | Intent::Delight | Intent::Emphasize) {
            (1.0 + 0.5 * strength).sqrt()
        } else {
            1.0
        };
        [
            (self.fade_in_ms / 1000.0).max(MIN_FADE_IN * travel),
            (0.72 / self.tempo.clamp(0.5, 1.6)).max(0.24),
            (self.fade_out_ms / 1000.0).max(MIN_FADE_OUT * travel),
        ]
    }

    pub fn duration_ms(&self) -> f64 {
        let [fade_in, hold, fade_out] = self.envelope();
        ((fade_in + hold + fade_out) * 1000.0 + 0.5).floor()
    }
}

/// A cue in its place among the others of its performance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placed {
    pub cue: Cue,
    pub start_ms: f64,
    pub end_ms: f64,
}

/// `cues` laid out from `origin_ms`, in the order they start.
pub fn lay_out(cues: &[Cue], origin_ms: f64) -> Vec<Placed> {
    let mut ordered = cues.to_vec();
    ordered.sort_by(|a, b| a.at_ms.total_cmp(&b.at_ms));
    let mut placed: Vec<Placed> = Vec::new();
    for cue in ordered {
        let mut start_ms = origin_ms + cue.at_ms;
        if cue.interrupt == Interrupt::Queue {
            start_ms = placed.iter().fold(start_ms, |start, other| start.max(other.end_ms));
        } else {
            let gives_way = cue.interrupt == Interrupt::IfLower
                && playing(&placed, start_ms).is_some_and(|playing| cue.priority <= playing.priority);
            if gives_way {
                continue;
            }
            for other in &mut placed {
                let overlaps = other.start_ms <= start_ms && other.end_ms > start_ms;
                if overlaps && (cue.interrupt == Interrupt::Replace || other.cue.priority < cue.priority) {
                    other.end_ms = start_ms;
                }
            }
        }
        placed.push(Placed {
            cue,
            start_ms,
            end_ms: start_ms + cue.duration_ms(),
        });
    }
    placed.sort_by(|a, b| a.start_ms.total_cmp(&b.start_ms));
    placed
}

/// The cue that has her at `now_ms`.
fn playing(placed: &[Placed], now_ms: f64) -> Option<Cue> {
    let mut selected: Option<Cue> = None;
    for Placed { cue, start_ms, end_ms } in placed {
        if now_ms < *start_ms || now_ms >= *end_ms {
            continue;
        }
        let takes = match selected {
            None => true,
            Some(_) if cue.interrupt == Interrupt::Replace => true,
            Some(other) => cue.interrupt == Interrupt::IfLower && cue.priority > other.priority,
        };
        if takes {
            selected = Some(*cue);
        }
    }
    selected
}

impl Placed {
    /// When it passes each point: one cut short is gone by then, its stroke no later than its end.
    pub fn timing(&self) -> Timing {
        let [fade_in, _, fade_out] = self.cue.envelope();
        let stroke = self.end_ms.min(self.start_ms + fade_in * 1000.0);
        let preparation = (stroke - self.start_ms).max(0.0);
        let relax = stroke.max(self.end_ms - fade_out * 1000.0);
        Timing {
            start: self.start_ms.max(0.0),
            ready: (self.start_ms + preparation * 0.46).max(0.0),
            stroke_start: (self.start_ms + preparation * 0.72).max(0.0),
            stroke_peak: stroke.max(0.0),
            stroke_end: relax.min(stroke + 80.0).max(0.0),
            relax: Some(relax.max(0.0)),
            end: Some(self.end_ms.max(0.0)),
        }
    }
}
