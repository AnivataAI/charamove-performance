//! Her sticker faces acted out (`src/anime25drig/{stylizedExpressionMotion,expressionRegistry}.ts`):
//! angry, speechless, maniac, silly and lovestruck each come in on her brows first, then her eyes,
//! her mouth and last her head, and what is drawn with them pops in and lives: the anger mark
//! throbs, the sweat slides down, the hearts beat, the silly eyes roll.

use crate::compose::{Pose, StickerPose, Stickers};
use crate::ease::{mix, moment, smootherstep};

/// What is drawn with her sticker faces, as the player moves it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Symbols {
    pub anger_mark_scale: f64,
    pub anger_mark_offset_y: f64,
    pub anger_mark_rotation: f64,
    pub sweat_scale: f64,
    /// Across and down.
    pub sweat_offset: [f64; 2],
    pub sweat_rotation: f64,
    pub maniac_upper_mouth: f64,
    pub silly_eye_scale: f64,
    /// Her left and right iris, across and down.
    pub silly_iris: [[f64; 2]; 2],
    pub silly_mouth_open: f64,
    pub lovestruck_heart_scale: f64,
    pub lovestruck_face_scale: f64,
    pub lovestruck_drool_y: f64,
}

/// One frame of them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Acted {
    /// How far each has come in.
    pub faces: Stickers,
    pub pose: StickerPose,
    pub symbols: Symbols,
    /// How far each bobs her head.
    pub maniac_head: f64,
    pub silly_head: f64,
    pub lovestruck_head: f64,
    /// How much of her own looking about and idle clips is left.
    pub ambient: f64,
}

impl Default for Acted {
    fn default() -> Self {
        Acted {
            faces: Stickers::default(),
            pose: StickerPose::default(),
            symbols: Symbols::default(),
            maniac_head: 0.0,
            silly_head: 0.0,
            lovestruck_head: 0.0,
            ambient: 1.0,
        }
    }
}

/// Which faces show of those wanted: the most telling takes what it needs first.
fn exclusive(wanted: &Stickers) -> Stickers {
    let mut remaining = 1.0;
    let mut take = |wanted: f64| {
        let selected = wanted.clamp(0.0, 1.0) * remaining;
        remaining *= 1.0 - selected;
        selected
    };
    let maniac = take(wanted.maniac);
    let silly = take(wanted.silly);
    let lovestruck = take(wanted.lovestruck);
    let anger = take(wanted.anger);
    let speechless = take(wanted.speechless);
    Stickers {
        anger,
        speechless,
        maniac,
        silly,
        lovestruck,
    }
}

/// One face, coming in or going.
#[derive(Debug, Clone, Copy, Default)]
struct Shown {
    amount: f64,
    started: f64,
    active: bool,
}

impl Shown {
    /// Follows `wanted`, quicker in than out; true as it is wanted anew.
    fn follow(&mut self, wanted: f64, now: f64, dt: f64, rise: f64, fall: f64) -> bool {
        let active = wanted > 0.025;
        let anew = active && !self.active;
        if anew {
            self.started = now;
        }
        self.active = active;
        let rate = if wanted > self.amount { rise } else { fall };
        self.amount += (wanted - self.amount) * (1.0 - (-rate * dt).exp());
        anew
    }

    fn age(&self, now: f64) -> f64 {
        (now - self.started).max(0.0)
    }

    /// The part of it that comes in `delay` after it began, over `duration`.
    fn staged(&self, now: f64, delay: f64, duration: f64) -> f64 {
        if self.amount <= 0.0 {
            return 0.0;
        }
        self.amount * smootherstep((self.age(now) - delay) / duration)
    }

    /// A symbol popping in: a little past its size, then back.
    fn pop(&self, now: f64, delay: f64, duration: f64) -> f64 {
        const BACK: f64 = 1.70158;
        let age = self.age(now);
        if self.amount <= 0.0 || age <= delay {
            return 0.0;
        }
        let shifted = ((age - delay) / duration).clamp(0.0, 1.0) - 1.0;
        let overshoot = 1.0 + (BACK + 1.0) * shifted.powi(3) + BACK * shifted.powi(2);
        self.amount * overshoot.clamp(0.0, 1.08)
    }
}

/// Her sticker faces, over time.
#[derive(Debug, Clone, Default)]
pub struct Stylized {
    last: Option<f64>,
    anger: Shown,
    speechless: Shown,
    maniac: Shown,
    silly: Shown,
    lovestruck: Shown,
    /// Where in its loop her silly face began, a different place each time.
    silly_from: f64,
    silly_times: f64,
}

impl Stylized {
    /// Her at `seconds`, `wanted` being how far each face is asked for.
    pub fn sample(&mut self, seconds: f64, wanted: &Stickers) -> Acted {
        let now = moment(seconds);
        let dt = self.last.map_or(0.0, |last| (now - last).clamp(0.0, 0.05));
        self.last = Some(now);
        let wanted = exclusive(wanted);
        self.anger.follow(wanted.anger, now, dt, 9.5, 5.2);
        self.speechless.follow(wanted.speechless, now, dt, 7.8, 4.2);
        self.maniac.follow(wanted.maniac, now, dt, 8.6, 4.6);
        if self.silly.follow(wanted.silly, now, dt, 8.2, 4.4) {
            self.silly_from = (self.silly_times * SILLY_STRIDE) % 1.0;
            self.silly_times += 1.0;
        }
        self.lovestruck.follow(wanted.lovestruck, now, dt, 7.4, 3.8);
        let (anger, speechless, maniac) = (&self.anger, &self.speechless, &self.maniac);
        let (silly, lovestruck) = (&self.silly, &self.lovestruck);
        let wave = |rate: f64, phase: f64| (now * rate + phase).sin();

        let anger_brow = anger.staged(now, 0.0, 0.12);
        let anger_eyes = anger.staged(now, 0.045, 0.15);
        let anger_mouth = anger.staged(now, 0.09, 0.18);
        let anger_pose = anger.staged(now, 0.14, 0.22);
        let speechless_gaze = speechless.staged(now, 0.0, 0.14);
        let speechless_eyes = speechless.staged(now, 0.055, 0.2);
        let speechless_face = speechless.staged(now, 0.11, 0.22);
        let speechless_pose = speechless.staged(now, 0.18, 0.26);
        let maniac_gaze = maniac.staged(now, 0.0, 0.16);
        let maniac_mouth = maniac.staged(now, 0.055, 0.25);
        let maniac_pose = maniac.staged(now, 0.11, 0.28);
        let silly_face = silly.staged(now, 0.035, 0.2);
        let silly_pose = silly.staged(now, 0.13, 0.26);
        let love_eyes = lovestruck.staged(now, 0.04, 0.24);
        let love_face = lovestruck.staged(now, 0.12, 0.46);
        let love_pose = lovestruck.staged(now, 0.2, 0.38);

        let anger_tension = wave(6.1, 0.0) * 0.02 * anger_pose + wave(2.15, 0.8) * 0.009 * anger_pose;
        let speechless_drift = wave(1.35, 1.2) * speechless_pose;
        let maniac_wobble = wave(2.7, 0.3) * 0.035 * maniac_pose + wave(5.9, 1.1) * 0.012 * maniac_pose;
        let laughing = (now / 0.82 + 0.17) % 1.0;
        // Her head laughs with her mouth, a little behind it and further.
        let maniac_head = laugh((laughing + 0.94) % 1.0) * maniac_mouth * 2.0;
        let silly_age = silly.age(now);
        let rolling = (silly_age / SILLY_LOOP + self.silly_from) % 1.0;
        let silly_mouth = looped(rolling, &SILLY_MOUTH_OPEN);
        let love_age = lovestruck.age(now);
        let love_breath = (love_age * 1.7 + 0.4).sin();

        let pose = Pose {
            angle_x: 0.05 * anger_pose + wave(6.1, 0.7) * 0.012 * anger_pose
                - 0.035 * speechless_pose
                - (0.035 + wave(1.7, 0.2) * 0.012) * maniac_pose
                + 0.018 * silly_pose
                + 0.018 * love_pose,
            angle_y: 0.085 * anger_pose - 0.025 * speechless_pose - 0.055 * maniac_pose - maniac_head * 2.1
                + maniac_wobble * 0.35
                - 0.025 * silly_pose
                - 0.018 * love_pose,
            angle_z: anger_tension + 0.075 * speechless_pose - 0.12 * maniac_pose
                + maniac_wobble
                + (silly_age * 0.9).sin() * 0.018 * silly_pose
                + (love_age * 0.72).sin() * 0.014 * love_pose,
            body: 0.075 * anger_pose - 0.035 * speechless_pose + 0.045 * maniac_pose
                - 0.018 * silly_pose
                - 0.022 * love_pose,
            eye_x: -0.47 * speechless_gaze + (0.035 + wave(4.1, 0.0) * 0.025) * maniac_gaze,
            eye_y: 0.075 * speechless_gaze + (-0.73 + wave(3.7, 0.8) * 0.035) * maniac_gaze + 0.07 * love_eyes,
            brow: -0.31 * anger_brow - 0.13 * speechless_face
                + 0.12 * maniac_gaze
                + 0.075 * silly_face
                + 0.13 * love_face,
            ..Pose::default()
        };
        let pose = StickerPose {
            pose,
            brow_tilt: 0.72 * anger_brow - 0.24 * love_face,
            brow_tilt_l: 0.17 * speechless_face - 0.2 * maniac_gaze - 0.035 * silly_face,
            brow_tilt_r: -0.055 * speechless_face + 0.14 * maniac_gaze + 0.055 * silly_face,
            eye_open: -0.23 * anger_eyes - 0.39 * speechless_eyes + 0.055 * maniac_gaze - 0.44 * love_eyes,
            iris: -0.075 * anger_eyes - 0.025 * speechless_eyes - 0.39 * maniac_gaze + 0.025 * love_eyes,
            mouth_form: -0.74 * anger_mouth - 0.33 * speechless_face + 0.72 * maniac_mouth + 0.05 * love_face,
            mouth_open: 0.96 * maniac_mouth,
            mouth_cy: 0.065 * anger_mouth + 0.045 * speechless_face + 0.055 * maniac_mouth,
            mouth_cang: -0.075 * speechless_face,
            mouth_scale: -0.1 * anger_mouth - 0.1 * speechless_face + 0.018 * maniac_mouth,
            lovestruck_mouth_open: (0.4 + love_breath * 0.035) * love_face,
            lovestruck_mouth_round: 0.58 * love_face,
            lovestruck_mouth_scale: -0.035 * love_face,
        };

        let mark = anger.pop(now, 0.11, 0.2);
        let throb = 1.0 + wave(2.45, 0.25) * 0.08 + wave(4.9, 0.35).max(0.0).powi(5) * 0.055 + wave(1.15, 0.0) * 0.018;
        let sweat = speechless.pop(now, 0.16, 0.24);
        let (anger_age, sweat_age) = (anger.age(now), speechless.age(now));
        let symbols = Symbols {
            anger_mark_scale: mark * throb,
            anger_mark_offset_y: (-2.2 * (1.0 - smootherstep((anger_age / 0.28).min(1.0))) + wave(2.45, 0.25) * 0.7)
                * mark,
            anger_mark_rotation: (0.035 + wave(2.45, 0.55) * 0.018) * mark,
            sweat_scale: sweat,
            sweat_offset: [
                (1.4 * (1.0 - smootherstep((sweat_age / 0.4).min(1.0))) + speechless_drift * 0.25) * sweat,
                (2.6 * smootherstep((sweat_age / 0.7).min(1.0)) + speechless_drift * 0.45) * sweat,
            ],
            sweat_rotation: -0.035 * sweat,
            maniac_upper_mouth: laugh(laughing) * maniac_mouth,
            silly_eye_scale: silly.pop(now, 0.035, 0.2),
            silly_iris: SILLY_IRIS.map(|eye| eye.map(|keys| looped(rolling, &keys) * silly_face)),
            silly_mouth_open: silly_mouth * silly_face,
            lovestruck_heart_scale: lovestruck.pop(now, 0.075, 0.24) * (1.0 + love_breath * 0.07 * love_face),
            lovestruck_face_scale: lovestruck.pop(now, 0.14, 0.42) * (1.0 + love_breath * 0.007),
            lovestruck_drool_y: (0.7 + (love_age * 1.35 + 1.1).sin() * 0.32) * love_face,
        };

        Acted {
            faces: Stickers {
                anger: anger.amount,
                speechless: speechless.amount,
                maniac: maniac.amount,
                silly: silly.amount,
                lovestruck: lovestruck.amount,
            },
            pose,
            symbols,
            maniac_head,
            silly_head: ((silly_mouth - 0.2) * 0.48 + (silly_age * 2.1).sin() * 0.07) * silly_pose,
            lovestruck_head: love_breath * 0.12 * love_pose,
            ambient: (1.0
                - 0.2 * anger.amount
                - 0.62 * speechless.amount
                - 0.38 * maniac.amount
                - 0.72 * silly.amount
                - 0.55 * lovestruck.amount)
                .clamp(0.32, 1.0),
        }
    }
}

fn eased(from: f64, to: f64, progress: f64) -> f64 {
    mix(from, to, smootherstep(progress))
}

/// Her mouth through one maniac laugh.
fn laugh(phase: f64) -> f64 {
    if phase < 0.17 {
        eased(0.0, 0.027, phase / 0.17)
    } else if phase < 0.5 {
        eased(0.027, -0.007, (phase - 0.17) / 0.33)
    } else if phase < 0.72 {
        eased(-0.007, 0.008, (phase - 0.5) / 0.22)
    } else {
        eased(0.008, 0.0, (phase - 0.72) / 0.28)
    }
}

/// When in a loop, and where.
type Key = (f64, f64);

/// Eased from key to key.
fn looped(phase: f64, keys: &[Key]) -> f64 {
    let at = phase.clamp(0.0, 1.0);
    for pair in keys.windows(2) {
        let ((from, start), (to, end)) = (pair[0], pair[1]);
        if at <= to {
            return eased(start, end, (at - from) / (to - from).max(0.0001));
        }
    }
    keys.last().map_or(0.0, |key| key.1)
}

/// How long her silly face takes to go round, in seconds.
const SILLY_LOOP: f64 = 6.0;
const SILLY_STRIDE: f64 = 0.37;

/// Her left and right iris, across and down.
const SILLY_IRIS: [[[Key; 8]; 2]; 2] = [
    [
        [
            (0.0, 0.0),
            (0.12, 0.015),
            (0.28, 0.075),
            (0.43, 0.12),
            (0.58, 0.0825),
            (0.76, -0.06),
            (0.88, -0.0825),
            (1.0, 0.0),
        ],
        [
            (0.0, 0.0),
            (0.12, 0.01125),
            (0.28, 0.0825),
            (0.43, 0.1275),
            (0.58, 0.0825),
            (0.76, 0.0525),
            (0.88, 0.015),
            (1.0, 0.0),
        ],
    ],
    [
        [
            (0.0, 0.0),
            (0.12, -0.01125),
            (0.28, 0.03375),
            (0.43, 0.06375),
            (0.58, 0.01875),
            (0.76, -0.04125),
            (0.88, -0.03375),
            (1.0, 0.0),
        ],
        [
            (0.0, 0.0),
            (0.12, 0.0075),
            (0.28, 0.0525),
            (0.43, 0.07125),
            (0.58, -0.01125),
            (0.76, -0.03),
            (0.88, -0.015),
            (1.0, 0.0),
        ],
    ],
];

const SILLY_MOUTH_OPEN: [Key; 14] = [
    (0.0, 0.15),
    (0.08, 0.15),
    (0.14, 0.42),
    (0.21, 0.14),
    (0.31, 0.14),
    (0.37, 0.38),
    (0.44, 0.13),
    (0.58, 0.13),
    (0.64, 0.34),
    (0.71, 0.14),
    (0.78, 0.14),
    (0.85, 0.78),
    (0.94, 0.72),
    (1.0, 0.15),
];
