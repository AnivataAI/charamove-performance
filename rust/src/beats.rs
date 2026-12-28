//! The beats of her voice and her music as they play (`src/anime25drig/behaviorMotion.ts`,
//! `src/anime25drig/speechFormTransition.ts`): each gets ready, strokes, holds and settles; what is
//! dropped settles from wherever it is; and a gesture revised under way turns into the new one
//! without starting over.

use std::f64::consts::PI;

use crate::ease::{mix, smootherstep};
use crate::gate::Beat;
use crate::prosody::Gesture;
use crate::quality::{Quality, finite_or};

/// How she takes part in music.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MusicMode {
    #[default]
    Listen,
    Hum,
    Sing,
    Settle,
}

/// What a unit beats to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// Her voice, with a gesture or plainly.
    Voice(Option<Gesture>),
    Music(MusicMode),
}

/// When a unit passes each point, in milliseconds on the wall clock. One with no end holds until it
/// is dropped.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Timing {
    pub start: f64,
    pub ready: f64,
    pub stroke_start: f64,
    pub stroke_peak: f64,
    pub stroke_end: f64,
    pub relax: Option<f64>,
    pub end: Option<f64>,
}

impl Timing {
    fn map(self, to: impl Fn(f64) -> f64) -> Timing {
        Timing {
            start: to(self.start),
            ready: to(self.ready),
            stroke_start: to(self.stroke_start),
            stroke_peak: to(self.stroke_peak),
            stroke_end: to(self.stroke_end),
            relax: self.relax.map(&to),
            end: self.end.map(&to),
        }
    }
}

/// One beat, or one state she holds.
#[derive(Debug, Clone, PartialEq)]
pub struct Unit {
    /// The same unit keeps its id as it is restated.
    pub id: String,
    pub form: Form,
    pub timing: Timing,
    pub intensity: f64,
    pub quality: Quality,
}

/// How much of her voice's beats is each gesture.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Gestures {
    pub question: f64,
    pub contrast: f64,
    pub laugh: f64,
    /// Which way her laugh shakes her now, as far as she laughs.
    pub laugh_pulse: f64,
    pub hesitate: f64,
    pub tease: f64,
    pub check_in: f64,
}

/// The beats of one frame.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Beating {
    pub gestures: Gestures,
    pub voice: Beat,
    /// How the broadest of her voice's is carried out; the usual while none plays.
    pub voice_quality: Quality,
    pub music: Beat,
    pub music_quality: Quality,
    pub music_mode: MusicMode,
}

/// Each gesture's share, and a plain beat's last.
type Shares = [f64; 7];

fn slot(gesture: Option<Gesture>) -> usize {
    gesture.map_or(6, |gesture| gesture as usize)
}

/// What gesture a beat is. A revision is not a new unit, nor times it anew.
#[derive(Debug, Clone)]
struct Turning {
    target: Option<Gesture>,
    from: Shares,
    start: f64,
    duration: f64,
}

impl Turning {
    fn new(gesture: Option<Gesture>) -> Self {
        let mut from = [0.0; 7];
        from[slot(gesture)] = 1.0;
        Turning {
            target: gesture,
            from,
            start: 0.0,
            duration: 0.0,
        }
    }

    /// Turns into `gesture` from what it was when last drawn, by its peak.
    fn revise(&mut self, gesture: Option<Gesture>, drawn: f64, peak: f64) {
        if gesture == self.target {
            return;
        }
        self.from = self.sample(drawn);
        self.target = gesture;
        self.start = drawn;
        self.duration = (peak - drawn).clamp(0.06, 0.16);
    }

    fn sample(&self, now: f64) -> Shares {
        let t = if self.duration > 0.0 {
            (now - self.start) / self.duration
        } else {
            1.0
        };
        let blend = smootherstep(t);
        std::array::from_fn(|i| {
            let target = if i == slot(self.target) { 1.0 } else { 0.0 };
            mix(self.from[i], target, blend)
        })
    }

    /// Settling, it keeps what it was, not a revision it never got to show.
    fn freeze(&mut self, drawn: f64) {
        self.from = self.sample(drawn);
        self.start = drawn;
        self.duration = f64::INFINITY;
    }
}

/// Settling: from how far, since when and for how long.
#[derive(Debug, Clone, Copy)]
struct Release {
    from: f64,
    start: f64,
    duration: f64,
}

#[derive(Debug, Clone)]
struct Playing {
    unit: Unit,
    /// `unit.timing` on the player's clock, in seconds.
    timing: Timing,
    envelope: f64,
    release: Option<Release>,
    turning: Turning,
}

impl Playing {
    fn let_go(mut self, start: f64) -> Playing {
        self.turning.freeze(start);
        let level = self.envelope.clamp(0.0, 1.0);
        let quality = &self.unit.quality;
        let ms = 180.0 * (0.45 + 0.55 * level) * quality.extent.clamp(0.2, 1.6) / quality.tempo.clamp(0.45, 1.7);
        self.envelope = level;
        self.release = Some(Release {
            from: level,
            start,
            duration: ms.clamp(90.0, 420.0) / 1000.0,
        });
        self
    }

    /// How far it is out at `now`; none once it is over.
    fn at(&self, now: f64) -> Option<f64> {
        match self.release {
            Some(Release { start, duration, .. }) if now >= start + duration => None,
            Some(Release { from, start, duration }) => Some(from * (1.0 - smooth(start, start + duration, now))),
            None if self.timing.end.is_some_and(|end| now >= end) => None,
            None => Some(envelope(&self.timing, now, &self.unit.quality)),
        }
    }
}

/// What beats her now.
#[derive(Debug, Clone, Default)]
pub struct Beats {
    playing: Vec<Playing>,
    /// When she was last drawn.
    drawn: Option<f64>,
}

impl Beats {
    /// The units there are from now, `now_ms` on the wall clock being `seconds` on the player's. One
    /// restated goes on from where it is; one that is not there any more settles.
    pub fn replace(&mut self, units: impl IntoIterator<Item = Unit>, now_ms: f64, seconds: f64) {
        let (now_ms, seconds) = (finite_or(now_ms, 0.0), finite_or(seconds, 0.0));
        let drawn = self.drawn.unwrap_or(seconds);
        let mut previous: Vec<Option<Playing>> = std::mem::take(&mut self.playing).into_iter().map(Some).collect();
        let mut next: Vec<Playing> = Vec::new();
        for unit in units {
            let timing = unit.timing.map(|at| seconds + (finite_or(at, 0.0) - now_ms) / 1000.0);
            let voiced = |form| match form {
                Form::Voice(gesture) => Some(gesture),
                Form::Music(_) => None,
            };
            let gesture = voiced(unit.form);
            let mut playing = Playing {
                turning: Turning::new(gesture.flatten()),
                unit,
                timing,
                envelope: 0.0,
                release: None,
            };
            // The last one under this id, as it was last stated.
            let old = previous
                .iter_mut()
                .rev()
                .find(|old| old.as_ref().is_some_and(|old| old.unit.id == playing.unit.id));
            if let Some(old) = old.and_then(Option::take)
                && voiced(old.unit.form).is_some() == gesture.is_some()
            {
                playing.envelope = old.envelope;
                if let Some(gesture) = gesture
                    && old.release.is_none()
                    && old.envelope > 0.0
                {
                    playing.turning = old.turning;
                    playing.turning.revise(gesture, drawn, timing.stroke_peak);
                }
            }
            next.push(playing);
        }
        let settling = previous.into_iter().flatten().filter_map(|old| settled(old, drawn));
        let restated: Vec<Playing> = settling
            .filter(|old| next.iter().all(|new| new.unit.id != old.unit.id))
            .collect();
        next.extend(restated);
        self.playing = next;
    }

    /// Everything settles from where it is; `seconds` is now on the player's clock.
    pub fn clear(&mut self, seconds: f64) {
        let drawn = self.drawn.unwrap_or(finite_or(seconds, 0.0));
        self.playing = std::mem::take(&mut self.playing)
            .into_iter()
            .filter_map(|old| settled(old, drawn))
            .collect();
    }

    pub fn sample(&mut self, seconds: f64) -> Beating {
        let now = finite_or(seconds, 0.0);
        self.drawn = Some(now);
        let mut out = Beating::default();
        let mut shares: Shares = [0.0; 7];
        self.playing.retain_mut(|playing| {
            let Some(envelope) = playing.at(now) else { return false };
            playing.envelope = envelope;
            if envelope <= 0.0 {
                return true;
            }
            let Unit {
                form,
                intensity,
                quality,
                ..
            } = &playing.unit;
            let density = 1.0 + around(quality.density, 0.8) * 0.18;
            let extent = envelope * intensity.clamp(0.2, 1.4) * quality.extent.clamp(0.35, 1.4) * density;
            let power = envelope * quality.power.clamp(0.35, 1.4);
            match form {
                Form::Voice(_) => {
                    let of = playing.turning.sample(now);
                    for (share, of) in shares.iter_mut().zip(of) {
                        *share += extent * of;
                    }
                    let laugh = of[Gesture::Laugh as usize];
                    if laugh > 0.0 {
                        // By its peak: a new frame or a plan restated never starts it over.
                        out.gestures.laugh_pulse +=
                            extent * laugh * ((now - playing.timing.stroke_peak) * PI * 4.0).sin();
                    }
                    if extent >= out.voice.extent {
                        out.voice.extent = extent;
                        out.voice_quality = *quality;
                    }
                    out.voice.power = out.voice.power.max(power);
                }
                Form::Music(mode) => {
                    if extent >= out.music.extent {
                        out.music.extent = extent;
                        out.music_mode = *mode;
                        out.music_quality = *quality;
                    }
                    out.music.power = out.music.power.max(power);
                }
            }
            true
        });
        let [question, contrast, laugh, hesitate, tease, check_in, _] = shares;
        let whole = out
            .voice
            .extent
            .max(question + contrast + laugh + hesitate + tease + check_in);
        if whole > 0.0 {
            out.gestures = Gestures {
                question: question / whole,
                contrast: contrast / whole,
                laugh: laugh / whole,
                laugh_pulse: out.gestures.laugh_pulse / whole,
                hesitate: hesitate / whole,
                tease: tease / whole,
                check_in: check_in / whole,
            };
        }
        out
    }
}

/// `old` settling; none if there is nothing of it to settle.
fn settled(old: Playing, drawn: f64) -> Option<Playing> {
    if old.release.is_some() {
        Some(old)
    } else {
        (old.envelope > 0.0).then(|| old.let_go(drawn))
    }
}

fn envelope(timing: &Timing, now: f64, quality: &Quality) -> f64 {
    let Timing {
        start,
        ready,
        stroke_start,
        stroke_peak,
        stroke_end,
        relax,
        end,
    } = *timing;
    let rebound = around(quality.rebound, 0.35);
    if now < start {
        return 0.0;
    }
    if now < ready {
        return mix(0.0, 0.34, paced(start, ready, now, quality));
    }
    if now < stroke_start {
        return mix(0.34, 0.62, paced(ready, stroke_start, now, quality));
    }
    if now < stroke_peak {
        return mix(0.62, 1.0, paced(stroke_start, stroke_peak, now, quality));
    }
    if now < stroke_end {
        let progress = paced(stroke_peak, stroke_end, now, quality);
        return mix(1.0, 0.84, progress) + (progress * PI).sin() * rebound * 0.08;
    }
    let Some(relax) = relax else { return 0.84 };
    if now < relax {
        let progress = smooth(stroke_end, relax, now);
        return 0.84 + (progress * PI * 2.0).sin() * rebound * 0.07 * (1.0 - progress);
    }
    end.map_or(0.84, |end| mix(0.84, 0.0, paced(relax, end, now, quality)))
}

/// How far `value` is from its usual, a whole one at most.
fn around(value: f64, usual: f64) -> f64 {
    (value - usual).clamp(-1.0, 1.0)
}

fn progress(start: f64, end: f64, now: f64) -> f64 {
    if end <= start {
        return if now >= end { 1.0 } else { 0.0 };
    }
    ((now - start) / (end - start)).clamp(0.0, 1.0)
}

fn smooth(start: f64, end: f64, now: f64) -> f64 {
    let t = progress(start, end, now);
    t * t * (3.0 - 2.0 * t)
}

/// Progress the way `quality` goes: a high tempo gets ahead early, a fluid one eases at both ends, a
/// direct one goes straighter.
fn paced(start: f64, end: f64, now: f64, quality: &Quality) -> f64 {
    let paced = progress(start, end, now).powf(1.0 / quality.tempo.clamp(0.45, 1.7));
    let smooth = paced * paced * (3.0 - 2.0 * paced);
    let fluidity = ((quality.fluidity - 0.2) / 1.2).clamp(0.0, 1.0);
    let directness = ((quality.directness - 0.2) / 1.2).clamp(0.0, 1.0);
    mix(
        paced,
        smooth,
        (0.2 + fluidity * 0.65 - directness * 0.18).clamp(0.0, 1.0),
    )
}
