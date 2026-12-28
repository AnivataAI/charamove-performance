//! What is left to chance: whoever runs her hands it in, each call the next number from 0 up to, never reaching, 1.

use std::ops::Range;

/// The next chance, from 0 to below 1 (`Math.random` on the web).
pub type Chance<'a> = &'a mut dyn FnMut() -> f64;

/// The next chance, below 1; a half for what is not a number.
pub fn unit(chance: Chance) -> f64 {
    let value = chance();
    if value.is_finite() {
        value.clamp(0.0, 1.0 - f64::EPSILON)
    } else {
        0.5
    }
}

/// A chance from `range`'s start to its end.
pub fn within(chance: Chance, range: Range<f64>) -> f64 {
    range.start + (range.end - range.start) * unit(chance)
}
