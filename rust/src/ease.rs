//! The curves her idle moves travel by.

/// Smooth to its second derivative at both ends, 0 to 1.
pub fn smootherstep(value: f64) -> f64 {
    let u = value.clamp(0.0, 1.0);
    u * u * u * (u * (u * 6.0 - 15.0) + 10.0)
}

pub(crate) fn mix(from: f64, to: f64, amount: f64) -> f64 {
    from + (to - from) * amount
}

/// A moment on her clock: never before its start.
pub(crate) fn moment(seconds: f64) -> f64 {
    if seconds.is_finite() { seconds.max(0.0) } else { 0.0 }
}

/// A move that keeps its place, speed and acceleration when it is sent somewhere else half way
/// (`src/math/minimumJerk.ts`).
#[derive(Debug, Clone, Copy)]
pub struct MinimumJerk {
    pub value: f64,
    velocity: f64,
    acceleration: f64,
    start: f64,
    duration: f64,
    target: f64,
    c: [f64; 6],
}

impl Default for MinimumJerk {
    fn default() -> Self {
        MinimumJerk {
            value: 0.0,
            velocity: 0.0,
            acceleration: 0.0,
            start: 0.0,
            duration: 1.0,
            target: 0.0,
            c: [0.0; 6],
        }
    }
}

impl MinimumJerk {
    /// Sets off at `now` for `target`, to be there `duration` seconds on. `delay` holds off a move
    /// from rest only: one under way cannot stand still for it.
    pub fn retarget(&mut self, now: f64, target: f64, duration: f64, delay: f64) {
        self.sample(now);
        let at_rest = self.velocity.abs() + self.acceleration.abs() < 1e-6;
        self.start = now + if at_rest { delay } else { 0.0 };
        self.duration = duration.max(0.001);
        self.target = target;
        let c0 = self.value;
        let c1 = self.velocity * self.duration;
        let c2 = (self.acceleration * (self.duration * self.duration)) / 2.0;
        let distance = target - c0;
        self.c = [
            c0,
            c1,
            c2,
            10.0 * distance - 6.0 * c1 - 3.0 * c2,
            -15.0 * distance + 8.0 * c1 + 3.0 * c2,
            6.0 * distance - 3.0 * c1 - c2,
        ];
    }

    pub fn sample(&mut self, now: f64) -> f64 {
        let u = ((now - self.start) / self.duration).clamp(0.0, 1.0);
        if u >= 1.0 - 1e-12 {
            (self.value, self.velocity, self.acceleration) = (self.target, 0.0, 0.0);
        } else {
            let [c0, c1, c2, c3, c4, c5] = self.c;
            self.value = c0 + u * (c1 + u * (c2 + u * (c3 + u * (c4 + u * c5))));
            self.velocity = (c1 + u * (2.0 * c2 + u * (3.0 * c3 + u * (4.0 * c4 + u * 5.0 * c5)))) / self.duration;
            self.acceleration =
                (2.0 * c2 + u * (6.0 * c3 + u * (12.0 * c4 + u * 20.0 * c5))) / (self.duration * self.duration);
        }
        self.value
    }
}
