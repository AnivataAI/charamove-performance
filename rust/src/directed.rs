//! The pose and look a director holds her in, and how she gets from one to the next
//! (`src/anime25drig/{directedPose,faceShift}.ts`).
//!
//! Each control has a spring of its own. A change of face starts from where she is and as fast as
//! she is moving, so nothing jumps, fades or plays out: her eyes go first and her head after, past
//! where they are going and back, winding up first and bowing as they go, now and then by way of
//! other looks. Her scores play over it ([`crate::score`]).

use std::f64::consts::PI;

use crate::acting::{ActingField, Life};
use crate::chance::{Chance, unit};
use crate::compose::{Acting, Pose};
use crate::controls::{Channel, Control, PerControl, Range};
use crate::gate::{Owner, Owners};
use crate::score::{BodyPose, Move, Score};

/// How she gets from one look to the next.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shift {
    /// Above 0.
    pub duration_ms: f64,
    /// Between her eyes, her lids, her brows and mouth, her head, and her body.
    pub stagger_ms: f64,
    pub pause_ms: f64,
    /// Of her eyes' aim, her head and body: 1 goes straight there, less goes past it and back.
    pub damping: f64,
    /// How much of the way she first goes the other way.
    pub anticipation: f64,
    /// How far she bows off a straight way, as a share of it.
    pub arc: f64,
    /// How long she heads for a look on the way before turning to the next.
    pub pass_ms: f64,
    /// A move to start with.
    pub motion: Option<Move>,
}

impl Shift {
    /// How long until `control` sets off from `from` to `to`, driver values of it, and how quickly
    /// it gets there, as a spring's rate: a far way takes longer.
    fn timing(&self, control: Control, range: Range, from: f64, to: f64) -> (f64, f64) {
        let span = (control.driven(range.max) - control.driven(range.min)).abs();
        let share = ((to - from).abs() / if span == 0.0 { 1.0 } else { span }).min(1.0);
        let seconds = (self.duration_ms / 1000.0) * (0.6 + 0.8 * share);
        let delay = (self.pause_ms + f64::from(control.stage()) * self.stagger_ms) / 1000.0;
        (delay, 6.0 / seconds)
    }
}

/// A look her face holds.
#[derive(Debug, Clone, PartialEq)]
pub struct Look {
    pub name: String,
    pub life: Option<Life>,
}

/// How a director holds her: a pose, a look, how she gets there, and the looks on the way.
#[derive(Debug, Clone, PartialEq)]
pub struct Held {
    pub pose: Option<BodyPose>,
    pub look: Option<Look>,
    pub shift: Shift,
    /// The looks on the way, but not the one she is on her way to: a pose does not say whose it is.
    pub via: Vec<BodyPose>,
}

/// The driver's value of each control, and her back hair's sway, which goes with her front hair's.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Driven {
    pub controls: PerControl<f64>,
    pub back_hair: f64,
}

/// How long she may take into a pose, in milliseconds.
const TAKES_WITHIN_MS: [f64; 2] = [80.0, 2000.0];
const HOLDS_AT_MOST_MS: f64 = 15_000.0;

/// Whether `time` can be a moment on her clock: past thirty years a frame is too short to tell.
fn on_the_clock(time: f64) -> bool {
    time.abs() < 1e9
}

/// Looks with no feeling of their own.
const CALM: [&str; 5] = ["plain", "content", "tender", "smug", "teasing"];
/// A standing figure takes this share of the head tilts a look sways with: a bust's gentle tilt tips
/// a whole figure off its upright, and to and fro it reads as slouching about.
const STANDING_TILT: f64 = 0.35;
/// Lids going faster than this, in openings a second, are on their way open or shut.
const LIDS_MOVING: f64 = 0.8;

#[derive(Debug, Clone, Copy)]
struct Axis {
    value: f64,
    velocity: f64,
    weight: f64,
    weight_velocity: f64,
    /// Its own rate, and when it sets off, since a change of face.
    pace: Option<(f64, f64)>,
    momentum: Option<Momentum>,
}

#[derive(Debug, Clone, Copy)]
struct Momentum {
    damping: f64,
    /// A velocity the other way, given as it sets off.
    wind_up: f64,
    from: f64,
    to: f64,
    /// How far it bows, below 0 to the other side.
    arc: f64,
}

impl Axis {
    fn at(value: f64) -> Axis {
        Axis {
            value,
            velocity: 0.0,
            weight: 0.0,
            weight_velocity: 0.0,
            pace: None,
            momentum: None,
        }
    }
}

/// The way to a look by way of others.
#[derive(Debug, Clone)]
struct Route {
    ahead: Vec<BodyPose>,
    held: Held,
    /// When she turns to the next.
    at: f64,
}

#[derive(Debug, Clone)]
pub struct Directed {
    ranges: PerControl<Range>,
    has: PerControl<bool>,
    /// She stands, a whole figure.
    standing: bool,
    asked: Option<Held>,
    route: Option<Route>,
    pose: Option<BodyPose>,
    until: f64,
    transition_seconds: f64,
    axes: PerControl<Option<Axis>>,
    /// The controls of a change of face, to carry on from where they are.
    shifting: Option<(Vec<Control>, Shift)>,
    acting: ActingField,
    /// What she last showed, and how fast it was moving.
    shown: Option<PerControl<(f64, f64)>>,
    stepped_at: f64,
    shown_at: f64,
    owners: Owners,
    touch: f64,
    /// How far her cues are out, and what of her they move.
    cues: f64,
    cued: PerControl<bool>,
}

impl Directed {
    /// With `ranges`, how far each control goes. She shows none until told which she has.
    pub fn new(ranges: PerControl<Range>) -> Directed {
        Directed {
            ranges,
            has: PerControl::default(),
            standing: false,
            asked: None,
            route: None,
            pose: None,
            until: f64::INFINITY,
            transition_seconds: 0.3,
            axes: PerControl::default(),
            shifting: None,
            acting: ActingField::new(ranges),
            shown: None,
            stepped_at: 0.0,
            shown_at: 0.0,
            owners: Owners::default(),
            touch: 0.0,
            cues: 0.0,
            cued: PerControl::default(),
        }
    }

    pub fn set_controls(&mut self, has: PerControl<bool>) {
        self.has = has;
    }

    pub fn set_standing(&mut self, standing: bool) {
        self.standing = standing;
    }

    pub fn set_speaking(&mut self, speaking: bool) {
        self.acting.set_speaking(speaking);
    }

    /// Who holds her, and how far her reaction to a touch is out.
    pub fn set_owners(&mut self, owners: Owners, touch: f64) {
        self.owners = owners;
        self.touch = share(touch);
    }

    /// What her cues ask of her now, and how far they are out: they borrow what they move of what
    /// is held, which goes on under them.
    pub fn set_cues(&mut self, acting: &Acting, out: f64) {
        self.cues = share(out);
        self.cued =
            PerControl::of(|control| self.cues > 0.0 && self.axes[control].is_some() && control.moved_by(acting));
    }

    /// Whether she holds a look with a feeling of its own, not a mild smile.
    pub fn holds_feeling(&self) -> bool {
        let look = self.asked.as_ref().and_then(|held| held.look.as_ref());
        look.is_some_and(|look| !CALM.contains(&look.name.as_str()))
    }

    /// Whether her lids are on their way open or shut: a blink on top would read as a flutter.
    pub fn lids_moving(&self) -> bool {
        self.shown.is_some_and(|shown| {
            [Control::EyeOpenLeft, Control::EyeOpenRight]
                .iter()
                .any(|&lid| shown[lid].1.abs() > LIDS_MOVING)
        })
    }

    /// How far `control` is directed now, by what is held or a score.
    pub fn weight(&self, control: Control) -> f64 {
        let held = self.axes[control].map_or(0.0, |axis| axis.weight);
        held.max(self.acting.weight(control)) * self.left(control)
    }

    /// How much of what is directed of `control` her cues, her reaction to a touch, or someone
    /// trying her out leave.
    fn left(&self, control: Control) -> f64 {
        match self.owner(control) {
            Owner::Preview => 0.0,
            Owner::Performance => 1.0 - self.touch.max(if self.cued[control] { self.cues } else { 0.0 }),
            _ => 1.0,
        }
    }

    /// Who holds it. No performance holds her mouth.
    fn owner(&self, control: Control) -> Owner {
        match control.channel() {
            Channel::Mouth => Owner::Idle,
            Channel::Expression => self.owners.expression,
            Channel::Gaze => self.owners.gaze,
            Channel::HeadBody => self.owners.head_body,
        }
    }

    /// Holds her as asked, from `time`. A host may ask the same every frame: it neither turns back
    /// to the first look on the way nor starts over. Once the hold has run out, the same asked again
    /// takes the pose up again, but not by way of those looks.
    ///
    /// A pose is taken as far as each control goes; one with a number in it that is not one, not at
    /// all.
    pub fn hold(&mut self, mut held: Held, time: f64, chance: Chance) {
        if !on_the_clock(time) {
            return;
        }
        held.pose = held.pose.and_then(|pose| self.within(pose));
        held.via = held.via.into_iter().filter_map(|pose| self.within(pose)).collect();
        let again = self.asked.as_ref() == Some(&held);
        if again && (self.route.is_some() || time < self.until) {
            return;
        }
        self.asked = Some(held.clone());
        let via = if again { Vec::new() } else { held.via.clone() };
        self.set_out(held, via, time, false, chance);
    }

    fn within(&self, mut pose: BodyPose) -> Option<BodyPose> {
        for (control, value) in &mut pose.targets {
            let range = self.ranges[*control];
            *value = value.is_finite().then(|| value.clamp(range.min, range.max))?;
        }
        let timed = pose.transition_ms.is_finite() && pose.hold_ms.is_finite();
        pose.transition_ms = pose.transition_ms.clamp(TAKES_WITHIN_MS[0], TAKES_WITHIN_MS[1]);
        pose.hold_ms = pose.hold_ms.clamp(0.0, HOLDS_AT_MOST_MS);
        timed.then_some(pose)
    }

    fn set_out(&mut self, held: Held, via: Vec<BodyPose>, time: f64, on_the_way: bool, chance: Chance) {
        self.route = None;
        let mut via = via.into_iter();
        if let Some(first) = via.next() {
            // She turns to the next before she gets there, so the way bends through them; a look
            // passed through has no life.
            self.head_for(Some(first), None, held.shift, time, on_the_way, chance);
            let pause_ms = if on_the_way { 0.0 } else { held.shift.pause_ms };
            self.route = Some(Route {
                ahead: via.collect(),
                at: time + (pause_ms + held.shift.pass_ms) / 1000.0,
                held,
            });
        } else {
            self.head_for(held.pose, held.look, held.shift, time, on_the_way, chance);
        }
    }

    fn head_for(
        &mut self,
        pose: Option<BodyPose>,
        look: Option<Look>,
        shift: Shift,
        time: f64,
        on_the_way: bool,
        chance: Chance,
    ) {
        let life = look.as_ref().and_then(|look| {
            let life = look.life.as_ref().filter(|life| !life.beats.is_empty())?;
            Some((
                look.name.as_str(),
                if self.standing { upright(life) } else { life.clone() },
            ))
        });
        let left = self
            .acting
            .hold(life.as_ref().map(|(name, life)| (*name, life)), time, chance);
        let same = pose.is_some() && time < self.until && pose == self.pose;
        if !same || !left.is_empty() {
            let targets = [&self.pose, &pose].into_iter().flatten().flat_map(|pose| &pose.targets);
            let (mut controls, _) = self.shifting.take().unwrap_or((Vec::new(), shift));
            for control in targets.map(|(control, _)| *control).chain(left) {
                if !controls.contains(&control) {
                    controls.push(control);
                }
            }
            // On the way, she neither waits nor winds up nor starts again.
            let shift = if on_the_way {
                Shift {
                    pause_ms: 0.0,
                    anticipation: 0.0,
                    motion: None,
                    ..shift
                }
            } else {
                shift
            };
            self.shifting = Some((controls, shift));
        }
        if same {
            return;
        }
        self.until = f64::INFINITY;
        if let Some(pose) = &pose {
            self.transition_seconds = pose.transition_ms / 1000.0;
            if pose.hold_ms > 0.0 {
                self.until = time + pose.hold_ms / 1000.0;
            }
        }
        self.pose = pose;
    }

    /// Plays a score over it, whose times are on the clock that says `now_ms` at `time`.
    pub fn play(&mut self, score: &Score, time: f64, now_ms: f64) {
        if on_the_clock(time) && now_ms.is_finite() {
            self.acting.play(score, time, now_ms);
        }
    }

    /// On to `time`, `dt` seconds after the last; `base` as she is without it.
    pub fn step(&mut self, dt: f64, time: f64, base: &Driven, chance: Chance) {
        if !(dt > 0.0 && dt.is_finite() && on_the_clock(time)) {
            return;
        }
        if let Some(Route { ahead, held, .. }) = self.route.take_if(|route| time >= route.at) {
            self.set_out(held, ahead, time, true, chance);
        }
        if time >= self.until {
            self.pose = None;
        }
        self.acting.step(dt, time, &self.has, chance);
        let mut goals = PerControl::<Option<f64>>::default();
        for &(control, value) in self.pose.iter().flat_map(|pose| &pose.targets) {
            if self.has[control] {
                goals[control] = Some(control.driven(value));
                self.axes[control].get_or_insert(Axis::at(base.controls[control]));
            }
        }
        for control in Control::ALL {
            if self.owner(control) == Owner::Preview {
                continue;
            }
            let Some(axis) = &mut self.axes[control] else { continue };
            let goal = goals[control];
            let (rate, sets_off) = axis.pace.unwrap_or((6.0 / self.transition_seconds, f64::NEG_INFINITY));
            // Until its turn in a change of face, it eases to a stop where it is.
            let waits = time < sets_off;
            let mut damping = 1.0;
            if let Some(momentum) = &mut axis.momentum {
                damping = momentum.damping;
                if !waits {
                    axis.velocity += std::mem::take(&mut momentum.wind_up);
                }
            }
            let to = if waits {
                axis.value
            } else {
                goal.unwrap_or(base.controls[control])
            };
            (axis.value, axis.velocity) = spring(axis.value, axis.velocity, to, rate, dt, damping);
            let held = if waits || goal.is_some() { 1.0 } else { 0.0 };
            (axis.weight, axis.weight_velocity) = spring(axis.weight, axis.weight_velocity, held, rate, dt, 1.0);
            axis.weight = axis.weight.clamp(0.0, 1.0);
            if goal.is_none() && axis.weight < 0.0001 {
                self.axes[control] = None;
            }
        }
        self.stepped_at = time;
        if let Some((controls, shift)) = self.shifting.take() {
            self.carry_on(&controls, &shift, time, base, chance);
        }
    }

    /// Each of `controls` from where she showed it last and as fast as it was moving, so that this
    /// frame does not move; from there to its new goal, or back to her own pose, at its own pace.
    fn carry_on(&mut self, controls: &[Control], shift: &Shift, time: f64, base: &Driven, chance: Chance) {
        let elapsed = (time - self.shown_at).max(0.0);
        for &control in controls.iter().filter(|control| self.has[**control]) {
            let left = self.left(control);
            if left < 0.02 {
                continue;
            }
            let base = base.controls[control];
            let shown = self.shown.map(|shown| shown[control]);
            let wanted = shown.map_or(base, |(value, velocity)| value + velocity * elapsed);
            // What still lies over it, taken off: the moves, then the beats.
            let pull = self.acting.pull(control);
            let over = pull.weight * left;
            if over > 0.98 {
                continue;
            }
            let offset = control.driven(self.acting.offset(control).unwrap_or(0.0)) * left;
            let under = (wanted - offset - pull.value * over) / (1.0 - over);
            let from = base + (under - base) / left;
            let goal = self.pose.as_ref().and_then(|pose| pose.target(control));
            let to = goal.map_or(base, |goal| control.driven(goal));
            let (delay, rate) = shift.timing(control, self.ranges[control], from, to);
            self.axes[control] = Some(Axis {
                value: from,
                velocity: shown.map_or(0.0, |(_, velocity)| velocity),
                weight: 1.0,
                weight_velocity: 0.0,
                pace: Some((rate, time + delay)),
                momentum: control.carries_momentum().then(|| Momentum {
                    damping: shift.damping,
                    wind_up: -shift.anticipation * (to - from) * rate,
                    from,
                    to,
                    arc: shift.arc * if unit(chance) < 0.5 { -1.0 } else { 1.0 },
                }),
            });
        }
        if let Some(motion) = shift.motion {
            self.acting.add(motion, time);
        }
    }

    /// Puts what is directed on `driven`, to look at. While she is `voiced`, her voice keeps her
    /// mouth. What is `riding`, her breath and the beats of her voice, stays on top of what is
    /// held: a held tilt still nods as she talks.
    pub fn write(&self, driven: &mut Driven, voiced: bool, riding: &Pose) {
        let highest = highest(driven);
        self.lay_on(driven, voiced, riding);
        level(driven, highest);
    }

    /// The same as what she shows this frame, which the next change of face carries on from.
    pub fn show(&mut self, driven: &mut Driven, voiced: bool, riding: &Pose) {
        let highest = highest(driven);
        self.lay_on(driven, voiced, riding);
        let elapsed = self.stepped_at - self.shown_at;
        let last = self.shown.filter(|_| elapsed > 0.0);
        self.shown = Some(PerControl::of(|control| {
            let value = driven.controls[control];
            let velocity = last.map_or(0.0, |last| (value - last[control].0) / elapsed);
            (value, velocity)
        }));
        self.shown_at = self.stepped_at;
        level(driven, highest);
    }

    fn lay_on(&self, driven: &mut Driven, voiced: bool, riding: &Pose) {
        let hers = |control: Control| voiced && (control.articulates() || control == Control::Maniac);
        let mut pull = |control: Control, value: f64, weight: f64| {
            let now = &mut driven.controls[control];
            *now += (value - *now + control.posed(riding)) * weight;
            if control == Control::HairSway {
                driven.back_hair += (value * 0.5 - driven.back_hair) * weight;
            }
        };
        for control in Control::ALL.into_iter().filter(|&control| !hers(control)) {
            let left = self.left(control);
            if let Some(axis) = self.axes[control] {
                pull(control, axis.value, axis.weight * left);
            }
            let beats = self.acting.pull(control);
            pull(control, beats.value, beats.weight * left);
        }
        for control in Control::ALL {
            if let Some(offset) = self.acting.offset(control) {
                let now = &mut driven.controls[control];
                *now += control.driven(offset) * self.left(control);
                if matches!(control, Control::EyeOpenLeft | Control::EyeOpenRight) {
                    *now = now.clamp(0.0, 1.0);
                }
            }
        }
        for (control, bow) in Control::ALL.into_iter().filter_map(|control| self.bow(control)) {
            if self.has[control] {
                driven.controls[control] += control.driven(bow) * self.left(control);
            }
        }
    }

    /// How far `control`, on its way in a change of face, bows another off its straight line.
    fn bow(&self, control: Control) -> Option<(Control, f64)> {
        let (onto, share, sided) = control.arc()?;
        let axis = self.axes[control]?;
        let Momentum { from, to, arc, .. } = axis.momentum?;
        let way = to - from;
        if arc == 0.0 || way.abs() < 0.02 {
            return None;
        }
        let done = ((axis.value - from) / way).clamp(0.0, 1.0);
        let side = if sided { arc.signum() } else { 1.0 };
        let bow = way.abs() * arc.abs() * share * side * (PI * done).sin();
        Some((onto, bow * axis.weight))
    }
}

/// How high she may rise: past 1 only as far as her host already has her.
fn highest(driven: &Driven) -> f64 {
    driven.controls[Control::TorsoRise].abs().max(1.0)
}

fn level(driven: &mut Driven, highest: f64) {
    let rise = &mut driven.controls[Control::TorsoRise];
    *rise = rise.clamp(-highest, highest);
}

/// `life` for a standing figure.
fn upright(life: &Life) -> Life {
    let mut life = life.clone();
    let poses = life.beats.iter_mut().filter_map(|beat| beat.pose.as_mut());
    for (control, value) in poses.flat_map(|pose| &mut pose.targets) {
        if *control == Control::HeadTilt {
            *value *= STANDING_TILT;
        }
    }
    life
}

fn share(of: f64) -> f64 {
    if of.is_finite() { of.clamp(0.0, 1.0) } else { 0.0 }
}

/// Where a spring toward `goal` has a value and its velocity after `dt`, exactly: without going past
/// it at a `damping` of 1, past it and back below.
fn spring(value: f64, velocity: f64, goal: f64, rate: f64, dt: f64, damping: f64) -> (f64, f64) {
    let away = value - goal;
    if damping >= 0.999 {
        let pull = velocity + rate * away;
        let decay = (-rate * dt).exp();
        return (goal + (away + pull * dt) * decay, (velocity - rate * pull * dt) * decay);
    }
    let swing = rate * (1.0 - damping * damping).sqrt();
    let along = (velocity + damping * rate * away) / swing;
    let decay = (-damping * rate * dt).exp();
    let (sin, cos) = (swing * dt).sin_cos();
    (
        goal + decay * (away * cos + along * sin),
        decay * ((along * swing - damping * rate * away) * cos - (away * swing + damping * rate * along) * sin),
    )
}
