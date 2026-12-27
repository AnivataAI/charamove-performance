//! What a mouth shape asks of the face (`src/anime25drig/speechDriver.ts`).

use crate::Viseme;

/// The driver values a mouth sets, each 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Mouth {
    pub jaw: f64,
    pub wide: f64,
    pub round: f64,
    pub narrow: f64,
    pub seal: f64,
}

/// A mouth opened by loudness alone; shut without any.
pub fn loudness(energy: Option<f64>) -> Mouth {
    Mouth {
        jaw: unit(energy.unwrap_or(0.0)),
        ..Mouth::default()
    }
}

/// The mouth in the shape `viseme`, `amount` of the way; `openness` is the vowel's own opening
/// ([`crate::visemes::Cue::openness`]), 1 for its shape's usual one.
pub fn articulation(viseme: Viseme, amount: f64, openness: f64) -> Mouth {
    let amount = unit(amount);
    // A u keeps an o's jaw and an i an e's, whatever the text gives them of their own: the figure
    // shapes the lips only as far as the jaw opens, so a round or a spread mouth that opens less is
    // drawn as wide as shut lips, a slit for either.
    let opening = if openness.is_finite() {
        openness.clamp(0.0, 1.2)
    } else {
        1.0
    };
    let shut = Mouth::default();
    match viseme {
        Viseme::Rest => shut,
        Viseme::Closed => Mouth { seal: amount, ..shut },
        Viseme::Open => Mouth {
            jaw: 0.78 * amount * opening,
            ..shut
        },
        Viseme::Wide => Mouth {
            jaw: 0.54 * amount,
            wide: amount,
            ..shut
        },
        Viseme::Round => Mouth {
            jaw: 0.64 * amount,
            round: amount,
            ..shut
        },
        Viseme::Narrow => Mouth {
            jaw: 0.34 * amount * opening,
            narrow: amount,
            ..shut
        },
    }
}

fn unit(value: f64) -> f64 {
    // `+ 0.0`: JavaScript's `Math.max(0, -0)` is 0.
    if value.is_finite() {
        value.clamp(0.0, 1.0) + 0.0
    } else {
        0.0
    }
}
