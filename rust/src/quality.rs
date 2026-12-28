//! How a behavior is carried out (`BehaviorQuality`), and how much quicker or slower her head and
//! body follow for it (`src/anime25drig/poseResponse.ts`).

/// Each part's usual value is [`Quality::default`]'s.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quality {
    pub extent: f64,
    pub tempo: f64,
    pub power: f64,
    pub fluidity: f64,
    pub directness: f64,
    pub rebound: f64,
    pub asymmetry: f64,
    pub density: f64,
}

/// How a performance is carried.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Style {
    Restrained,
    #[default]
    Even,
    Open,
}

impl Default for Quality {
    fn default() -> Self {
        Quality {
            extent: 1.0,
            tempo: 1.0,
            power: 1.0,
            fluidity: 0.8,
            directness: 0.72,
            rebound: 0.35,
            asymmetry: 0.2,
            density: 0.8,
        }
    }
}

impl Quality {
    /// Carried out in `style` (`applyMotionStyle` of `src/motion/humanPerformanceRuntime.ts`).
    pub fn styled(self, style: Style) -> Quality {
        let scale = match style {
            Style::Even => return self,
            Style::Restrained => Quality {
                extent: 0.78,
                tempo: 0.92,
                power: 0.76,
                fluidity: 1.08,
                directness: 1.04,
                rebound: 0.7,
                asymmetry: 0.8,
                density: 0.72,
            },
            Style::Open => Quality {
                extent: 1.22,
                tempo: 1.04,
                power: 1.18,
                fluidity: 1.02,
                directness: 0.94,
                rebound: 1.18,
                asymmetry: 1.12,
                density: 1.2,
            },
        };
        Quality {
            extent: (self.extent * scale.extent).clamp(0.2, 1.6),
            tempo: (self.tempo * scale.tempo).clamp(0.35, 1.8),
            power: (self.power * scale.power).clamp(0.2, 1.6),
            fluidity: (self.fluidity * scale.fluidity).clamp(0.2, 1.4),
            directness: (self.directness * scale.directness).clamp(0.2, 1.4),
            rebound: (self.rebound * scale.rebound).clamp(0.0, 1.4),
            asymmetry: (self.asymmetry * scale.asymmetry).clamp(0.0, 1.4),
            density: (self.density * scale.density).clamp(0.2, 1.5),
        }
    }

    /// Held to what she can show, the usual for what is not a number (`completeBehaviorQuality`).
    pub fn complete(self) -> Quality {
        let usual = Quality::default();
        let held = |value: f64, usual: f64, low: f64, high: f64| finite_or(value, usual).clamp(low, high);
        Quality {
            extent: held(self.extent, usual.extent, 0.2, 1.6),
            tempo: held(self.tempo, usual.tempo, 0.45, 1.7),
            power: held(self.power, usual.power, 0.2, 1.6),
            fluidity: held(self.fluidity, usual.fluidity, 0.2, 1.4),
            directness: held(self.directness, usual.directness, 0.2, 1.4),
            rebound: held(self.rebound, usual.rebound, 0.0, 1.4),
            asymmetry: held(self.asymmetry, usual.asymmetry, 0.0, 1.4),
            density: held(self.density, usual.density, 0.2, 1.5),
        }
    }
}

pub(crate) fn finite_or(value: f64, or: f64) -> f64 {
    if value.is_finite() { value } else { or }
}

/// How much quicker or slower than usual her head and body follow a behavior carried out so.
fn response(quality: &Quality) -> f64 {
    let q = quality.complete();
    (1.0 + (q.tempo - 1.0) * 0.34 + (q.directness - 0.72) * 0.3 + (q.power - 1.0) * 0.16 - (q.fluidity - 0.8) * 0.28)
        .clamp(0.75, 1.35)
}

/// How much quicker or slower than usual she follows everything that moves her now, each by how
/// much of her it moves (`resolvePoseResponseScale`): what follows runs on the blended pose, so it
/// cannot take a manner from each.
pub fn response_scale(moving: &[(f64, Quality)]) -> f64 {
    let (mut total, mut weighted) = (0.0, 0.0);
    for (weight, quality) in moving {
        let weight = finite_or(*weight, 0.0).clamp(0.0, 1.0);
        total += weight;
        weighted += weight * response(quality);
    }
    if total <= 0.0 {
        return 1.0;
    }
    1.0 + (weighted / total - 1.0) * total.min(1.0)
}
