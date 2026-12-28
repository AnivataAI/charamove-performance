//! Her small idle clips (`src/anime25drig/randomAction.ts`): a shift of her weight, a smile, a
//! tilt, a hum, a yawn. Whoever directs her picks each; this plays it through, hands one over to
//! the next, and lets go when something takes her over.

use crate::chance::Chance;
use crate::direction::IdlePicker;
use crate::ease::{mix, moment, smootherstep};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Clip {
    PostureShift,
    HeadDrift,
    ShoulderEase,
    SoftBlink,
    Smile,
    CuriousTilt,
    Ponder,
    Hum,
    Yawn,
    Wink,
}

/// The small feeling a clip is played with; the same move reads differently under each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IdleMood {
    Content,
    Relaxed,
    Curious,
    Pensive,
}

/// What a clip adds to her.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClipPose {
    pub angle_x: f64,
    pub angle_y: f64,
    pub angle_z: f64,
    pub body: f64,
    pub eye_x: f64,
    pub eye_y: f64,
    pub brow: f64,
    pub brow_tilt: f64,
    pub eye_open: f64,
    pub iris: f64,
    pub eye_smile: f64,
    pub eye_wide: f64,
    /// One eye closing: above 0 the one on the picture's left, below 0 the right.
    pub wink: f64,
    pub mouth_form: f64,
    pub mouth_open: f64,
    pub mouth_round: f64,
    pub arm_y: f64,
    pub arm_pos: f64,
    /// How much of her looking about, and of her breath, the clip leaves room for.
    pub ambient: f64,
}

impl ClipPose {
    pub const REST: ClipPose = ClipPose {
        angle_x: 0.0,
        angle_y: 0.0,
        angle_z: 0.0,
        body: 0.0,
        eye_x: 0.0,
        eye_y: 0.0,
        brow: 0.0,
        brow_tilt: 0.0,
        eye_open: 0.0,
        iris: 0.0,
        eye_smile: 0.0,
        eye_wide: 0.0,
        wink: 0.0,
        mouth_form: 0.0,
        mouth_open: 0.0,
        mouth_round: 0.0,
        arm_y: 0.0,
        arm_pos: 0.0,
        ambient: 1.0,
    };

    /// Every offset, `ambient` left out.
    fn offsets(&mut self) -> [&mut f64; 18] {
        [
            &mut self.angle_x,
            &mut self.angle_y,
            &mut self.angle_z,
            &mut self.body,
            &mut self.eye_x,
            &mut self.eye_y,
            &mut self.brow,
            &mut self.brow_tilt,
            &mut self.eye_open,
            &mut self.iris,
            &mut self.eye_smile,
            &mut self.eye_wide,
            &mut self.wink,
            &mut self.mouth_form,
            &mut self.mouth_open,
            &mut self.mouth_round,
            &mut self.arm_y,
            &mut self.arm_pos,
        ]
    }

    fn add_scaled(&mut self, mut other: ClipPose, amount: f64) {
        for (value, more) in self.offsets().into_iter().zip(other.offsets()) {
            *value += *more * amount;
        }
    }
}

impl Default for ClipPose {
    fn default() -> Self {
        ClipPose::REST
    }
}

const RELEASE: f64 = 0.38;
/// Seconds one clip takes to hand over to the next, by how much of it is left; not by either's length.
const HANDOFF: [f64; 2] = [0.28, 0.62];
/// About as far as most of a clip's offsets go: with this much of one left, all of it is.
const FULL_RESIDUE: f64 = 0.45;
/// Share of a clip's pose crept through while it is held; the rest is reached on entry.
const HELD_CREEP: f64 = 0.16;
/// How long the following part trails the leading one in a posture change; less in a short clip, so
/// that neither part's move is squeezed to a jolt.
const OVERLAP: f64 = 0.32;
const MAX_OVERLAP_SHARE: f64 = 0.14;

/// A clip under way.
#[derive(Debug, Clone, Copy)]
struct Playing {
    clip: Clip,
    at: f64,
    duration: f64,
    direction: f64,
    intensity: f64,
    mood: Option<IdleMood>,
    /// What the last one left, and how long it takes to go.
    from: ClipPose,
    handoff: f64,
}

#[derive(Debug, Clone)]
pub struct Clips<P> {
    picker: P,
    output: ClipPose,
    playing: Option<Playing>,
    /// Letting go, from what pose and when.
    release: Option<(ClipPose, f64)>,
    last: Option<Clip>,
    /// Whether clips may play; none before the first frame.
    available: Option<bool>,
    /// A live beat took her body, rather than idle life being off: it is waited for longer.
    displaced: bool,
    next: f64,
}

impl<P: IdlePicker> Clips<P> {
    pub fn new(picker: P) -> Self {
        Clips {
            picker,
            output: ClipPose::REST,
            playing: None,
            release: None,
            last: None,
            available: None,
            displaced: false,
            next: f64::INFINITY,
        }
    }

    /// What her clip adds at `seconds`: `enabled` while her idle life is on, `blocked` while
    /// something directed has her body.
    pub fn sample(&mut self, seconds: f64, enabled: bool, blocked: bool, chance: Chance) -> ClipPose {
        let now = moment(seconds);
        let available = enabled && !blocked;
        let was = *self.available.get_or_insert_with(|| {
            if available {
                self.next = now + self.picker.first_delay(chance);
            }
            available
        });
        self.available = Some(available);
        if !available {
            if let Some(playing) = self.playing.take() {
                self.release = Some((playing.pose(now), now));
            }
            self.displaced |= enabled;
            self.next = f64::INFINITY;
            self.let_go(now);
            return self.output;
        }
        if !was {
            self.next = now + self.picker.resume_delay(self.displaced, chance);
        }
        self.displaced = false;
        if self.release.is_some() {
            self.let_go(now);
        }
        if let Some(playing) = &self.playing {
            if now < playing.at + playing.duration {
                self.output = playing.pose(now);
                return self.output;
            }
            self.playing = None;
            self.output = ClipPose::REST;
        }
        if now >= self.next {
            self.release = None;
            let choice = self.picker.choose(self.last, chance);
            self.last = Some(choice.clip);
            self.next = now + choice.duration + choice.rest;
            let playing = Playing {
                clip: choice.clip,
                at: now,
                duration: choice.duration,
                direction: choice.direction,
                intensity: choice.intensity,
                mood: choice.mood,
                from: self.output,
                handoff: handoff(self.output),
            };
            self.output = playing.pose(now);
            self.playing = Some(playing);
        }
        self.output
    }

    /// The clip under way, and the feeling it is played with.
    pub fn playing(&self) -> Option<(Clip, Option<IdleMood>)> {
        self.playing.as_ref().map(|playing| (playing.clip, playing.mood))
    }

    fn let_go(&mut self, now: f64) {
        self.output = ClipPose::REST;
        let Some((from, at)) = self.release else { return };
        let progress = smootherstep((now - at) / RELEASE);
        if progress >= 1.0 {
            self.release = None;
            return;
        }
        self.output.add_scaled(from, 1.0 - progress);
        self.output.ambient = mix(from.ambient, 1.0, progress);
    }
}

/// A larger leftover pose needs longer to shed; a faint one is gone at once.
fn handoff(mut left: ClipPose) -> f64 {
    let peak = left
        .offsets()
        .into_iter()
        .fold(0.0_f64, |peak, value| peak.max(value.abs()));
    mix(HANDOFF[0], HANDOFF[1], (peak / FULL_RESIDUE).clamp(0.0, 1.0))
}

/// Enter, hold, leave. The hold is not a freeze: the pose keeps easing further into itself, so it
/// only comes to rest at the single moment it turns to leave.
fn staged(progress: f64, entered: f64, leaving: f64) -> f64 {
    let creep = 1.0 - HELD_CREEP + HELD_CREEP * smootherstep(progress / leaving);
    if progress < entered {
        smootherstep(progress / entered) * creep
    } else if progress <= leaving {
        creep
    } else {
        1.0 - smootherstep((progress - leaving) / (1.0 - leaving))
    }
}

impl Playing {
    fn pose(&self, now: f64) -> ClipPose {
        let progress = ((now - self.at) / self.duration).clamp(0.0, 1.0);
        let (d, i) = (self.direction, self.intensity);
        let motion = staged(progress, 0.2, 0.68);
        let face = staged(progress, 0.16, 0.7);
        let gesture = staged(progress, 0.24, 0.66);
        // In a posture change one part leads and the other follows it round a moment later, all the
        // way through, instead of both moving as one.
        let lag = (OVERLAP / self.duration).min(MAX_OVERLAP_SHARE);
        let leading = staged((progress / (1.0 - lag)).clamp(0.0, 1.0), 0.2, 0.68);
        let following = staged(((progress - lag) / (1.0 - lag)).clamp(0.0, 1.0), 0.2, 0.68);
        let rest = ClipPose::REST;
        let mut pose = match self.clip {
            // The body settles first; the head is carried round after it.
            Clip::PostureShift => ClipPose {
                angle_y: 0.1 * following * i,
                angle_z: d * 0.14 * following * i,
                body: d * 0.19 * leading * i,
                eye_open: -0.035 * face * i,
                ambient: 1.0 - 0.15 * motion,
                ..rest
            },
            // The head wanders off; the body answers it a moment later.
            Clip::HeadDrift => ClipPose {
                angle_x: d * 0.15 * leading * i,
                angle_y: -0.07 * leading * i,
                angle_z: d * 0.16 * leading * i,
                body: -d * 0.12 * following * i,
                eye_open: -0.025 * face * i,
                ambient: 1.0 - 0.18 * motion,
                ..rest
            },
            Clip::ShoulderEase => ClipPose {
                angle_x: d * 0.1 * following * i,
                angle_y: -0.075 * following * i,
                angle_z: -d * 0.13 * following * i,
                body: d * 0.22 * leading * i,
                eye_open: -0.035 * face * i,
                // Arms stay nearly still at idle; they are kept for speech.
                arm_y: 0.2 * gesture * i,
                arm_pos: -d * 0.18 * gesture * i,
                ambient: 1.0 - 0.18 * motion,
                ..rest
            },
            Clip::SoftBlink => ClipPose {
                angle_x: d * 0.02 * motion * i,
                angle_z: d * 0.04 * motion * i,
                body: -d * 0.025 * motion * i,
                eye_open: -0.18 * face * i,
                arm_y: 0.035 * gesture * i,
                ambient: 1.0 - 0.3 * motion,
                ..rest
            },
            // A closed-eye smile is a beat inside the clip, not the whole of it: the eyes smile
            // first, then close on the beat. Plain closed lids; squeezed >< eyes read as strain.
            Clip::Smile => ClipPose {
                angle_y: -0.06 * motion * i,
                angle_z: d * 0.12 * motion * i,
                body: d * 0.06 * motion * i,
                brow: 0.12 * face * i,
                eye_smile: face,
                eye_open: -0.95 * staged(progress, 0.28, 0.58),
                mouth_form: 0.5 * face * i,
                ambient: 1.0 - 0.25 * motion,
                ..rest
            },
            Clip::CuriousTilt => ClipPose {
                angle_x: d * 0.06 * motion * i,
                angle_y: 0.04 * motion * i,
                angle_z: d * 0.2 * motion * i,
                body: -d * 0.05 * motion * i,
                brow: 0.32 * face * i,
                eye_open: 0.06 * face * i,
                eye_wide: 0.45 * face * i,
                iris: 0.06 * face * i,
                mouth_round: 0.2 * face * i,
                mouth_open: 0.12 * face * i,
                ambient: 1.0 - 0.22 * motion,
                ..rest
            },
            Clip::Ponder => ClipPose {
                angle_x: d * 0.06 * motion * i,
                angle_y: -0.06 * motion * i,
                angle_z: -d * 0.14 * motion * i,
                eye_x: d * 0.45 * face * i,
                eye_y: -0.32 * face * i,
                brow: 0.2 * face * i,
                brow_tilt: -0.16 * face * i,
                eye_open: -0.1 * face * i,
                mouth_form: -0.14 * face * i,
                ambient: 1.0 - 0.4 * motion,
                ..rest
            },
            // Swaying to a tune only she hears.
            Clip::Hum => {
                let sway = (2.0 * std::f64::consts::PI * 1.5 * progress).sin();
                ClipPose {
                    angle_x: d * 0.04 * sway * motion * i,
                    angle_z: d * (0.05 + 0.08 * sway) * motion * i,
                    body: d * 0.06 * sway * motion * i,
                    brow: 0.04 * face * i,
                    eye_open: -0.12 * face * i,
                    eye_smile: 0.5 * face * i,
                    mouth_form: 0.32 * face * i,
                    ambient: 1.0 - 0.3 * motion,
                    ..rest
                }
            }
            // Both eyes smile; one closes on the beat, the head tipping toward it.
            Clip::Wink => ClipPose {
                angle_x: d * 0.05 * motion * i,
                angle_z: d * 0.12 * motion * i,
                brow: 0.1 * face * i,
                eye_smile: 0.7 * face,
                wink: d * 0.95 * staged(progress, 0.3, 0.6),
                mouth_form: 0.45 * face * i,
                ambient: 1.0 - 0.25 * motion,
                ..rest
            },
            Clip::Yawn => {
                let open = staged(progress, 0.3, 0.62);
                ClipPose {
                    angle_y: -0.1 * motion * i,
                    angle_z: d * 0.06 * motion * i,
                    brow: -0.08 * open,
                    eye_open: -0.6 * open,
                    mouth_open: 0.7 * open,
                    mouth_round: 0.45 * open,
                    arm_y: 0.12 * gesture * i,
                    ambient: 1.0 - 0.35 * motion,
                    ..rest
                }
            }
        };
        if let Some(mood) = self.mood {
            pose.add_scaled(mood.face(d), face * i);
        }
        // The clip already eases itself in: only what the last one left decays. Crossfading this one
        // too would square its rise and squeeze it into a late, sharp start.
        let handed = smootherstep((now - self.at) / self.handoff);
        if handed < 1.0 {
            pose.add_scaled(self.from, 1.0 - handed);
            pose.ambient += (self.from.ambient - 1.0) * (1.0 - handed);
        }
        pose
    }
}

impl IdleMood {
    /// Faint on purpose: a mood colours an idle move, it is not a performed expression. A pensive
    /// one looks to the clip's side, `direction`.
    fn face(self, direction: f64) -> ClipPose {
        let rest = ClipPose::REST;
        match self {
            IdleMood::Content => ClipPose {
                brow: 0.06,
                eye_open: -0.04,
                eye_smile: 0.4,
                mouth_form: 0.28,
                ..rest
            },
            IdleMood::Relaxed => ClipPose {
                brow: -0.04,
                eye_open: -0.2,
                eye_smile: 0.15,
                mouth_form: 0.12,
                ..rest
            },
            IdleMood::Curious => ClipPose {
                brow: 0.26,
                eye_open: 0.05,
                iris: 0.05,
                eye_wide: 0.3,
                mouth_open: 0.06,
                mouth_round: 0.14,
                ..rest
            },
            IdleMood::Pensive => ClipPose {
                brow: 0.16,
                brow_tilt: -0.14,
                eye_open: -0.1,
                iris: -0.03,
                eye_x: 0.35 * direction,
                eye_y: -0.28,
                mouth_form: -0.12,
                ..rest
            },
        }
    }
}
