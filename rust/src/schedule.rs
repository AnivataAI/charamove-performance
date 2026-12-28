//! What she is in the middle of (`src/motion/behaviorScheduler.ts`): each behavior planned for her
//! from its start to its end, retimed as far as where it has got to allows, and let go of from there
//! once no plan names it. Whoever admits new cues weighs them against these.

use crate::beats::Timing;
use crate::ease::moment;
use crate::quality::finite_or;

/// Where a behavior is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Phase {
    Planned,
    Preparing,
    Committed,
    Holding,
    Recovering,
    Complete,
}

impl Phase {
    pub fn name(self) -> &'static str {
        match self {
            Phase::Planned => "planned",
            Phase::Preparing => "preparing",
            Phase::Committed => "committed",
            Phase::Holding => "holding",
            Phase::Recovering => "recovering",
            Phase::Complete => "complete",
        }
    }
}

/// One behavior of a plan. Plans that name it again by its `id` go on with it.
#[derive(Debug, Clone, PartialEq)]
pub struct Behavior<T> {
    pub id: String,
    pub timing: Timing,
    /// How broad and quick it is: they set how long it takes to let go.
    pub extent: f64,
    pub tempo: f64,
    /// Whatever else its host knows it by.
    pub what: T,
}

impl<T> Behavior<T> {
    pub fn phase(&self, now_ms: f64) -> Phase {
        let now_ms = moment(now_ms);
        let t = &self.timing;
        if now_ms < t.start {
            Phase::Planned
        } else if now_ms < t.stroke_peak {
            Phase::Preparing
        } else if now_ms < t.stroke_end {
            Phase::Committed
        } else if t.relax.is_none_or(|relax| now_ms < relax) {
            Phase::Holding
        } else if t.end.is_none_or(|end| now_ms < end) {
            Phase::Recovering
        } else {
            Phase::Complete
        }
    }

    /// How long until it ends, in whole milliseconds; none while it has no end.
    pub fn remaining_ms(&self, now_ms: f64) -> Option<f64> {
        self.timing.end.map(|end| (end - now_ms + 0.5).floor().max(0.0))
    }
}

#[derive(Debug, Clone)]
struct Held<T> {
    behavior: Behavior<T>,
    phase: Phase,
    /// Once let go of, it is no longer the one a plan names; those of its points from this one to
    /// its stroke's end that it had yet to reach came as it was let go of.
    dropped: Option<usize>,
}

/// Preparing, it may still adapt, but it does not chase a moving event.
const RETIME_MS: f64 = 160.0;
const RECOVERY_MS: f64 = 180.0;
const RECOVERS_WITHIN: [f64; 2] = [90.0, 420.0];

/// Everything she is in the middle of.
#[derive(Debug, Clone)]
pub struct Schedule<T> {
    held: Vec<Held<T>>,
    /// The plan last given.
    plan: Vec<Behavior<T>>,
}

impl<T> Default for Schedule<T> {
    fn default() -> Self {
        Schedule {
            held: Vec::new(),
            plan: Vec::new(),
        }
    }
}

impl<T: Clone + PartialEq> Schedule<T> {
    /// Her plan as a whole at `now_ms`: what it adds begins, what it retimes moves as far as it can,
    /// and what it leaves out she lets go of. One that ended is gone.
    pub fn frame(&mut self, plan: Vec<Behavior<T>>, now_ms: f64) {
        let now_ms = moment(now_ms);
        if !(self.plan.len() == plan.len() && self.plan.iter().zip(&plan).all(|(was, is)| was.same(is))) {
            if !self.reconcile(&plan, now_ms) {
                self.replace(&plan, now_ms);
            }
            self.plan = plan;
        }
        for held in &mut self.held {
            held.phase = held.behavior.phase(now_ms);
        }
        self.prune(now_ms);
    }

    /// What she is in the middle of and where each is, in the order they started, then were planned.
    pub fn behaviors(&self) -> Vec<(&Behavior<T>, Phase)> {
        let mut all: Vec<_> = self.held.iter().map(|held| (&held.behavior, held.phase)).collect();
        all.sort_by(|(a, _), (b, _)| a.timing.start.total_cmp(&b.timing.start));
        all
    }

    /// False, with nothing changed, when `plan` names again one she has let go of.
    fn reconcile(&mut self, plan: &[Behavior<T>], now_ms: f64) -> bool {
        let anew = |next: &Behavior<T>| {
            self.held.iter().any(|held| {
                let (now, then) = (&held.behavior.timing, &next.timing);
                let ends = (now.relax.is_some(), now.end.is_some()) == (then.relax.is_some(), then.end.is_some());
                held.behavior.id == next.id && (held.dropped.is_some() || !ends)
            })
        };
        if plan.iter().any(anew) {
            return false;
        }
        for next in plan {
            if let Some(held) = self.held.iter_mut().find(|held| held.behavior.id == next.id) {
                held.behavior.retime(&next.timing, now_ms);
            }
        }
        for held in &mut self.held {
            if !plan.iter().any(|next| next.id == held.behavior.id) {
                held.drop_at(now_ms);
            }
        }
        for next in plan {
            match self.held.iter_mut().find(|held| held.behavior.id == next.id) {
                Some(held) => {
                    held.behavior = Behavior {
                        timing: held.behavior.timing,
                        ..next.clone()
                    }
                }
                None => self.held.extend(Held::new(next, now_ms)),
            }
        }
        self.prune(now_ms);
        true
    }

    /// Lets go of everything and begins `plan` afresh.
    fn replace(&mut self, plan: &[Behavior<T>], now_ms: f64) {
        for held in &mut self.held {
            held.drop_at(now_ms);
        }
        for fresh in plan.iter().filter_map(|next| Held::new(next, now_ms)) {
            match self.held.iter_mut().find(|held| held.behavior.id == fresh.behavior.id) {
                Some(held) => *held = fresh,
                None => self.held.push(fresh),
            }
        }
        self.prune(now_ms);
    }

    fn prune(&mut self, now_ms: f64) {
        self.held.retain(|held| held.behavior.phase(now_ms) != Phase::Complete);
    }
}

impl<T: Clone> Held<T> {
    /// None when its points are not in order.
    fn new(behavior: &Behavior<T>, now_ms: f64) -> Option<Held<T>> {
        let points = points(&behavior.timing).map(|at| at.map(moment));
        let behavior = Behavior {
            timing: timing(points),
            ..behavior.clone()
        };
        in_order(&points).then(|| Held {
            phase: behavior.phase(now_ms),
            behavior,
            dropped: None,
        })
    }
}

impl<T> Held<T> {
    /// Lets go of it from wherever it has got to; one yet to begin stays as it is.
    fn drop_at(&mut self, now_ms: f64) {
        if self.behavior.phase(now_ms) == Phase::Planned {
            return;
        }
        let recovery = self.behavior.recovery(now_ms);
        let t = &mut self.behavior.timing;
        let mut stroke = [&mut t.ready, &mut t.stroke_start, &mut t.stroke_peak, &mut t.stroke_end];
        let ahead = stroke.iter().position(|at| **at > now_ms).unwrap_or(stroke.len());
        // Let go of again, those it never reached come anew.
        let from = self.dropped.map_or(ahead, |from| from.min(ahead));
        for at in &mut stroke[from..] {
            **at = now_ms;
        }
        (t.relax, t.end) = (Some(now_ms), Some(now_ms + recovery));
        self.phase = Phase::Recovering;
        self.dropped = Some(from);
    }
}

impl<T: PartialEq> Behavior<T> {
    /// Whether both say the same, a number that is not one in the same place too.
    fn same(&self, other: &Self) -> bool {
        let bits = |it: &Self| {
            let timing = points(&it.timing).map(|at| at.map(f64::to_bits));
            (timing, it.extent.to_bits(), it.tempo.to_bits())
        };
        self.id == other.id && self.what == other.what && bits(self) == bits(other)
    }
}

impl<T> Behavior<T> {
    /// How long she takes to let go of it at `now_ms`: longer the more of it is out.
    fn recovery(&self, now_ms: f64) -> f64 {
        let outbound = self.timing.stroke_end - self.timing.start;
        let delivered = if outbound.is_finite() && outbound > 0.0 {
            ((now_ms - self.timing.start) / outbound).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let extent = finite_or(self.extent, 1.0).clamp(0.2, 1.6);
        let tempo = finite_or(self.tempo, 1.0).clamp(0.45, 1.7);
        let [least, most] = RECOVERS_WITHIN;
        ((RECOVERY_MS * (0.45 + 0.55 * delivered) * extent / tempo).clamp(least, most) + 0.5).floor()
    }

    /// Moves each of its points toward `to`, one at a time: not one already passed, one it is
    /// preparing for only a little, and none past its neighbors.
    fn retime(&mut self, to: &Timing, now_ms: f64) {
        for (role, requested) in points(to).into_iter().enumerate() {
            let before = points(&self.timing);
            let (Some(at), Some(requested)) = (before[role], requested) else {
                continue;
            };
            let phase = self.phase(now_ms);
            let passed = match phase {
                Phase::Complete | Phase::Recovering => true,
                Phase::Committed | Phase::Holding => role < 5,
                Phase::Planned | Phase::Preparing => false,
            };
            if at == requested || !requested.is_finite() || passed {
                continue;
            }
            let mut next = requested.max(0.0);
            if phase == Phase::Preparing {
                next = next.min(at + RETIME_MS).max(at - RETIME_MS);
            }
            let least = before[..role].iter().rev().flatten().next().copied().unwrap_or(0.0);
            let most = before[role + 1..]
                .iter()
                .flatten()
                .next()
                .copied()
                .unwrap_or(f64::INFINITY);
            next = next.min(most).max(least);
            let mut after = before;
            after[role] = Some(next);
            if in_order(&after) {
                self.timing = timing(after);
            }
        }
    }
}

fn points(t: &Timing) -> [Option<f64>; 7] {
    let always = [t.start, t.ready, t.stroke_start, t.stroke_peak, t.stroke_end].map(Some);
    let [start, ready, stroke_start, stroke_peak, stroke_end] = always;
    [start, ready, stroke_start, stroke_peak, stroke_end, t.relax, t.end]
}

fn timing([start, ready, stroke_start, stroke_peak, stroke_end, relax, end]: [Option<f64>; 7]) -> Timing {
    let always = |at: Option<f64>| at.unwrap_or(f64::INFINITY);
    Timing {
        start: always(start),
        ready: always(ready),
        stroke_start: always(stroke_start),
        stroke_peak: always(stroke_peak),
        stroke_end: always(stroke_end),
        relax,
        end,
    }
}

fn in_order(points: &[Option<f64>; 7]) -> bool {
    let known: Vec<f64> = points.iter().flatten().copied().collect();
    known.windows(2).all(|pair| pair[1] >= pair[0])
}
