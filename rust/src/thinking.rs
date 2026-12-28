//! Her thinking pose and the moves between (`src/anime25drig/thinkingMotion.ts`): whoever directs
//! her says when it shifts and to what pose; this eases into it, eyes first, then the head, then
//! the face, each over a time of its own.

use crate::chance::{Chance, within};
use crate::direction::ThinkingPicker;
use crate::ease::{mix, moment, smootherstep};

/// What thinking adds to her pose.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ThinkingPose {
    pub angle_x: f64,
    pub angle_y: f64,
    pub angle_z: f64,
    pub eye_x: f64,
    pub eye_y: f64,
    pub brow: f64,
    pub mouth_cy: f64,
    pub mouth_cang: f64,
    pub mouth_scale: f64,
}

/// How long each part takes, and how long the head and the face wait for the eyes.
#[derive(Debug, Clone, Copy)]
struct Timing {
    eye: f64,
    head_delay: f64,
    head: f64,
    face_delay: f64,
    face: f64,
}

const LETTING_GO: Timing = Timing {
    eye: 0.24,
    head_delay: 0.04,
    head: 0.48,
    face_delay: 0.0,
    face: 0.36,
};

#[derive(Debug, Clone)]
pub struct Thinking<P> {
    picker: P,
    from: ThinkingPose,
    to: ThinkingPose,
    output: ThinkingPose,
    /// Whether she is thinking; none before the first frame.
    enabled: Option<bool>,
    since: f64,
    timing: Timing,
    next: f64,
}

impl<P: ThinkingPicker> Thinking<P> {
    pub fn new(picker: P) -> Self {
        Thinking {
            picker,
            from: ThinkingPose::default(),
            to: ThinkingPose::default(),
            output: ThinkingPose::default(),
            enabled: None,
            since: 0.0,
            timing: LETTING_GO,
            next: f64::INFINITY,
        }
    }

    /// Her pose at `seconds`; `gaze` is where her eyes are aimed without it. It lets go while not `enabled`.
    pub fn sample(&mut self, seconds: f64, enabled: bool, gaze: [f64; 2], chance: Chance) -> ThinkingPose {
        let now = moment(seconds);
        let was = *self.enabled.get_or_insert_with(|| {
            if enabled {
                self.next = now + self.picker.start(now, chance);
            }
            enabled
        });
        self.resolve(now);
        if enabled != was {
            self.enabled = Some(enabled);
            if enabled {
                self.next = now + self.picker.start(now, chance);
            } else {
                self.begin(now, ThinkingPose::default(), LETTING_GO);
                self.next = f64::INFINITY;
            }
        }
        if enabled && now >= self.next {
            // A delayed frame starts from the displayed pose, not an already elapsed transition.
            self.shift(if now - self.next > 0.1 { now } else { self.next }, gaze, chance);
            self.resolve(now);
        }
        self.output
    }

    fn shift(&mut self, now: f64, gaze: [f64; 2], chance: Chance) {
        let shift = self.picker.shift(now, &self.output, gaze, chance);
        let eye = within(chance, 0.28..0.38);
        let head_delay = within(chance, 0.09..0.15);
        let head = within(chance, 0.95..1.25);
        let face_delay = head_delay + within(chance, 0.04..0.1);
        let face = within(chance, 0.48..0.7);
        self.begin(
            now,
            shift.pose,
            Timing {
                eye,
                head_delay,
                head,
                face_delay,
                face,
            },
        );
        let settled = eye.max(head_delay + head).max(face_delay + face);
        self.next = now + (if shift.check_in { eye } else { settled } + self.picker.hold(&shift, chance));
    }

    fn begin(&mut self, now: f64, target: ThinkingPose, timing: Timing) {
        (self.from, self.to) = (self.output, target);
        (self.since, self.timing) = (now, timing);
    }

    fn resolve(&mut self, now: f64) {
        let elapsed = (now - self.since).max(0.0);
        let Timing {
            eye,
            head_delay,
            head,
            face_delay,
            face,
        } = self.timing;
        let eye_x = smootherstep(elapsed / eye);
        let eye_y = smootherstep((elapsed - 0.015) / (eye * 1.08));
        let turn = settling((elapsed - head_delay) / head);
        let nod = settling((elapsed - head_delay - 0.035) / (head * 1.08));
        let brow = smootherstep((elapsed - face_delay) / face);
        let mouth = smootherstep(
            ((elapsed - face_delay - 0.08) / (face * 1.25))
                .clamp(0.0, 1.0)
                .powf(1.15),
        );
        let (from, to) = (self.from, self.to);
        self.output = ThinkingPose {
            angle_x: mix(from.angle_x, to.angle_x, turn),
            angle_y: mix(from.angle_y, to.angle_y, nod),
            angle_z: mix(from.angle_z, to.angle_z, turn),
            eye_x: mix(from.eye_x, to.eye_x, eye_x),
            eye_y: mix(from.eye_y, to.eye_y, eye_y),
            brow: mix(from.brow, to.brow, brow),
            mouth_cy: mix(from.mouth_cy, to.mouth_cy, mouth),
            mouth_cang: mix(from.mouth_cang, to.mouth_cang, mouth),
            mouth_scale: mix(from.mouth_scale, to.mouth_scale, mouth),
        };
    }
}

/// A head that turns, slightly passes and settles.
fn settling(value: f64) -> f64 {
    let u = value.clamp(0.0, 1.0);
    if u == 0.0 || u == 1.0 {
        return u;
    }
    let (decay, rate) = (5.2_f64, 4.4_f64);
    let after = |u: f64| 1.0 - (-decay * u).exp() * ((rate * u).cos() + (decay / rate) * (rate * u).sin());
    after(u) / after(1.0)
}
