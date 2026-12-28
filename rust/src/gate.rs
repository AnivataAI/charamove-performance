//! How much of each source of her pose plays, by who holds which part of her
//! (`src/anime25drig/poseGate.ts`).

/// Who may hold a channel (`MotionSourceId`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Owner {
    Preview,
    Speech,
    Performance,
    Music,
    CoSpeech,
    Mood,
    Ambient,
    #[default]
    Idle,
}

/// Who holds her face, her eyes' aim, and her head and body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Owners {
    pub expression: Owner,
    pub gaze: Owner,
    pub head_body: Owner,
}

/// How much room each source of her pose has before who holds what is counted
/// ([`crate::direction::PoseArbiter`]). The mouth shares say whose mouth it is.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Occupancy {
    pub glance: f64,
    pub random: f64,
    pub co_speech: f64,
    pub groove: f64,
    pub thinking: f64,
    pub speech_mouth: f64,
    pub groove_mouth: f64,
}

/// How much of a source plays on each channel.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Weights {
    pub gaze: f64,
    pub head_body: f64,
    pub expression: f64,
}

impl Weights {
    fn scaled(self, amount: f64) -> Weights {
        Weights {
            gaze: self.gaze * amount,
            head_body: self.head_body * amount,
            expression: self.expression * amount,
        }
    }

    fn channels(&mut self) -> [&mut f64; 3] {
        [&mut self.gaze, &mut self.head_body, &mut self.expression]
    }
}

/// What each source plays.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Gate {
    pub ambient: Weights,
    pub random: Weights,
    pub groove: Weights,
    pub thinking: Weights,
    pub performance: Weights,
    pub stylized: Weights,
    pub co_speech: Weights,
    pub speech_mouth: f64,
    pub groove_mouth: f64,
}

/// What scales her idle life: how much of it a performance, a sticker face and an idle clip leave,
/// and how far she is being touched.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scales {
    pub touch: f64,
    pub performance: f64,
    pub stylized: f64,
    pub random_ambient: f64,
}

impl Default for Scales {
    fn default() -> Self {
        Scales {
            touch: 0.0,
            performance: 1.0,
            stylized: 1.0,
            random_ambient: 1.0,
        }
    }
}

/// How broad and strong a beat of her voice or her music is.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Beat {
    pub extent: f64,
    pub power: f64,
}

impl Beat {
    fn scale(self) -> f64 {
        if self.extent <= 0.0 {
            return 1.0;
        }
        (self.extent * (0.82 + self.power * 0.18)).min(1.0)
    }
}

/// What a source keeps of a channel someone else holds; nothing where it is being previewed.
const UNOWNED: f64 = 0.25;

fn ownership(owner: Owner, allowed: bool) -> f64 {
    match owner {
        _ if allowed => 1.0,
        Owner::Preview => 0.0,
        _ => UNOWNED,
    }
}

impl Gate {
    /// What her channels' `owners` and each source's room ask for.
    pub fn resolve(owners: &Owners, room: &Occupancy, scales: &Scales) -> Gate {
        let by_channel = |allowed: fn(Owner) -> bool| Weights {
            gaze: ownership(owners.gaze, allowed(owners.gaze)),
            head_body: ownership(owners.head_body, allowed(owners.head_body)),
            expression: ownership(owners.expression, allowed(owners.expression)),
        };
        let idle = by_channel(|owner| matches!(owner, Owner::Idle | Owner::Ambient));
        let performance = by_channel(|owner| owner == Owner::Performance);
        let stylized = by_channel(|owner| matches!(owner, Owner::Performance | Owner::Preview));
        let spoken = by_channel(|owner| matches!(owner, Owner::Idle | Owner::CoSpeech));
        let music = by_channel(|owner| owner == Owner::Music);
        // A touch keeps more of her voice's beats and her groove than a performance would.
        let touch = if scales.touch.is_finite() {
            scales.touch.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let touched = |owner: Owner, keep: f64, normal: f64| {
            if owner == Owner::Performance {
                normal + (keep - normal) * touch
            } else {
                normal
            }
        };
        let ambient = room.glance * scales.performance * scales.stylized;
        Gate {
            ambient: idle.scaled(ambient * scales.random_ambient),
            random: idle.scaled(room.random * scales.performance * scales.stylized),
            groove: Weights {
                gaze: 0.0,
                head_body: room.groove * touched(owners.head_body, 0.75, music.head_body),
                expression: 0.0,
            },
            thinking: idle.scaled(room.thinking),
            performance,
            stylized,
            co_speech: Weights {
                gaze: 0.0,
                head_body: room.co_speech * touched(owners.head_body, 0.65, spoken.head_body),
                expression: room.co_speech * touched(owners.expression, 0.85, spoken.expression),
            },
            speech_mouth: room.speech_mouth,
            groove_mouth: room.groove_mouth,
        }
    }

    /// The gate with her voice's and her music's beats as broad and strong as they are; `settling`
    /// while she stills to listen to the music: a decision of her body, not a frozen face.
    pub fn with_beats(mut self, voice: Beat, music: Beat, settling: bool) -> Gate {
        self.co_speech = self.co_speech.scaled(voice.scale());
        self.groove = self.groove.scaled(music.scale());
        if music.extent > 0.0 && settling {
            self.ambient.head_body *= 0.18;
            self.random.head_body *= 0.18;
        }
        self
    }

    fn values(&mut self) -> impl Iterator<Item = &mut f64> {
        let Gate {
            ambient,
            random,
            groove,
            thinking,
            performance,
            stylized,
            co_speech,
            speech_mouth,
            groove_mouth,
        } = self;
        [ambient, random, groove, thinking, performance, stylized, co_speech]
            .into_iter()
            .flat_map(Weights::channels)
            .chain([speech_mouth, groove_mouth])
    }
}

/// Who holds a channel changes at once; how much of each source her body plays cannot.
#[derive(Debug, Clone, Default)]
pub struct Gating {
    /// What plays, and how fast it is changing.
    state: Option<(Gate, Gate)>,
}

impl Gating {
    /// What plays `elapsed` seconds on, on its way to `target`; at first, `target` itself.
    pub fn sample(&mut self, elapsed: f64, mut target: Gate) -> Gate {
        let Some((output, velocity)) = &mut self.state else {
            self.state = Some((target, Gate::default()));
            return target;
        };
        let elapsed = if elapsed.is_finite() {
            elapsed.clamp(0.0, 0.05)
        } else {
            0.0
        };
        if elapsed > 0.0 {
            for ((value, velocity), target) in output.values().zip(velocity.values()).zip(target.values()) {
                (*value, *velocity) = critical(*value, *velocity, *target, elapsed);
            }
        }
        *output
    }
}

/// A critically damped step, at 8 Hz opening and 4.5 closing. The overlap is a smooth crossfade,
/// not an extra wait before the reaction shows.
fn critical(value: f64, velocity: f64, target: f64, elapsed: f64) -> (f64, f64) {
    let omega = std::f64::consts::PI * 2.0 * if target > value { 8.0 } else { 4.5 };
    let displacement = value - target;
    let coefficient = velocity + omega * displacement;
    let decay = (-omega * elapsed).exp();
    let next = target + (displacement + coefficient * elapsed) * decay;
    let velocity = (velocity - omega * coefficient * elapsed) * decay;
    // Bad input shuts the gate for the frame; it never stays in the pose.
    if !next.is_finite() {
        return (0.0, 0.0);
    }
    (
        next.clamp(0.0, 1.0),
        if (0.0..=1.0).contains(&next) { velocity } else { 0.0 },
    )
}
