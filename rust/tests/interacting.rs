//! What reaches her and what she is in the middle of are the web's
//! (`src/motion/interactingRecord.fixture.ts` records it).

use charamove_performance::admission::{Admission, Arriving, Refused};
use charamove_performance::bearing::Band;
use charamove_performance::beats::Timing;
use charamove_performance::encounter::{Appraisal, Encounter};
use charamove_performance::gesture::{Gesture, Moment, Observation, Region, Sample, Tracker};
use charamove_performance::schedule::{Behavior, Schedule};
use charamove_performance::touch::Reaction;
use serde::Deserialize;

#[derive(Deserialize)]
struct Record {
    bands: Vec<(f64, f64, String)>,
    schedule: Vec<Vec<Planned>>,
    admission: Vec<Vec<Came>>,
    touching: Vec<Step>,
}

type Points = [Option<f64>; 7];

/// When, the plan (each its id, points, extent and tempo), and a moment after, what she holds: its phase, points and
/// time left.
type Planned = (
    f64,
    Vec<(String, Points, f64, f64)>,
    f64,
    Vec<(String, String, Points, Option<f64>)>,
);

/// Each step's first field is its name.
#[derive(Deserialize)]
#[serde(untagged)]
#[allow(dead_code)]
enum Came {
    Turn(String, u32),
    /// The line, and whether she stops for it.
    Cancel(String, String, bool),
    /// Its turn, source, line, run, name and content, whether she has anything to play of it, and why it is dropped.
    Performance(
        String,
        u32,
        Option<u32>,
        String,
        Option<String>,
        Option<String>,
        Option<String>,
        String,
        bool,
        Option<String>,
    ),
}

/// Its id, moment, gesture, region, duration, distance, speed, repeats and place.
type Observed = (u32, String, String, String, f64, f64, f64, u32, f64, f64);
type Pointer = (i64, f64, f64, Option<String>);
/// The question asked: its number, the region, gesture, duration and repeats.
type Asked = (u32, String, String, f64, u32);
/// What came of the touches: when, the region, gesture, duration, repeats and how she took them.
type Told = (f64, String, String, f64, u32, Option<String>);

#[derive(Deserialize)]
#[serde(untagged)]
#[allow(dead_code)]
enum Step {
    Pointer(
        String,
        f64,
        Pointer,
        Option<Observed>,
        Option<(u32, Option<String>, Option<Asked>)>,
    ),
    Cancel(
        String,
        f64,
        [u8; 0],
        Option<Observed>,
        Option<(u32, Option<String>, Option<Asked>)>,
    ),
    /// Which question is answered, and what it was about if it still holds.
    Answer(String, f64, u32, Option<u32>),
    Told(String, Told),
    New(String, f64),
}

fn record() -> Record {
    serde_json::from_str(include_str!("../fixtures/interacting.json")).expect("the record reads")
}

fn close(ours: f64, theirs: f64, at: &str) {
    assert!(
        (ours - theirs).abs() < 1e-9 * theirs.abs().max(1.0),
        "{at}: {ours}, the web {theirs}"
    );
}

fn region(name: &str) -> Region {
    let all = [Region::Hair, Region::Face, Region::Body, Region::Accessory];
    all.into_iter().find(|region| region.name() == name).expect(name)
}

fn moment(moment: Moment) -> &'static str {
    match moment {
        Moment::Start => "start",
        Moment::Update => "update",
        Moment::End => "end",
        Moment::Cancel => "cancel",
    }
}

#[test]
fn her_mood_has_the_webs_bands() {
    for (mood, arousal, band) in record().bands {
        assert_eq!(Band::of(mood, arousal).name(), band, "{mood}, {arousal}");
    }
}

#[test]
fn she_is_in_the_middle_of_what_the_web_has_her_in() {
    for (run, steps) in record().schedule.into_iter().enumerate() {
        let mut schedule = Schedule::default();
        for (i, (now, plan, then, held)) in steps.into_iter().enumerate() {
            let behavior = |(id, at, extent, tempo): (String, Points, f64, f64)| {
                let [start, ready, stroke_start, stroke_peak, stroke_end] =
                    [0, 1, 2, 3, 4].map(|role| at[role].expect("always there"));
                Behavior {
                    id,
                    timing: Timing {
                        start,
                        ready,
                        stroke_start,
                        stroke_peak,
                        stroke_end,
                        relax: at[5],
                        end: at[6],
                    },
                    extent,
                    tempo,
                    what: (),
                }
            };
            schedule.frame(plan.into_iter().map(behavior).collect(), now);
            let ours: Vec<_> = schedule
                .behaviors()
                .into_iter()
                .map(|(one, phase)| {
                    let t = one.timing;
                    let always = [t.start, t.ready, t.stroke_start, t.stroke_peak, t.stroke_end].map(Some);
                    let mut points = [t.relax; 7];
                    points[..5].copy_from_slice(&always);
                    points[6] = t.end;
                    (one.id.clone(), phase.name().to_owned(), points, one.remaining_ms(then))
                })
                .collect();
            assert_eq!(ours, held, "run {run}, step {i}, at {now}");
        }
    }
}

#[test]
fn she_is_given_the_performances_the_web_gives_her() {
    for (run, steps) in record().admission.into_iter().enumerate() {
        let mut admission = Admission::default();
        for step in steps {
            match step {
                Came::Turn(_, generation) => admission.turn(generation),
                Came::Cancel(_, line, stops) => assert_eq!(admission.cancel(&line), stops, "run {run}, {line}"),
                Came::Performance(_, i, generation, source, message, of, intent, content, plays, why) => {
                    let it = Arriving {
                        generation,
                        source: &source,
                        message: message.as_deref(),
                        run: of.as_deref(),
                        intent: intent.as_deref(),
                        content: &content,
                        once: source == "reply" || source == "proactive",
                    };
                    let ours = match admission.admits(&it) {
                        Err(Refused::Stale) => Some("stale"),
                        Err(Refused::Cancelled) => Some("cancelled"),
                        Err(Refused::Duplicate) => Some("duplicate"),
                        Ok(()) if !plays => Some("rejected"),
                        Ok(()) => {
                            admission.performed(&it);
                            None
                        }
                    };
                    assert_eq!(ours, why.as_deref(), "run {run}, step {i}");
                }
            }
        }
    }
}

#[test]
fn a_touch_is_seen_asked_about_and_told_as_on_the_web() {
    let (mut tracker, mut appraisal, mut encounter) = (Tracker::default(), Appraisal::default(), Encounter::default());
    let observed = |ours: Option<&Observation>, theirs: Option<&Observed>, at: &str| {
        assert_eq!(ours.is_some(), theirs.is_some(), "{at}");
        let (Some(o), Some(t)) = (ours, theirs) else { return };
        assert_eq!(
            (o.id, moment(o.moment), o.gesture.name(), o.region.name(), o.repeats),
            (t.0, &*t.1, &*t.2, &*t.3, t.7),
            "{at}"
        );
        for (ours, theirs) in [
            (o.duration_ms, t.4),
            (o.distance, t.5),
            (o.speed, t.6),
            (o.x, t.8),
            (o.y, t.9),
        ] {
            close(ours, theirs, at);
        }
    };
    for step in record().touching {
        let (does, now, pointer, seen, after) = match step {
            Step::Pointer(does, now, pointer, seen, after) => (does, now, Some(pointer), seen, after),
            Step::Cancel(does, now, _, seen, after) => (does, now, None, seen, after),
            Step::Answer(_, now, number, about) => {
                assert_eq!(appraisal.answered(number, now), about, "answer {number}, at {now}");
                continue;
            }
            Step::Told(_, (now, region, gesture, duration, repeats, shown)) => {
                let over = encounter.over(now).expect("the web tells of it");
                let ours = (
                    over.touch.region.name(),
                    over.touch.gesture.name(),
                    over.touch.duration_ms,
                    over.touch.repeats,
                );
                assert_eq!(
                    ours,
                    (&*region, &*gesture, duration, repeats),
                    "what came of it, at {now}"
                );
                assert_eq!(over.shown.map(Reaction::name), shown.as_deref());
                continue;
            }
            Step::New(..) => {
                (tracker, appraisal, encounter) = (Tracker::default(), Appraisal::default(), Encounter::default());
                continue;
            }
        };
        let at = format!("{does}, at {now}");
        assert_eq!(encounter.over(now), None, "nothing more is told, {at}");
        let sample = pointer.map(|(pointer, x, y, on)| Sample {
            pointer,
            at_ms: now,
            x,
            y,
            region: on.as_deref().map(region),
        });
        let ours = match (&*does, sample) {
            ("begin", Some(sample)) => tracker.begin(sample),
            ("update", Some(sample)) => tracker.update(sample),
            ("end", Some(sample)) => tracker.end(sample),
            _ => tracker.cancel(now),
        };
        observed(ours.as_ref(), seen.as_ref(), &at);
        let (Some(touch), Some((revision, shown, asks))) = (ours, after) else {
            continue;
        };
        let question = appraisal.observe(&touch, revision, now).map(|question| {
            let touch = question.touch;
            (
                question.number,
                touch.region.name().to_owned(),
                touch.gesture.name().to_owned(),
                touch.duration_ms,
                touch.repeats,
            )
        });
        assert_eq!(question, asks, "what is asked, {at}");
        encounter.observe(
            &touch,
            shown.as_deref().map(|name| Reaction::parse(name).expect(name)),
            now,
        );
    }
    assert!(Gesture::Hold.sustained() && !Gesture::Tap.sustained());
}

fn nod(id: &str, at: f64, extent: f64) -> Behavior<()> {
    let timing = Timing {
        start: at,
        ready: at + 100.0,
        stroke_start: at + 150.0,
        stroke_peak: at + 200.0,
        stroke_end: at + 300.0,
        relax: Some(at + 600.0),
        end: Some(at + 900.0),
    };
    Behavior {
        id: id.into(),
        timing,
        extent,
        tempo: 1.0,
        what: (),
    }
}

#[test]
fn a_number_that_is_none_neither_ends_what_she_does_nor_keeps_it_going() {
    let mut schedule = Schedule::default();
    let plan = || vec![nod("a", 0.0, 1.0)];
    schedule.frame(plan(), 250.0);
    schedule.frame(plan(), f64::NAN);
    schedule.frame(plan(), 260.0);
    assert_eq!(schedule.behaviors().len(), 1);
    // Let go of for one with no extent, it is gone in its time.
    for frame in 0..60 {
        schedule.frame(vec![nod("b", 300.0, f64::NAN)], 270.0 + f64::from(frame) * 16.0);
    }
    assert!(schedule.behaviors().iter().all(|(behavior, _)| behavior.id != "a"));
}

#[test]
fn a_line_without_a_name_is_not_cut_off() {
    let mut admission = Admission::default();
    admission.cancel("");
    let arriving = Arriving {
        generation: None,
        source: "reply",
        message: Some(""),
        run: None,
        intent: None,
        content: "{}",
        once: true,
    };
    assert_eq!(admission.admits(&arriving), Ok(()));
}
