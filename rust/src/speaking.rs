//! What her voice's beats do to her face, head and arms (`src/anime25drig/speechExpression.ts`):
//! her brow lifts with a stress, her head nods just after it, an arm beats along, and a gesture
//! takes over from the plain beat.

use crate::beats::Gestures;
use crate::ease::{moment, smootherstep};
use crate::prosody::{Delivery, Prosody};
use crate::quality::{Quality, finite_or};

/// How long a stress takes to lift her brow and to let it down, in seconds.
const BROW: (f64, f64) = (0.13, 0.2);
/// Her head comes this much after it.
const HEAD_DELAY: f64 = 0.09;
const HEAD: (f64, f64) = (0.19, 0.22);
/// A beat of the hand lands with the stressed syllable; an arm is heavier, so it rises and settles
/// more slowly.
const ARM: (f64, f64) = (0.16, 0.34);
/// A full beat lifts the arms this much: enough for one arm to lead it.
const ARM_LIFT: f64 = 0.15;
/// How far a stress nods her head.
const NOD: f64 = 0.45;
/// She sets off this much before a planned stress.
const AHEAD: f64 = 0.065;
const RELEASE_RATE: f64 = 6.2;
const ARM_RELEASE_RATE: f64 = 4.2;
/// A laughing line smiles this much, held steady through the laugh.
const LAUGH_SMILE: f64 = 0.55;

/// What speaking adds to her pose, in the web's driver units.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Offset {
    pub brow: f64,
    pub eye_open: f64,
    pub head_pitch: f64,
    pub head_roll: f64,
    pub body: f64,
    pub arm_y: f64,
    pub arm_pos: f64,
}

/// What of her voice she moves to now.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Voice {
    /// She is speaking.
    pub active: bool,
    /// How loud she sounds, 0 to 1; none while there is no sound to go by.
    pub energy: Option<f64>,
    /// How far into its phrases her line has her, and its own stresses on her brow and head.
    pub phrase: f64,
    pub brow: f64,
    pub head: f64,
    pub quality: Quality,
    pub gestures: Gestures,
}

#[derive(Debug, Clone, Copy)]
struct Stress {
    at: f64,
    intensity: f64,
}

/// Her pose as she speaks.
#[derive(Debug, Clone)]
pub struct Speaking {
    /// The smile a laugh puts on her face as she says it, 0 to 1: her eyes and the corners of her
    /// mouth, which her words' shapes leave free.
    pub smile: f64,
    /// The plain beats, settled into; none before the first frame.
    plain: Option<Offset>,
    previous_energy: f64,
    stressed_at: f64,
    intensity: f64,
    /// A loud moment makes no stress of its own before this.
    next_stress: f64,
    last: Option<f64>,
    planned: Vec<Stress>,
    next_planned: usize,
    planned_until: f64,
    previous_head: f64,
    /// Which side she leads to; each beat of her head changes it.
    side: f64,
}

impl Default for Speaking {
    fn default() -> Self {
        Speaking {
            smile: 0.0,
            plain: None,
            previous_energy: 0.0,
            stressed_at: f64::NEG_INFINITY,
            intensity: 1.0,
            next_stress: 0.0,
            last: None,
            planned: Vec::new(),
            next_planned: 0,
            planned_until: f64::NEG_INFINITY,
            previous_head: 0.0,
            side: 1.0,
        }
    }
}

impl Speaking {
    /// The line she says from now, `now_ms` on the wall clock being `seconds` on the player's; none
    /// for no plan.
    pub fn set_prosody(&mut self, prosody: Option<&Prosody>, seconds: f64, now_ms: f64) {
        self.forget_plan();
        let Some(prosody) = prosody else { return };
        let origin = seconds - (now_ms - prosody.started_ms).max(0.0) / 1000.0;
        // What was decided to pass has no beat to be seen, though the line keeps it.
        let shown = prosody
            .accents
            .iter()
            .filter(|accent| accent.delivery != Delivery::None);
        self.planned.extend(shown.map(|accent| Stress {
            at: origin + accent.offset_ms / 1000.0,
            intensity: unit(accent.intensity),
        }));
        self.planned_until = origin + prosody.duration_ms / 1000.0;
        self.next_planned = self
            .planned
            .iter()
            .take_while(|stress| stress.at < seconds - 0.2)
            .count();
    }

    fn forget_plan(&mut self) {
        self.planned.clear();
        self.next_planned = 0;
        self.planned_until = f64::NEG_INFINITY;
    }

    pub fn sample(&mut self, seconds: f64, voice: &Voice) -> Offset {
        let now = moment(seconds);
        let dt = self.last.map_or(0.0, |last| (now - last).clamp(0.0, 0.05));
        self.last = Some(now);
        self.stress(now, voice);

        let elapsed = now - self.stressed_at;
        let beat = |delay: f64, (attack, release): (f64, f64)| {
            if voice.active {
                pulse(elapsed - delay, attack, release) * self.intensity
            } else {
                0.0
            }
        };
        let (brow, head, arm) = (beat(0.0, BROW), beat(HEAD_DELAY, HEAD), beat(0.0, ARM));
        let sounding = match voice.energy {
            Some(energy) if voice.active => 0.22 + 0.78 * smootherstep((unit(energy) - 0.05) / 0.55),
            _ => 0.0,
        };
        let head = unit(voice.head.max(head));
        if head > 0.12 && self.previous_head <= 0.12 {
            self.side = -self.side;
        }
        self.previous_head = head;
        let target = plain(
            unit(voice.phrase.max(sounding)),
            unit(voice.brow.max(brow)),
            head,
            unit(voice.head.max(arm)),
            now,
            self.side,
            &voice.quality,
        );
        let rate = response(&voice.quality);
        let settled = self.plain.map_or(target, |from| Offset {
            brow: release(from.brow, target.brow, dt, RELEASE_RATE * rate),
            eye_open: release(from.eye_open, target.eye_open, dt, RELEASE_RATE * rate),
            head_pitch: release(from.head_pitch, target.head_pitch, dt, RELEASE_RATE * rate),
            head_roll: follow(from.head_roll, target.head_roll, dt, 5.2 * rate),
            body: follow(from.body, target.body, dt, 4.2 * rate),
            arm_y: release(from.arm_y, target.arm_y, dt, ARM_RELEASE_RATE * rate),
            arm_pos: follow(from.arm_pos, target.arm_pos, dt, ARM_RELEASE_RATE * rate),
        });
        self.plain = Some(settled);
        self.smile = (voice.gestures.laugh * LAUGH_SMILE).min(1.0);
        gestured(&settled, &voice.gestures, self.side)
    }

    /// Sets off the next stress: a planned one, or past the plan one her voice's loudness makes.
    fn stress(&mut self, now: f64, voice: &Voice) {
        if !voice.active {
            self.forget_plan();
            self.previous_energy = 0.0;
            self.stressed_at = f64::NEG_INFINITY;
            self.next_stress = now;
            self.previous_head = 0.0;
            return;
        }
        if let Some(stress) = self.planned.get(self.next_planned)
            && now >= stress.at - AHEAD
        {
            self.stressed_at = stress.at - AHEAD;
            self.intensity = stress.intensity;
            self.next_planned += 1;
        }
        let Some(energy) = voice.energy.map(unit) else { return };
        if now > self.planned_until && energy >= 0.58 && self.previous_energy < 0.46 && now >= self.next_stress {
            self.stressed_at = now;
            self.intensity = 1.0;
            self.next_stress = now + 0.48;
        }
        self.previous_energy = energy;
    }
}

/// Her pose at a plain beat, and between them.
fn plain(phrase: f64, brow: f64, head: f64, arm: f64, now: f64, side: f64, quality: &Quality) -> Offset {
    let tempo = relative(quality.tempo, 1.0, 0.72);
    let density = relative(quality.density, 0.8, 0.18);
    let directness = relative(quality.directness, 0.72, -0.22);
    let asymmetry = relative(quality.asymmetry, 0.2, 0.24);
    let rebound = relative(quality.rebound, 0.35, 0.18);
    let time = now * tempo * density;
    let drift = (time * 1.17 + 0.6).sin() * 0.62 + (time * 0.43 + 2.1).sin() * 0.38;
    let carry = (time * 0.71 + 2.4).sin() * 0.7 + (time * 0.31 + 0.1).sin() * 0.3;
    Offset {
        brow: (0.025 * phrase + 0.07 * brow) * density,
        eye_open: -0.018 * phrase + 0.014 * brow,
        head_pitch: (NOD * head) / directness,
        head_roll: (0.075 * phrase * drift * directness + 0.09 * head * side * rebound) * asymmetry,
        body: (0.22 * phrase * carry * directness + 0.2 * head * side * rebound) * density,
        // Beats are her hands' only part in plain speech: between them they rest.
        arm_y: ARM_LIFT * arm * density,
        arm_pos: 0.0,
    }
}

/// `plain` as far as no gesture has taken over, and the gestures. Their shares are eased already, and
/// are not put into what the plain beats settle from.
fn gestured(plain: &Offset, gestures: &Gestures, side: f64) -> Offset {
    let Gestures {
        question,
        contrast,
        laugh,
        laugh_pulse: pulse,
        hesitate,
        tease,
        check_in,
    } = *gestures;
    let rest = 1.0 - (question + contrast + laugh + hesitate + tease + check_in).min(1.0);
    Offset {
        brow: plain.brow * rest
            + question * 0.1
            + contrast * 0.055
            + laugh * 0.035
            + hesitate * 0.025
            + tease * 0.065
            + check_in * 0.055,
        eye_open: plain.eye_open * rest + question * 0.025 - laugh * 0.14 - hesitate * 0.03 - tease * 0.06
            + check_in * 0.025,
        head_pitch: plain.head_pitch * rest - question * 0.085
            + contrast * 0.07
            + laugh * 0.035
            + pulse * 0.09
            + hesitate * 0.045
            - tease * 0.065
            + check_in * 0.055,
        head_roll: plain.head_roll * rest + question * 0.19 - contrast * 0.16 + laugh * 0.07 - hesitate * 0.1
            + tease * 0.14
            + check_in * 0.035,
        body: plain.body * rest + question * 0.16 - contrast * 0.28 + pulse * 0.23 - hesitate * 0.1
            + tease * 0.18
            + check_in * 0.15,
        // A question offers a hand, a check-in half of one; a contrast sets something aside;
        // hesitation draws the arms in. One arm leads each.
        arm_y: plain.arm_y * rest + question * 0.26 + contrast * 0.1 + laugh * 0.06 + pulse * 0.1 - hesitate * 0.08
            + tease * 0.06
            + check_in * 0.16,
        arm_pos: plain.arm_pos * rest + (contrast * 0.22 + tease * 0.1) * side,
    }
}

/// A rise and fall from `elapsed` 0.
pub(crate) fn pulse(elapsed: f64, attack: f64, release: f64) -> f64 {
    if !elapsed.is_finite() || elapsed < 0.0 {
        0.0
    } else if elapsed < attack {
        smootherstep(elapsed / attack)
    } else if elapsed < attack + release {
        1.0 - smootherstep((elapsed - attack) / release)
    } else {
        0.0
    }
}

/// Out at once, back at its rate.
fn release(from: f64, to: f64, dt: f64, rate: f64) -> f64 {
    if to.abs() >= from.abs() - 1e-6 {
        to
    } else {
        follow(from, to, dt, rate)
    }
}

fn follow(from: f64, to: f64, dt: f64, rate: f64) -> f64 {
    from + (to - from) * (1.0 - (-rate * dt).exp())
}

fn response(quality: &Quality) -> f64 {
    let tempo = relative(quality.tempo, 1.0, 0.72);
    let directness = relative(quality.directness, 0.72, 0.22);
    let fluidity = relative(quality.fluidity, 0.8, 0.28);
    ((tempo * directness) / fluidity).clamp(0.65, 1.45)
}

fn relative(value: f64, usual: f64, influence: f64) -> f64 {
    (1.0 + (finite_or(value, usual) - usual) * influence).clamp(0.65, 1.4)
}

fn unit(value: f64) -> f64 {
    finite_or(value, 0.0).clamp(0.0, 1.0)
}
