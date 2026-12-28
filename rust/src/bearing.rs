//! How she bears herself between performances: what her mood, or the last performance, leaves on her
//! face and in how she holds herself (`src/anime25drig/{performanceExpressionApply,performanceMotion}.ts`).

use crate::compose::{Acting, Pose};

/// What her face says at rest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Expression {
    Withdrawn,
    Subdued,
    #[default]
    Steady,
    Warm,
    Tense,
}

impl Expression {
    pub const ALL: [Expression; 5] = [
        Expression::Withdrawn,
        Expression::Subdued,
        Expression::Steady,
        Expression::Warm,
        Expression::Tense,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Expression::Withdrawn => "withdrawn",
            Expression::Subdued => "subdued",
            Expression::Steady => "steady",
            Expression::Warm => "warm",
            Expression::Tense => "tense",
        }
    }

    pub fn parse(name: &str) -> Option<Expression> {
        Expression::ALL.into_iter().find(|expression| expression.name() == name)
    }
}

/// How she holds her body and arms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Posture {
    Closed,
    #[default]
    Neutral,
    Open,
}

impl Posture {
    pub const ALL: [Posture; 3] = [Posture::Closed, Posture::Neutral, Posture::Open];

    pub fn name(self) -> &'static str {
        match self {
            Posture::Closed => "closed",
            Posture::Neutral => "neutral",
            Posture::Open => "open",
        }
    }

    pub fn parse(name: &str) -> Option<Posture> {
        Posture::ALL.into_iter().find(|posture| posture.name() == name)
    }
}

/// The band her mood is in (the contract's `moodBand`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Band {
    Floor,
    Sad,
    Tense,
    Calm,
    Excited,
}

impl Band {
    /// Of a `mood` and how roused she is, each of 100.
    pub fn of(mood: f64, arousal: f64) -> Band {
        let roused = arousal >= 55.0;
        if mood <= 10.0 {
            Band::Floor
        } else if mood < 55.0 {
            if roused { Band::Tense } else { Band::Sad }
        } else if roused {
            Band::Excited
        } else {
            Band::Calm
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Band::Floor => "floor",
            Band::Sad => "sad",
            Band::Tense => "tense",
            Band::Calm => "calm",
            Band::Excited => "excited",
        }
    }
}

/// How she bears herself, and with how much energy.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bearing {
    pub expression: Expression,
    pub posture: Posture,
    /// 1 is her usual.
    pub energy: f64,
}

impl Default for Bearing {
    fn default() -> Self {
        Bearing {
            expression: Expression::Steady,
            posture: Posture::Neutral,
            energy: 1.0,
        }
    }
}

/// How her hair moves with her energy: how far it sways of what it does as drawn, and how softly.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hair {
    pub sway: f64,
    pub soft: f64,
}

impl Default for Hair {
    /// Bearing herself no way at all.
    fn default() -> Self {
        Hair { sway: 1.0, soft: 2.0 }
    }
}

impl Bearing {
    fn held_energy(&self) -> f64 {
        self.energy.clamp(0.2, 1.4)
    }

    /// What it asks of her, off how she is drawn.
    pub fn acting(&self) -> Acting {
        let (brow, brow_tilt, eye_open, mouth_form, iris) = match self.expression {
            Expression::Withdrawn => (0.18, -0.92, -0.4, -0.82, -0.075),
            Expression::Subdued => (0.12, -0.66, -0.26, -0.55, -0.04),
            // Her eyes open no further than drawn.
            Expression::Tense => (-0.56, 0.82, -0.08, -0.48, -0.1),
            Expression::Steady => (0.0, 0.0, 0.0, 0.0, 0.0),
            Expression::Warm => (0.12, 0.0, 0.0, 0.3, 0.015),
        };
        let (body, arm_y) = match self.posture {
            Posture::Closed => (-0.16, -0.14),
            Posture::Neutral => (0.0, 0.0),
            Posture::Open => (0.12, 0.16),
        };
        let carry = 0.72 + self.held_energy() * 0.36;
        Acting {
            pose: Pose {
                brow,
                body: body * carry,
                arm_y: arm_y * carry,
                ..Pose::default()
            },
            brow_tilt,
            eye_open,
            mouth_form,
            iris,
            // Warmth shows in the eyes as much as the mouth.
            eye_smile: if self.expression == Expression::Warm { 0.3 } else { 0.0 },
            ..Acting::default()
        }
    }

    pub fn hair(&self) -> Hair {
        let energy = self.held_energy();
        Hair {
            sway: 0.7 + energy * 0.3,
            soft: 1.3 + energy * 0.6,
        }
    }
}
