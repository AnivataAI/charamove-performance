//! Her looking about (`src/anime25drig/ambientMotion.ts`): whoever directs her says where the eyes
//! go, when, and in what manner; this moves them there, recruits the head (and, if the manner says,
//! its roll and the torso) as far as the look reaches, staggers the axes, and glides the rest of
//! the way over the hold.

use crate::chance::{Chance, within};
use crate::direction::{GlanceMoment, GlancePicker, TurnEdge};
use crate::ease::{MinimumJerk, moment};

/// Where a look has her, -1 to 1 each in rig space.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Look {
    pub angle_x: f64,
    /// Up is positive.
    pub angle_y: f64,
    pub angle_z: f64,
    pub body: f64,
    pub eye_x: f64,
    /// Down is positive, as in a look the picker gives: the other way from the head's.
    pub eye_y: f64,
}

/// How much of her head's turn and nod her eyes make up for, to stay where they look.
const HEAD_GAZE_SHARE: [f64; 2] = [0.62, 0.55];
/// Share of a look's travel glided through slowly over the hold that follows, so that a held look
/// keeps settling instead of parking dead still.
const GLIDE_SHARE: std::ops::Range<f64> = 0.1..0.16;
const SACCADE_FLOOR: f64 = 0.17;
const SACCADE_PER_UNIT: f64 = 0.05;

/// Turn, nod, roll and torso, in that order.
const AXES: usize = 4;

#[derive(Debug, Clone)]
pub struct Looks<P> {
    picker: P,
    gaze: [MinimumJerk; 2],
    head: [MinimumJerk; AXES],
    /// The slow remainder of each look, played across its whole hold.
    glide: [MinimumJerk; AXES],
    output: Look,
    /// Whether looks are on; none before the first frame.
    enabled: Option<bool>,
    next: f64,
    target: [f64; 2],
    speaking: bool,
    /// The turn edge the next look answers.
    turn: Option<TurnEdge>,
}

impl<P: GlancePicker> Looks<P> {
    pub fn new(picker: P) -> Self {
        Looks {
            picker,
            gaze: Default::default(),
            head: Default::default(),
            glide: Default::default(),
            output: Look::default(),
            enabled: None,
            next: f64::INFINITY,
            target: [0.0; 2],
            speaking: false,
            turn: None,
        }
    }

    /// Where her look is at `seconds`; her looking about eases home while not `enabled`.
    pub fn sample(&mut self, seconds: f64, enabled: bool, speaking: bool, chance: Chance) -> Look {
        let now = moment(seconds);
        if speaking != self.speaking && self.enabled == Some(true) && enabled {
            self.turn = Some(if speaking { TurnEdge::Start } else { TurnEdge::End });
            self.next = self.next.min(now + self.picker.turn_delay(speaking, chance));
        }
        self.speaking = speaking;
        let was = *self.enabled.get_or_insert_with(|| {
            if enabled {
                self.next = now + self.picker.first_delay(chance);
            }
            enabled
        });
        self.resolve(now);
        if enabled != was {
            self.enabled = Some(enabled);
            if enabled {
                self.next = now + self.picker.resume_delay(chance);
            } else {
                for gaze in &mut self.gaze {
                    gaze.retarget(now, 0.0, 0.35, 0.0);
                }
                for axis in 0..AXES {
                    let duration = if axis == 3 { 0.85 } else { 0.65 };
                    self.head[axis].retarget(now, 0.0, duration, 0.0);
                    self.glide[axis].retarget(now, 0.0, duration, 0.0);
                }
                self.next = f64::INFINITY;
            }
        }
        // Each look starts when it was due, not at the late frame that finds it.
        let mut steps = 0;
        while now >= self.next && steps < 8 {
            self.begin(self.next, chance);
            steps += 1;
        }
        if enabled && now >= self.next {
            self.next = now + self.picker.late_delay(chance);
        }
        self.resolve(now);
        self.output
    }

    /// Where her look is, or is on its way to, sideways: eyes and head together.
    pub fn look_x(&self) -> f64 {
        self.target[0]
    }

    fn begin(&mut self, now: f64, chance: Chance) {
        self.resolve(now);
        let moment = GlanceMoment {
            turn: self.turn.take(),
            speaking: self.speaking,
            gaze_x: self.target[0],
            gaze_y: self.target[1],
        };
        let choice = self.picker.choose(&moment, chance);
        let [gaze_x, gaze_y] = [choice.gaze_x, choice.gaze_y];
        self.target = [gaze_x, gaze_y];
        let manner = choice.manner;
        let from = self.output;

        let recruitment = smoothstep((gaze_x.hypot(gaze_y * 0.8) - 0.12) / 0.8);
        let head_share = (0.22 + 0.72 * recruitment) * within(chance, 0.86..1.0);
        let x = gaze_x * head_share * manner.turn_share;
        let y = -gaze_y * (0.35 + 0.5 * recruitment);
        let head_travel = (x - from.angle_x).hypot(y - from.angle_y);
        let eye_travel = (gaze_x - self.gaze[0].value).hypot(gaze_y - self.gaze[1].value);
        let eye_duration = SACCADE_FLOOR + eye_travel.min(1.8) * SACCADE_PER_UNIT;
        let head_duration = (0.36 + head_travel.sqrt() * within(chance, 0.42..0.6)) * manner.pace;
        let latency = within(chance, 0.045..0.13);
        self.gaze[0].retarget(now, gaze_x, eye_duration, 0.0);
        self.gaze[1].retarget(now, gaze_y, eye_duration, 0.0);
        let share = within(chance, GLIDE_SHARE);
        let mut glides = [
            Some((x - from.angle_x) * share),
            Some((y - from.angle_y) * share),
            None,
            None,
        ];
        // The axes do not start and stop together: the turn leads, the nod comes a touch later and
        // slower, the tilt later still, and the torso last.
        let pitch_lag = within(chance, 0.04..0.12);
        let roll_lag = within(chance, 0.12..0.26);
        let lags = [
            latency,
            latency + pitch_lag,
            latency + roll_lag,
            latency + roll_lag + 0.06,
        ];
        let mut set_off = |axis: usize, to: f64, glide: f64, duration: f64| {
            self.head[axis].retarget(now, (to - glide).clamp(-1.0, 1.0), duration, lags[axis]);
        };
        set_off(0, x, (x - from.angle_x) * share, head_duration);
        set_off(1, y, (y - from.angle_y) * share, head_duration * 1.12);
        let mut torso_duration = 0.0;
        if manner.roll_and_torso {
            let fresh = within(chance, -0.34..0.34) * manner.roll_scale;
            let (walk, reach) = (manner.roll_walk, manner.roll_reach);
            let roll = ((from.angle_z + x * 0.09) * walk + fresh * (1.0 - walk * walk).sqrt())
                .min(reach)
                .max(-reach)
                - x * 0.09;
            let glide = (roll - from.angle_z) * share;
            glides[2] = Some(glide);
            set_off(2, roll, glide, head_duration * manner.roll_pace);
            // The torso's larger travel gets its time instead of being accelerated to catch up.
            let torso =
                x * within(chance, 0.3 + recruitment * 0.3..0.5 + recruitment * 0.22) + within(chance, -0.07..0.07);
            torso_duration = (head_duration * 1.3).max(0.5 + (torso - from.body).abs().sqrt() * 0.8);
            let glide = (torso - from.body) * share;
            glides[3] = Some(glide);
            set_off(3, torso, glide, torso_duration);
        }
        let hold = self.picker.hold(&moment, &choice, chance);
        let arrived = (head_duration * 1.12 + latency + pitch_lag)
            .max(if manner.wait_for_roll {
                head_duration * 1.35 + latency + roll_lag
            } else {
                0.0
            })
            .max(if manner.wait_for_torso {
                torso_duration + latency + roll_lag + 0.06
            } else {
                0.0
            })
            .max(eye_duration);
        self.next = now + arrived + hold;
        // The remainder outlasts the look, so it is still settling when the next look takes over
        // from it and the head never parks.
        let duration = (self.next - now) * 1.3;
        for (axis, glide) in glides.into_iter().enumerate() {
            if let Some(glide) = glide {
                self.glide[axis].retarget(now, glide, duration, lags[axis]);
            }
        }
    }

    fn resolve(&mut self, now: f64) {
        let [angle_x, angle_y, angle_z, body] =
            std::array::from_fn(|axis| (self.head[axis].sample(now) + self.glide[axis].sample(now)).clamp(-1.0, 1.0));
        self.output = Look {
            angle_x,
            angle_y,
            angle_z,
            body,
            eye_x: (self.gaze[0].sample(now) - angle_x * HEAD_GAZE_SHARE[0]).clamp(-1.0, 1.0),
            eye_y: (self.gaze[1].sample(now) + angle_y * HEAD_GAZE_SHARE[1]).clamp(-1.0, 1.0),
        };
    }
}

fn smoothstep(value: f64) -> f64 {
    let u = value.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}
