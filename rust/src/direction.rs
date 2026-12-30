//! What she does and when, as whoever directs her decides it (`src/figureDirection.ts`). What is
//! here only carries a decision out; it asks one of these for each.

use crate::chance::Chance;
use crate::clips::{Clip, IdleMood};
use crate::gate::Occupancy;
use crate::thinking::ThinkingPose;

/// What a glance is chosen from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlanceMoment {
    /// The turn edge this look answers, she having just started or finished speaking; none for an idle look.
    pub turn: Option<TurnEdge>,
    pub speaking: bool,
    /// Where her eyes are aimed now, -1 to 1 in rig space; down is positive.
    pub gaze_x: f64,
    pub gaze_y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnEdge {
    Start,
    End,
}

/// How a look's head and torso go along with the eyes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlanceManner {
    /// Share of the sideways head turn the look would recruit (1: all of it).
    pub turn_share: f64,
    /// Scale on the head's travel time.
    pub pace: f64,
    /// The head rolls and the torso follows; otherwise eyes, turn and nod only.
    pub roll_and_torso: bool,
    /// Scale on a new roll.
    pub roll_scale: f64,
    /// 0 to 1: how much the roll walks on from where it is rather than starting afresh.
    pub roll_walk: f64,
    /// How far from upright the roll may go, rig space.
    pub roll_reach: f64,
    /// The roll's travel time as a share of the head's.
    pub roll_pace: f64,
    /// The next look waits for the roll, and for the torso, to arrive.
    pub wait_for_roll: bool,
    pub wait_for_torso: bool,
}

/// Where she looks next, and how.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlanceChoice {
    /// Where her eyes go, -1 to 1 in rig space, down positive; the head and torso follow.
    pub gaze_x: f64,
    pub gaze_y: f64,
    pub manner: GlanceManner,
}

/// Where and when her idle looks go. Every wait is in seconds.
pub trait GlancePicker {
    /// Before the first look once looks start.
    fn first_delay(&mut self, chance: Chance) -> f64;
    /// Before a look once looks come back after being off.
    fn resume_delay(&mut self, chance: Chance) -> f64;
    /// How soon the look that answers her starting (`speaking`) or finishing a line comes, at the latest.
    fn turn_delay(&mut self, speaking: bool, chance: Chance) -> f64;
    /// Before the next look when frames came too late for the looks scheduled.
    fn late_delay(&mut self, chance: Chance) -> f64;
    fn choose(&mut self, moment: &GlanceMoment, chance: Chance) -> GlanceChoice;
    /// How long the look is held once it has arrived.
    fn hold(&mut self, moment: &GlanceMoment, choice: &GlanceChoice, chance: Chance) -> f64;
}

/// One idle clip to play.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IdleChoice {
    pub clip: Clip,
    pub duration: f64,
    /// Which side it goes to: -1 or 1.
    pub direction: f64,
    pub intensity: f64,
    pub mood: Option<IdleMood>,
    /// Rest after the clip before the next is chosen.
    pub rest: f64,
}

/// Which idle clip she plays next, and when. Every wait is in seconds.
pub trait IdlePicker {
    /// Before the first clip once idle life starts.
    fn first_delay(&mut self, chance: Chance) -> f64;
    /// Before a clip once idle life comes back; `displaced` when a live beat had taken the body.
    fn resume_delay(&mut self, displaced: bool, chance: Chance) -> f64;
    fn choose(&mut self, last: Option<Clip>, chance: Chance) -> IdleChoice;
}

/// One shift of a thinking pose: where it goes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThinkingShift {
    /// She looks back at them for a moment, instead of to another thought point.
    pub check_in: bool,
    /// The pose to ease into.
    pub pose: ThinkingPose,
}

/// When a thought moves, and where.
pub trait ThinkingPicker {
    /// Thinking starts at `now`: the seconds before the first shift.
    fn start(&mut self, now: f64, chance: Chance) -> f64;
    /// A shift at `now`, from the pose shown now; `gaze` is where her eyes are aimed without
    /// thinking, which a pose cancels to look straight at them.
    fn shift(&mut self, now: f64, current: &ThinkingPose, gaze: [f64; 2], chance: Chance) -> ThinkingShift;
    /// How long the shift is held once it has arrived (a check-in: once her eyes have).
    fn hold(&mut self, shift: &ThinkingShift, chance: Chance) -> f64;
}

/// What the pose arbiter knows of the moment.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PoseSituation {
    pub speaking: bool,
    pub singing: bool,
    pub thinking: bool,
    /// Her eyes follow the pointer, and it is over her.
    pub pointer_driven: bool,
    /// Her idle life is on.
    pub automation: bool,
    /// 0 to 1, the strongest of her sticker faces.
    pub sticker: f64,
}

/// Each frame, how much room each source of her pose has; who owns which channel, and the
/// smoothing, are [`crate::gate`]'s.
pub trait PoseArbiter {
    fn occupancy(&mut self, elapsed: f64, situation: &PoseSituation) -> Occupancy;
}
