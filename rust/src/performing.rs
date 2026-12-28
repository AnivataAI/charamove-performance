//! Her cues and her reaction to a touch as they play (`src/anime25drig/{performanceExpression,performanceCueSchedule}.ts`):
//! each comes in, holds and goes; one dropped lets go from wherever it is; and a touch does not wipe
//! what a stronger face says.

use crate::beats::Timing;
use crate::compose::{Acting, Face};
use crate::cues::Intent;
use crate::ease::{moment, smootherstep};
use crate::quality::{Quality, finite_or};
use crate::touch::{self, Contact, Reaction};

/// What a unit does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Form {
    Cue(Intent),
    Touch(Reaction, Contact),
}

/// One thing she is doing: a cue, or how she takes a touch.
#[derive(Debug, Clone, PartialEq)]
pub struct Unit {
    /// The same unit keeps its id as it is restated.
    pub id: String,
    pub form: Form,
    pub timing: Timing,
    pub intensity: f64,
    pub quality: Quality,
}

/// How far a unit `intensity` strong goes, carried out with `quality`.
pub fn amount(intensity: f64, quality: &Quality) -> f64 {
    (intensity * (0.62 + quality.extent * 0.25 + quality.power * 0.13)).clamp(0.2, 1.4)
}

/// How long one cut short takes to let go at least: quicker, her head jumps.
const RELEASE: f64 = 0.2;
const STICKER_RELEASE: f64 = 0.42;
const TOUCH_RELEASE: f64 = 0.42;

/// How she takes the touch under way.
#[derive(Debug, Clone, Copy)]
struct Touched {
    reaction: Reaction,
    contact: Contact,
    amount: f64,
    /// Since when she answers it so: a new reaction answers anew.
    since: f64,
}

#[derive(Debug, Clone)]
struct Playing {
    id: String,
    /// The unit as last stated; none once let go.
    stated: Option<Unit>,
    /// How she takes a touch, until let go.
    touched: Option<Touched>,
    touch: bool,
    thinking: bool,
    conversational: bool,
    sticker: bool,
    start: f64,
    fade_in: f64,
    hold: f64,
    fade_out: f64,
    end: f64,
    quality: Quality,
    acting: Acting,
}

impl Playing {
    /// `unit`, `now_ms` on its clock being `now` on the player's.
    fn new(unit: &Unit, now: f64, now_ms: f64) -> Playing {
        let local = |at: f64| now + (finite_or(at, 0.0) - now_ms) / 1000.0;
        let start = local(unit.timing.start);
        let peak = local(unit.timing.stroke_peak);
        let end = unit.timing.end.map(local);
        let tail = unit.timing.relax.map(local).or(end);
        let amount = amount(unit.intensity, &unit.quality);
        let (cue, touched, acting) = match unit.form {
            Form::Cue(intent) => (Some(intent), None, intent.shown(amount)),
            Form::Touch(reaction, contact) => {
                let touched = Touched {
                    reaction,
                    contact,
                    amount,
                    since: start,
                };
                (None, Some(touched), touched.acting(now.max(start)))
            }
        };
        Playing {
            id: unit.id.clone(),
            stated: Some(unit.clone()),
            touched,
            touch: cue.is_none(),
            thinking: cue == Some(Intent::Think),
            conversational: cue.is_some_and(Intent::conversational),
            sticker: cue.is_some_and(Intent::sticker),
            start,
            fade_in: (peak - start).max(0.0),
            hold: tail.map_or(f64::INFINITY, |tail| (tail - peak).max(0.0)),
            fade_out: tail.zip(end).map_or(0.0, |(tail, end)| (end - tail).max(0.0)),
            end: end.unwrap_or(f64::INFINITY),
            quality: unit.quality,
            acting,
        }
    }

    /// Lets go of it at `at` from however far it is, once.
    fn release(&mut self, at: f64) {
        if self.stated.take().is_none() {
            return;
        }
        self.touched = None;
        if at <= self.start || at >= self.end {
            self.end = self.end.min(at);
            return;
        }
        let least = if self.touch {
            TOUCH_RELEASE
        } else if self.sticker {
            STICKER_RELEASE
        } else {
            RELEASE
        };
        let fade_out = (self.end - at).min(self.fade_out.max(least));
        let level = self.envelope(at);
        self.acting.scale(level);
        self.start = at;
        self.fade_in = 0.0;
        self.hold = 0.0;
        self.fade_out = fade_out;
        self.end = at + fade_out;
    }

    /// How far it is out at `now`.
    fn envelope(&self, now: f64) -> f64 {
        let elapsed = now - self.start;
        if elapsed < 0.0 {
            0.0
        } else if self.fade_in > 0.0 && elapsed < self.fade_in {
            smootherstep(elapsed / self.fade_in)
        } else if elapsed < self.fade_in + self.hold {
            1.0
        } else if self.fade_out <= 0.0 {
            0.0
        } else {
            1.0 - smootherstep((elapsed - self.fade_in - self.hold) / self.fade_out)
        }
    }
}

impl Touched {
    fn acting(&self, now: f64) -> Acting {
        touch::acting(self.reaction, self.amount, &self.contact, now - self.since)
    }
}

/// How far what she does is out, last sampled.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Levels {
    /// The furthest of all.
    pub active: f64,
    /// ...and how that one is carried out.
    pub quality: Option<Quality>,
    /// The furthest that is not a touch.
    pub directed: f64,
    /// The furthest that is more than a part of talking: a feeling, a thought, a touch.
    pub feeling: f64,
    pub thinking: f64,
    /// Her reaction to a touch: all of it until let go.
    pub touch: f64,
    /// The unit her reaction to a touch is seen from, and which it is, once it is far enough out.
    seen: Option<(String, Reaction)>,
}

impl Levels {
    /// How far a touch has her, a cue taking what it is out.
    pub fn touch_share(&self) -> f64 {
        self.touch * (1.0 - self.directed)
    }

    /// The reaction to a touch she is seen to have, and the unit it is of.
    pub fn seen(&self) -> Option<(&str, Reaction)> {
        self.seen
            .as_ref()
            .filter(|_| self.directed < 0.5)
            .map(|(id, reaction)| (id.as_str(), *reaction))
    }
}

/// How quickly being attentive stills her, a second.
const ATTENTION_RATE: f64 = 5.2;
/// How much being wholly attentive, and a cue all the way out, still her looking about.
const ATTENTION_STILLS: f64 = 0.3;
const CUE_STILLS: f64 = 0.3;

/// Everything she is asked to do, as it plays.
#[derive(Debug, Clone)]
pub struct Performing {
    playing: Vec<Playing>,
    last: Option<f64>,
    levels: Levels,
    /// How much of her looking about her attention leaves, and is to leave.
    ambient: f64,
    ambient_to: f64,
}

impl Default for Performing {
    fn default() -> Self {
        Performing {
            playing: Vec::new(),
            last: None,
            levels: Levels::default(),
            ambient: 1.0,
            ambient_to: 1.0,
        }
    }
}

impl Performing {
    /// The units there are from now, `now_ms` on their clock being `seconds` on the player's. One
    /// restated goes on from where it is; one that is not there any more lets go.
    pub fn play(&mut self, units: &[Unit], seconds: f64, now_ms: f64) {
        let now = moment(seconds);
        let release = self.release_clock(now);
        self.playing.retain(|playing| playing.end > now);
        self.last.get_or_insert(now);
        for playing in &mut self.playing {
            // The last one under this id.
            let Some(unit) = units.iter().rev().find(|unit| unit.id == playing.id) else {
                playing.release(release);
                continue;
            };
            if playing.stated.as_ref().is_some_and(|stated| restates(stated, unit)) {
                continue;
            }
            let mut next = Playing::new(unit, now, now_ms);
            if let Some(touched) = &mut next.touched {
                next.acting = playing.acting;
                touched.since = match playing.touched {
                    Some(was) if was.reaction == touched.reaction => was.since,
                    _ => release,
                };
            }
            *playing = next;
        }
        for unit in units {
            if self.playing.iter().all(|playing| playing.id != unit.id) {
                self.playing.push(Playing::new(unit, now, now_ms));
            }
        }
        self.playing.sort_by(|a, b| a.start.total_cmp(&b.start));
        self.playing.retain(|playing| playing.end > now);
    }

    /// How attentive she bears herself, 0 to 1, which stills her looking about; none, not at all.
    pub fn attend(&mut self, attention: Option<f64>) {
        let attention = attention.filter(|attention| attention.is_finite());
        self.ambient_to = attention.map_or(1.0, |attention| 1.0 - ATTENTION_STILLS * attention.clamp(0.0, 1.0));
    }

    /// Lets go of all she is doing.
    pub fn stop(&mut self, seconds: f64) {
        let at = self.release_clock(moment(seconds));
        self.playing.retain_mut(|playing| {
            if playing.end <= at || playing.start > at {
                return false;
            }
            playing.release(at);
            playing.end > at
        });
    }

    /// Never behind where she was last seen.
    fn release_clock(&self, now: f64) -> f64 {
        self.last.map_or(now, |last| last.max(now))
    }

    /// What it all asks of her at `seconds`, onto `base`, her face without it. `speaking`, she stops
    /// thinking.
    pub fn sample(&mut self, seconds: f64, base: &Face, speaking: bool) -> Acting {
        let now = moment(seconds);
        if speaking {
            let release = self.release_clock(now);
            for playing in self.playing.iter_mut().filter(|playing| playing.thinking) {
                playing.release(release);
            }
        }
        let dt = self.last.map_or(0.0, |last| (now - last).clamp(0.0, 0.05));
        self.last = Some(now);
        self.ambient += (self.ambient_to - self.ambient) * (1.0 - (-ATTENTION_RATE * dt).exp());
        self.playing.retain(|playing| playing.end > now);

        let mut levels = Levels::default();
        let (mut asked, mut touched) = (Acting::default(), Acting::default());
        for playing in &mut self.playing {
            if now < playing.start {
                continue;
            }
            if let Some(touched) = playing.touched {
                follow(&mut playing.acting, &touched.acting(now), dt);
            }
            let envelope = playing.envelope(now);
            if playing.thinking {
                levels.thinking = levels.thinking.max(envelope);
            }
            if let Some(touched) = playing
                .touched
                .filter(|touched| envelope >= 0.5 && now - touched.since >= 0.12)
            {
                levels.seen = Some((playing.id.clone(), touched.reaction));
            }
            if playing.touch {
                levels.touch = levels.touch.max(if playing.stated.is_some() { 1.0 } else { envelope });
            }
            if envelope <= 0.0 {
                continue;
            }
            if !playing.touch {
                levels.directed = levels.directed.max(envelope);
            }
            if !playing.conversational {
                levels.feeling = levels.feeling.max(envelope);
            }
            if envelope > levels.active {
                levels.active = envelope;
                levels.quality = Some(playing.quality);
            }
            let sum = if playing.touch { &mut touched } else { &mut asked };
            sum.add(&playing.acting, envelope);
        }
        if levels.touch > 0.0 {
            spare(&mut touched, &asked, base);
            asked.add(&touched, 1.0);
        }
        self.levels = levels;
        asked
    }

    /// How far it all was out, last sampled.
    pub fn levels(&self) -> &Levels {
        &self.levels
    }

    /// How much of her looking about and idle clips it leaves.
    pub fn ambient(&self) -> f64 {
        self.ambient * (1.0 - CUE_STILLS * self.levels.active)
    }

    /// Whether anything is playing, or to play.
    pub fn is_idle(&self) -> bool {
        self.playing.is_empty()
    }
}

/// Whether `unit` says no more than `stated` does, of what she shows of it.
fn restates(stated: &Unit, unit: &Unit) -> bool {
    let told = |unit: &Unit| {
        let Timing {
            start,
            stroke_peak,
            relax,
            end,
            ..
        } = unit.timing;
        let Quality { extent, power, .. } = unit.quality;
        (
            unit.form,
            (start, stroke_peak, relax, end),
            unit.intensity,
            (extent, power),
        )
    };
    told(stated) == told(unit)
}

/// A touch's `acting` toward `to`: her eyes quicker than the rest of her.
fn follow(acting: &mut Acting, to: &Acting, dt: f64) {
    let toward = |rate: f64| -(-rate * dt).exp_m1();
    let (eyes, rest) = (toward(18.0), toward(9.0));
    let (eye_x, eye_y) = (acting.pose.eye_x, acting.pose.eye_y);
    let mut change = *to;
    change.add(acting, -1.0);
    acting.add(&change, rest);
    acting.pose.eye_x = eye_x + (to.pose.eye_x - eye_x) * eyes;
    acting.pose.eye_y = eye_y + (to.pose.eye_y - eye_y) * eyes;
}

/// Keeps what a stronger face says, `asked` of her onto `base`: over a sticker face, a crying, dizzy
/// or squeezed one, or brows drawn hard, a touch moves her brows and lids a quarter as far, and
/// never turns her brows over.
fn spare(touched: &mut Acting, asked: &Acting, base: &Face) {
    let (on, cued) = (&base.stickers, &asked.stickers);
    let special = [
        on.anger + cued.anger,
        on.speechless + cued.speechless,
        on.maniac + cued.maniac,
        on.silly + cued.silly,
        on.lovestruck + cued.lovestruck,
        base.eye_cry + asked.eye_cry,
        base.eye_dizzy + asked.eye_dizzy,
        base.eye_squeeze + asked.eye_squeeze,
    ]
    .into_iter()
    .fold(0.0, |most: f64, value: f64| most.max(value.abs()));
    let tilt = base.brow_tilt + asked.brow_tilt;
    let protection = special.max(tilt.abs() / 0.6).clamp(0.0, 1.0);
    let kept = 1.0 - 0.75 * protection;
    touched.eye_open *= kept;
    for (own, under) in [
        (&mut touched.pose.brow, base.pose.brow + asked.pose.brow),
        (&mut touched.brow_tilt, tilt),
    ] {
        *own *= kept;
        if *own * under < 0.0 {
            *own = own.signum() * own.abs().min(under.abs() * 0.25 + own.abs() * (1.0 - protection));
        }
    }
}
