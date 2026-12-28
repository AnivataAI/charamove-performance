//! Her as a director has her is the web's (`src/anime25drig/directedRecord.fixture.ts` records it).

use std::collections::BTreeMap;

use charamove_performance::acting::{Life, LifeBeat};
use charamove_performance::compose::Pose;
use charamove_performance::controls::{COUNT, Control, PerControl, Range};
use charamove_performance::cues::Intent;
use charamove_performance::directed::{Directed, Driven, Held, Look, Shift};
use charamove_performance::gate::{Owner, Owners};
use charamove_performance::score::{Beat, BodyPose, Kind, Move, Placed, Score, Side, Timeline, Utterance, direction};
use serde::Deserialize;

#[derive(Deserialize)]
struct Record {
    controls: Vec<GivenControl>,
    kinds: Vec<(String, Vec<String>)>,
    looks: Vec<(String, GivenPose, Option<GivenLife>)>,
    shifts: Vec<(String, [f64; 7], Option<GivenMove>)>,
    /// How long each takes, and what it does when.
    moves: Vec<(GivenMove, f64, Vec<GivenOffsets>)>,
    timelines: Vec<Vec<Told>>,
    /// The draws' seed, whether she stands, what she has, and what happens.
    runs: Vec<(u32, bool, Vec<bool>, Vec<Step>)>,
}

/// Its name, least, most and rest, and values with what each is in the driver.
type GivenControl = (String, f64, f64, f64, Vec<[f64; 2]>);
/// When, how much of her it moves, and where to.
type GivenOffsets = (f64, f64, Vec<(String, f64)>);

/// Its targets, and how long it takes and is held.
type GivenPose = (Vec<(String, f64)>, f64, f64);
/// Its kind, side and direction, and how far, how often and how quick.
type GivenMove = (String, Option<String>, Option<String>, f64, f64, f64);
/// How long a round is, and when each beat is, and what.
type GivenLife = (f64, Vec<(f64, Option<GivenPose>, Option<GivenMove>)>);
/// Which, and each beat placed: which of its, and when.
type Scored = Option<(i64, Vec<(usize, f64)>)>;

/// Each one's first field is its name.
#[derive(Deserialize)]
#[serde(untagged)]
#[allow(dead_code)]
enum Told {
    /// When, for which message, its period, its beats' words, times and offsets, and what is played.
    Set(
        String,
        f64,
        Option<String>,
        Option<f64>,
        Vec<(Option<String>, f64, f64)>,
        Scored,
    ),
    /// When, which message's, which, its text, its start, its length and its accents, and what is played.
    Note(String, f64, String, String, String, f64, f64, Vec<(usize, f64)>, Scored),
    Clear(String, Scored),
}

#[derive(Deserialize)]
#[serde(untagged)]
#[allow(dead_code)]
enum Step {
    Hold(String, Option<GivenPose>, Option<String>, String, Vec<String>),
    Score(
        String,
        i64,
        f64,
        Option<f64>,
        Vec<(f64, Option<GivenPose>, Option<GivenMove>)>,
    ),
    Owners(String, String, String, String, f64),
    Cues(String, String, f64),
    Base(String, Vec<f64>, f64),
    /// How long since the last, when, whether she is voiced, what rides on it, then what is so: what is
    /// not as it was, her back hair, her lids moving and her feeling, and how far three are directed.
    On(
        String,
        f64,
        f64,
        bool,
        Option<[f64; 9]>,
        Vec<(usize, f64)>,
        f64,
        [bool; 2],
        [f64; 3],
    ),
}

fn record() -> Record {
    serde_json::from_str(include_str!("../fixtures/directed.json")).expect("the record reads")
}

fn near(ours: f64, theirs: f64, at: &str) {
    assert!(
        (ours - theirs).abs() <= 1e-9 * theirs.abs().max(1.0),
        "{at}: {ours}, recorded as {theirs}"
    );
}

fn control(name: &str) -> Control {
    Control::parse(name).expect(name)
}

fn pose((targets, transition_ms, hold_ms): &GivenPose) -> BodyPose {
    BodyPose {
        targets: targets.iter().map(|(name, value)| (control(name), *value)).collect(),
        transition_ms: *transition_ms,
        hold_ms: *hold_ms,
    }
}

fn motion((kind, side, way, amount, count, tempo): &GivenMove) -> Move {
    Move {
        kind: Kind::parse(kind).expect(kind),
        side: side.as_ref().map(|side| Side::parse(side).expect(side)),
        direction: way.as_ref().map(|way| direction(way).expect(way)),
        amount: *amount,
        count: *count,
        tempo: *tempo,
    }
}

fn ranges(record: &Record) -> PerControl<Range> {
    let mut ranges = [Range {
        min: 0.0,
        max: 0.0,
        rest: 0.0,
    }; COUNT];
    for (name, min, max, rest, _) in &record.controls {
        ranges[control(name) as usize] = Range {
            min: *min,
            max: *max,
            rest: *rest,
        };
    }
    PerControl(ranges)
}

#[test]
fn what_may_be_asked_of_her_is_the_same() {
    let record = record();
    assert_eq!(record.controls.len(), COUNT);
    for (name, .., values) in &record.controls {
        let control = control(name);
        assert_eq!(control.name(), name);
        for [value, driven] in values {
            near(control.driven(*value), *driven, name);
        }
    }
    for (name, moved) in &record.kinds {
        let ours = Kind::parse(name).expect(name).controls();
        assert_eq!(
            ours.iter().map(|control| control.name()).collect::<Vec<_>>(),
            *moved,
            "{name}"
        );
    }
}

#[test]
fn each_move_goes_and_comes_back_the_same() {
    for (i, (given, seconds, at)) in record().moves.iter().enumerate() {
        let motion = motion(given);
        let what = format!("move {i}, {}", given.0);
        near(motion.seconds(), *seconds, &what);
        for (elapsed, share, offsets) in at {
            let what = format!("{what} at {elapsed}");
            let mut ours = Vec::new();
            near(
                motion.at(*elapsed, |control, offset| ours.push((control, offset))),
                *share,
                &what,
            );
            assert_eq!(ours.len(), offsets.len(), "{what}");
            for ((ours, offset), (theirs, wanted)) in ours.iter().zip(offsets) {
                assert_eq!(ours.name(), theirs, "{what}");
                near(*offset, *wanted, &what);
            }
        }
    }
}

#[test]
fn each_beat_finds_the_same_moment() {
    for (run, told) in record().timelines.into_iter().enumerate() {
        let mut timeline = Timeline::default();
        let mut playing: Option<Score> = None;
        for (i, told) in told.into_iter().enumerate() {
            let (ours, theirs) = match told {
                Told::Set(_, now_ms, message, again_ms, beats, theirs) => {
                    let beats = beats.into_iter().map(|(text, at_ms, offset_ms)| Beat {
                        text,
                        at_ms,
                        offset_ms,
                        pose: None,
                        motion: None,
                    });
                    let score = timeline.set(beats.collect(), message, now_ms, again_ms);
                    if again_ms.is_none() {
                        playing.clone_from(&score);
                    }
                    (score, theirs)
                }
                Told::Note(_, now_ms, message, id, text, started_ms, duration_ms, accents, theirs) => {
                    let utterance = Utterance {
                        message,
                        id,
                        text,
                        started_ms,
                        duration_ms,
                        accents,
                    };
                    if let Some(score) = timeline.note(utterance, now_ms) {
                        assert_ne!(
                            Some(&score),
                            playing.as_ref(),
                            "timeline {run}, {i}: told only of a change"
                        );
                        playing = Some(score);
                    }
                    (playing.clone(), theirs)
                }
                Told::Clear(_, theirs) => {
                    timeline.clear();
                    playing = None;
                    (None, theirs)
                }
            };
            let what = format!("timeline {run}, {i}");
            let ours = ours.map(|score| (score.id, score.beats));
            assert_eq!(ours.is_some(), theirs.is_some(), "{what}");
            let (Some((id, beats)), Some((wanted, at))) = (ours, theirs) else {
                continue;
            };
            assert_eq!((id, beats.len()), (wanted, at.len()), "{what}");
            for (beat, (index, at_ms)) in beats.iter().zip(at) {
                assert_eq!(beat.index, index, "{what}");
                near(beat.at_ms, at_ms, &what);
            }
        }
    }
}

/// The draws the record is made with.
fn draws(seed: u32) -> impl FnMut() -> f64 {
    let mut state = seed;
    move || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(state) / 4_294_967_296.0
    }
}

#[test]
fn held_and_scored_she_moves_the_same() {
    let record = record();
    let looks: BTreeMap<&str, (BodyPose, Option<Life>)> = record
        .looks
        .iter()
        .map(|(name, held, life)| {
            let life = life.as_ref().map(|(period_ms, beats)| Life {
                period_ms: *period_ms,
                beats: beats
                    .iter()
                    .map(|(at_ms, held, moved)| LifeBeat {
                        at_ms: *at_ms,
                        pose: held.as_ref().map(pose),
                        motion: moved.as_ref().map(motion),
                    })
                    .collect(),
            });
            (name.as_str(), (pose(held), life))
        })
        .collect();
    let shifts: BTreeMap<&str, Shift> = record
        .shifts
        .iter()
        .map(|(name, of, moved)| {
            let [duration_ms, stagger_ms, pause_ms, damping, anticipation, arc, pass_ms] = *of;
            let shift = Shift {
                duration_ms,
                stagger_ms,
                pause_ms,
                damping,
                anticipation,
                arc,
                pass_ms,
                motion: moved.as_ref().map(motion),
            };
            (name.as_str(), shift)
        })
        .collect();
    let order: Vec<Control> = record.controls.iter().map(|(name, ..)| control(name)).collect();
    let owner = |name: &str| match name {
        "performance" => Owner::Performance,
        "preview" => Owner::Preview,
        "coSpeech" => Owner::CoSpeech,
        "mood" => Owner::Mood,
        _ => Owner::Idle,
    };

    for (run, (seed, standing, has, steps)) in record.runs.iter().enumerate() {
        let mut directed = Directed::new(ranges(&record));
        let mut chance = draws(*seed);
        directed.set_standing(*standing);
        let mut shows = PerControl::default();
        for (&control, &has) in order.iter().zip(has) {
            shows[control] = has;
        }
        directed.set_controls(shows);
        let mut base = Driven::default();
        // Where the last step left her: what comes before a step comes then.
        let first = steps.iter().find_map(|step| match step {
            Step::On(_, dt, time, ..) => Some(time - dt),
            _ => None,
        });
        let mut now = first.expect("she steps");
        for (i, step) in steps.iter().enumerate() {
            let what = format!("run {run}, {i}");
            match step {
                Step::Hold(_, held, face, shift, via) => {
                    let held = Held {
                        pose: held.as_ref().map(pose),
                        look: face.as_ref().map(|name| Look {
                            name: name.clone(),
                            life: looks[name.as_str()].1.clone(),
                        }),
                        shift: shifts[shift.as_str()],
                        via: via.iter().map(|name| looks[name.as_str()].0.clone()).collect(),
                    };
                    directed.hold(held, now, &mut chance);
                }
                Step::Score(_, id, now_ms, standing, beats) => {
                    let beats = beats.iter().enumerate().map(|(index, (at_ms, held, moved))| Placed {
                        index,
                        at_ms: *at_ms,
                        pose: held.as_ref().map(pose),
                        motion: moved.as_ref().map(motion),
                    });
                    let score = Score {
                        id: *id,
                        beats: beats.collect(),
                        standing: *standing,
                    };
                    directed.play(&score, now, *now_ms);
                }
                Step::Owners(_, expression, gaze, head_body, touch) => {
                    let owners = Owners {
                        expression: owner(expression),
                        gaze: owner(gaze),
                        head_body: owner(head_body),
                    };
                    directed.set_owners(owners, *touch);
                }
                Step::Cues(_, intent, out) => {
                    directed.set_cues(&Intent::parse(intent).expect(intent).acting(1.0), *out);
                }
                Step::Base(_, values, back_hair) => {
                    for (&control, &value) in order.iter().zip(values) {
                        base.controls[control] = value;
                    }
                    base.back_hair = *back_hair;
                }
                Step::On(_, dt, time, voiced, riding, changed, back_hair, [lids, feeling], weights) => {
                    now = *time;
                    let [angle_x, angle_y, angle_z, body, arm_y, arm_pos, eye_x, eye_y, brow] =
                        riding.unwrap_or_default();
                    let riding = Pose {
                        angle_x,
                        angle_y,
                        angle_z,
                        body,
                        arm_y,
                        arm_pos,
                        eye_x,
                        eye_y,
                        brow,
                    };
                    directed.set_speaking(*voiced);
                    directed.step(*dt, now, &base, &mut chance);
                    let mut looked_at = base;
                    directed.write(&mut looked_at, *voiced, &riding);
                    let mut driven = base;
                    directed.show(&mut driven, *voiced, &riding);
                    assert_eq!(looked_at, driven, "{what}: looked at first, she is the same");
                    let changed: BTreeMap<usize, f64> = changed.iter().copied().collect();
                    for (index, &control) in order.iter().enumerate() {
                        let theirs = changed.get(&index).copied().unwrap_or(base.controls[control]);
                        near(driven.controls[control], theirs, &format!("{what}, {}", control.name()));
                    }
                    near(driven.back_hair, *back_hair, &format!("{what}, back hair"));
                    assert_eq!(
                        (directed.lids_moving(), directed.holds_feeling()),
                        (*lids, *feeling),
                        "{what}"
                    );
                    let three = [Control::HeadTurn, Control::BrowLift, Control::GazeHorizontal];
                    for (control, weight) in three.into_iter().zip(weights) {
                        near(
                            directed.weight(control),
                            *weight,
                            &format!("{what}, {}'s weight", control.name()),
                        );
                    }
                }
            }
        }
    }
}

fn swaying(record: &Record) -> Directed {
    let mut directed = Directed::new(ranges(record));
    directed.set_controls(PerControl::of(|_| true));
    let beat = LifeBeat {
        at_ms: 500.0,
        pose: Some(tilted(0.4)),
        motion: None,
    };
    let life = Life {
        period_ms: 6000.0,
        beats: vec![beat],
    };
    let look = Look {
        name: "dreamy".into(),
        life: Some(life),
    };
    let held = Held {
        look: Some(look),
        ..held(tilted(0.2))
    };
    directed.hold(held, 0.0, &mut || 0.5);
    directed
}

fn tilted(value: f64) -> BodyPose {
    BodyPose {
        targets: vec![(Control::HeadTilt, value)],
        transition_ms: 300.0,
        hold_ms: 0.0,
    }
}

fn held(pose: BodyPose) -> Held {
    Held {
        pose: Some(pose),
        look: None,
        shift: Shift {
            duration_ms: 400.0,
            stagger_ms: 60.0,
            pause_ms: 0.0,
            damping: 1.0,
            anticipation: 0.0,
            arc: 0.0,
            pass_ms: 200.0,
            motion: None,
        },
        via: Vec::new(),
    }
}

const FRAME: f64 = 1.0 / 60.0;

/// Woken after a night, she goes on from there, without living through it first.
#[test]
fn a_long_sleep_is_not_made_up_for() {
    let mut directed = swaying(&record());
    let mut draws = 0;
    let mut chance = || {
        draws += 1;
        0.5
    };
    let mut lives = |directed: &mut Directed, from: f64| {
        let mut most: f64 = 0.0;
        for frame in 0..720 {
            directed.step(FRAME, from + f64::from(frame) * FRAME, &Driven::default(), &mut chance);
            let mut driven = Driven::default();
            directed.show(&mut driven, false, &Pose::default());
            most = most.max(driven.controls[Control::HeadTilt]);
        }
        most
    };
    let before = lives(&mut directed, 0.0);
    let after = lives(&mut directed, 40.0 * 3600.0);
    assert!(before > 0.0 && (after - before).abs() < 0.05, "{before} {after}");
    directed.step(FRAME, f64::INFINITY, &Driven::default(), &mut || 0.5);
    directed.step(FRAME, 1e17, &Driven::default(), &mut || 0.5);
    assert!(draws < 500, "{draws}");
}

#[test]
fn what_is_no_pose_is_not_held_and_one_too_far_only_as_far_as_she_goes() {
    let record = record();
    let shown = |asked: &[f64]| {
        let mut directed = Directed::new(ranges(&record));
        directed.set_controls(PerControl::of(|_| true));
        let mut driven = Driven::default();
        for (turn, &value) in asked.iter().enumerate() {
            for frame in 0..180 {
                let time = turn as f64 * 3.0 + f64::from(frame) * FRAME;
                directed.hold(held(tilted(value)), time, &mut || 0.5);
                directed.step(FRAME, time, &Driven::default(), &mut || 0.5);
            }
            driven = Driven::default();
            directed.show(&mut driven, false, &Pose::default());
        }
        driven.controls[Control::HeadTilt]
    };
    let most = ranges(&record)[Control::HeadTilt].max;
    assert_eq!(shown(&[most * 9.0]), shown(&[most]));
    let after = shown(&[f64::NAN, 0.3]);
    assert!((after - shown(&[0.3])).abs() < 1e-6 && after != 0.0, "{after}");
}
