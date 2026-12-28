//! What being touched does to her face and body (`src/anime25drig/touchExpression.ts`).

use crate::compose::{Acting, Pose};
use crate::quality::finite_or;

/// How she takes a touch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Reaction {
    Notice,
    Accept,
    Hesitate,
    Withdraw,
}

impl Reaction {
    pub const ALL: [Reaction; 4] = [
        Reaction::Notice,
        Reaction::Accept,
        Reaction::Hesitate,
        Reaction::Withdraw,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Reaction::Notice => "notice",
            Reaction::Accept => "accept",
            Reaction::Hesitate => "hesitate",
            Reaction::Withdraw => "withdraw",
        }
    }

    pub fn parse(name: &str) -> Option<Reaction> {
        Reaction::ALL.into_iter().find(|reaction| reaction.name() == name)
    }
}

/// Where on her a touch is and how it moves, each from -1 to 1 across and down her; and how much it
/// strokes her as one would hair, 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Contact {
    pub x: f64,
    pub y: f64,
    pub stroke_x: f64,
    pub stroke_y: f64,
    pub caress: f64,
}

/// What `reaction` asks of her, `amount` strong, to `contact`, `age` seconds after it began: her
/// eyes go to where it is, and her head leans with it or from it.
pub fn acting(reaction: Reaction, amount: f64, contact: &Contact, age: f64) -> Acting {
    let bound = |value: f64| finite_or(value, 0.0).clamp(-1.0, 1.0);
    let (x, y) = (bound(contact.x), bound(contact.y));
    let (stroke_x, stroke_y) = (bound(contact.stroke_x), bound(contact.stroke_y));
    let elapsed = finite_or(age, 0.0).max(0.0);
    // One orienting response settles; it neither loops nor grows.
    let settled = 1.0 - (-elapsed / 1.8).exp();
    let strength = amount * (1.0 - 0.25 * settled);
    let phrase = (elapsed - 0.12).max(0.0) / 0.38;
    let response = phrase * phrase * (2.0 - 2.0 * phrase).exp() * amount;
    let caress = bound(contact.caress).max(0.0) * amount;
    let toward = match reaction {
        Reaction::Withdraw => -1.0,
        Reaction::Hesitate => -0.4,
        Reaction::Notice | Reaction::Accept => 1.0,
    };
    let pose = Pose {
        eye_x: x * amount * (0.32 - 0.12 * settled),
        eye_y: -y * amount * (0.18 - 0.06 * settled),
        angle_z: toward * (x * 0.16 + stroke_x * 0.09) * strength,
        ..Pose::default()
    };
    match reaction {
        Reaction::Notice => Acting {
            pose: Pose {
                angle_y: (0.09 - y * 0.04) * strength,
                brow: 0.48 * strength,
                body: 0.08 * strength,
                ..pose
            },
            eye_open: -0.08 * amount,
            eye_wide: 0.45 * amount,
            ..Acting::default()
        },
        // Only accepting it does she soften into how it moves.
        Reaction::Accept => Acting {
            pose: Pose {
                angle_y: -stroke_y * (0.06 * strength + 0.08 * caress) + 0.12 * response,
                angle_z: pose.angle_z + stroke_x * 0.12 * caress,
                brow: -0.2 * strength - 0.08 * caress,
                body: 0.1 * strength + 0.04 * response + 0.08 * caress,
                ..pose
            },
            eye_open: -(0.46 + 0.16 * settled) * amount - 0.12 * caress,
            eye_smile: (0.45 + 0.2 * settled) * amount + 0.2 * caress,
            brow_tilt: -0.26 * amount - 0.1 * caress,
            ..Acting::default()
        },
        Reaction::Hesitate => Acting {
            pose: Pose {
                angle_y: -0.07 * response,
                angle_z: pose.angle_z - x * 0.08 * response,
                brow: 0.2 * amount,
                body: -0.08 * strength,
                ..pose
            },
            eye_open: -0.3 * amount,
            brow_tilt: -0.65 * amount,
            ..Acting::default()
        },
        Reaction::Withdraw => Acting {
            pose: Pose {
                angle_y: -0.15 * strength - 0.1 * response,
                brow: -0.25 * amount,
                body: -0.2 * strength - 0.05 * response,
                ..pose
            },
            eye_open: -0.24 * amount,
            brow_tilt: 0.8 * amount,
            ..Acting::default()
        },
    }
}
