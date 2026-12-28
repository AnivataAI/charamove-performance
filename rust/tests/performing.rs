//! Her performing is the web's (`src/anime25drig/performingRecord.fixture.ts` records it).

use charamove_performance::bearing::{Bearing, Expression, Posture};
use charamove_performance::beats::Timing;
use charamove_performance::compose::{Acting, Face, Pose, Stickers};
use charamove_performance::cues::{Cue, Intent, Interrupt, Resource, lay_out};
use charamove_performance::performing::{Form, Performing, Unit};
use charamove_performance::quality::Quality;
use charamove_performance::stylized::{Acted, Stylized};
use charamove_performance::touch::{Contact, Reaction, acting};
use serde::Deserialize;

/// Everything a cue or a touch asks of her, in the web's order.
type Asked = [f64; 23];

#[derive(Deserialize)]
struct Record {
    stickers: Vec<Vec<GivenStickers>>,
    cues: Vec<(String, f64, Asked, Asked)>,
    touches: Vec<(String, f64, [f64; 5], f64, Asked)>,
    bearings: Vec<(String, String, f64, Asked, [f64; 3])>,
    plans: Vec<Plan>,
    performing: Vec<Step>,
}

/// When, how far each is asked for, and what her acting them out makes of it.
type GivenStickers = (f64, [f64; 5], Vec<f64>);

/// The cues, from when, with what energy, and each as laid out: which, its times, its quality and what it occupies.
type Plan = (Vec<GivenCue>, f64, f64, Vec<(String, [f64; 7], [f64; 8], Vec<String>)>);

/// Which, when, how strong, how quick, its fades, what it does to another, and how much it matters.
type GivenCue = (String, f64, f64, f64, f64, f64, String, f64);

/// Its id, family, form, contact, times, intensity and quality.
type GivenUnit = (String, String, String, [f64; 5], [Option<f64>; 7], f64, [f64; 8]);

/// What moves her now: her looking about left, and how far all, her feelings, her thinking and a touch are out.
type Levels = [f64; 5];

/// Each step's first field is its name.
#[derive(Deserialize)]
#[serde(untagged)]
#[allow(dead_code, clippy::large_enum_variant)]
enum Step {
    Play(String, f64, f64, Vec<GivenUnit>),
    Sample(
        String,
        f64,
        [f64; 10],
        bool,
        Asked,
        Levels,
        Option<[f64; 8]>,
        Option<(String, String)>,
    ),
    /// Stopped when, or attentive how much.
    At(String, Option<f64>),
    New([String; 1]),
}

fn record() -> Record {
    serde_json::from_str(include_str!("../fixtures/performing.json")).expect("the record reads")
}

fn same(ours: &[f64], webs: &[f64], at: impl std::fmt::Debug) {
    assert_eq!(ours.len(), webs.len(), "at {at:?}");
    for (index, (our, web)) in ours.iter().zip(webs).enumerate() {
        assert!(
            (our - web).abs() < 1e-9,
            "value {index} at {at:?}: {our}, the web's {web}"
        );
    }
}

fn asked(a: &Acting) -> Asked {
    assert_eq!(a.pose.angle_x, 0.0);
    [
        a.pose.brow,
        a.brow_tilt,
        a.eye_open,
        a.eye_dizzy,
        a.eye_squeeze,
        a.eye_cry,
        a.pose.eye_x,
        a.pose.eye_y,
        a.mouth_form,
        a.iris,
        a.pose.angle_y,
        a.pose.angle_z,
        a.pose.body,
        a.pose.arm_y,
        a.pose.arm_pos,
        a.bust,
        a.eye_smile,
        a.eye_wide,
        a.stickers.anger,
        a.stickers.speechless,
        a.stickers.maniac,
        a.stickers.silly,
        a.stickers.lovestruck,
    ]
}

fn quality([extent, tempo, power, fluidity, directness, rebound, asymmetry, density]: [f64; 8]) -> Quality {
    Quality {
        extent,
        tempo,
        power,
        fluidity,
        directness,
        rebound,
        asymmetry,
        density,
    }
}

fn quality_values(q: &Quality) -> [f64; 8] {
    [
        q.extent,
        q.tempo,
        q.power,
        q.fluidity,
        q.directness,
        q.rebound,
        q.asymmetry,
        q.density,
    ]
}

fn contact([x, y, stroke_x, stroke_y, caress]: [f64; 5]) -> Contact {
    Contact {
        x,
        y,
        stroke_x,
        stroke_y,
        caress,
    }
}

fn faces([anger, speechless, maniac, silly, lovestruck]: [f64; 5]) -> Stickers {
    Stickers {
        anger,
        speechless,
        maniac,
        silly,
        lovestruck,
    }
}

fn acted(a: &Acted) -> Vec<f64> {
    let (f, p, s) = (&a.faces, &a.pose, &a.symbols);
    vec![
        f.anger,
        f.speechless,
        f.maniac,
        f.silly,
        f.lovestruck,
        p.pose.brow,
        p.brow_tilt_l,
        p.brow_tilt_r,
        p.brow_tilt,
        p.eye_open,
        p.pose.eye_x,
        p.pose.eye_y,
        p.iris,
        p.mouth_form,
        p.mouth_open,
        p.mouth_cy,
        p.mouth_cang,
        p.mouth_scale,
        s.maniac_upper_mouth,
        a.maniac_head,
        s.silly_eye_scale,
        s.silly_iris[0][0],
        s.silly_iris[0][1],
        s.silly_iris[1][0],
        s.silly_iris[1][1],
        s.silly_mouth_open,
        a.silly_head,
        s.lovestruck_heart_scale,
        s.lovestruck_face_scale,
        s.lovestruck_drool_y,
        p.lovestruck_mouth_open,
        p.lovestruck_mouth_round,
        p.lovestruck_mouth_scale,
        a.lovestruck_head,
        p.pose.angle_x,
        p.pose.angle_y,
        p.pose.angle_z,
        p.pose.body,
        a.ambient,
        s.anger_mark_scale,
        s.anger_mark_offset_y,
        s.anger_mark_rotation,
        s.sweat_scale,
        s.sweat_offset[0],
        s.sweat_offset[1],
        s.sweat_rotation,
    ]
}

#[test]
fn her_sticker_faces_are_acted_out_as_on_the_web() {
    let runs = record().stickers;
    assert_eq!(runs.len(), 7);
    for (run, frames) in runs.iter().enumerate() {
        let mut stylized = Stylized::default();
        for (at, (seconds, wanted, motion)) in frames.iter().enumerate() {
            same(
                &acted(&stylized.sample(*seconds, &faces(*wanted))),
                motion,
                (run, at, wanted),
            );
        }
    }
}

#[test]
fn each_cue_asks_of_her_what_it_does_on_the_web() {
    let cues = record().cues;
    assert_eq!(cues.len(), Intent::ALL.len() * 6);
    for (name, intensity, plain, shown) in &cues {
        let intent = Intent::parse(name).expect("a cue");
        same(&asked(&intent.acting(*intensity)), plain, (name, intensity));
        same(&asked(&intent.shown(*intensity)), shown, ("shown", name, intensity));
    }
}

#[test]
fn each_reaction_to_a_touch_asks_of_her_what_it_does_on_the_web() {
    let touches = record().touches;
    assert_eq!(touches.len(), Reaction::ALL.len() * 14);
    for (name, amount, at, age, does) in &touches {
        let reaction = Reaction::parse(name).expect("a reaction");
        same(
            &asked(&acting(reaction, *amount, &contact(*at), *age)),
            does,
            (name, amount, at, age),
        );
    }
}

#[test]
fn she_bears_herself_as_on_the_web() {
    let bearings = record().bearings;
    assert_eq!(bearings.len(), Expression::ALL.len() * Posture::ALL.len() * 4);
    for (expression, posture, energy, does, hair) in &bearings {
        let bearing = Bearing {
            expression: Expression::parse(expression).expect("an expression"),
            posture: Posture::parse(posture).expect("a posture"),
            energy: *energy,
        };
        let at = (expression, posture, energy);
        same(&asked(&bearing.acting()), does, at);
        let own = bearing.hair();
        same(&[own.sway, own.sway, own.soft], hair, at);
    }
}

fn resource(resource: &Resource) -> &'static str {
    match resource {
        Resource::Voice => "speech.voice",
        Resource::Mouth => "speech.mouth",
        Resource::Expression => "face.expression",
        Resource::Gaze => "face.gaze",
        Resource::Head => "body.head",
        Resource::Torso => "body.torso",
        Resource::LeftArm => "body.arm.left",
        Resource::RightArm => "body.arm.right",
        Resource::Bust => "secondary.bust",
    }
}

#[test]
fn a_performance_is_laid_out_as_on_the_web() {
    let plans = record().plans;
    assert_eq!(plans.len(), 80);
    for (at, (given, origin, energy, laid)) in plans.iter().enumerate() {
        let cues: Vec<Cue> = given
            .iter()
            .map(
                |(intent, at_ms, intensity, tempo, fade_in_ms, fade_out_ms, interrupt, priority)| Cue {
                    intent: Intent::parse(intent).expect("a cue"),
                    at_ms: *at_ms,
                    intensity: *intensity,
                    tempo: *tempo,
                    fade_in_ms: *fade_in_ms,
                    fade_out_ms: *fade_out_ms,
                    interrupt: match interrupt.as_str() {
                        "replace" => Interrupt::Replace,
                        "if-lower" => Interrupt::IfLower,
                        "queue" => Interrupt::Queue,
                        other => panic!("{other}"),
                    },
                    priority: *priority,
                },
            )
            .collect();
        let placed = lay_out(&cues, *origin);
        assert_eq!(placed.len(), laid.len(), "at {at}");
        for (placed, (intent, times, carried, occupies)) in placed.iter().zip(laid) {
            let cue = placed.cue;
            assert_eq!(cue.intent.name(), intent, "at {at}");
            let t = placed.timing();
            let own = [
                t.start,
                t.ready,
                t.stroke_start,
                t.stroke_peak,
                t.stroke_end,
                t.relax.unwrap(),
                t.end.unwrap(),
            ];
            same(&own, times, (at, intent));
            same(
                &quality_values(&cue.intent.quality(cue.intensity, cue.tempo, *energy)),
                carried,
                (at, intent),
            );
            assert_eq!(
                cue.intent.resources().iter().map(resource).collect::<Vec<_>>(),
                *occupies
            );
        }
    }
}

fn unit((id, family, form, at, times, intensity, carried): &GivenUnit) -> Unit {
    let [start, ready, stroke_start, stroke_peak, stroke_end, relax, end] = *times;
    Unit {
        id: id.clone(),
        form: if family == "touch" {
            Form::Touch(Reaction::parse(form).expect("a reaction"), contact(*at))
        } else {
            Form::Cue(Intent::parse(form).expect("a cue"))
        },
        timing: Timing {
            start: start.unwrap(),
            ready: ready.unwrap(),
            stroke_start: stroke_start.unwrap(),
            stroke_peak: stroke_peak.unwrap(),
            stroke_end: stroke_end.unwrap(),
            relax,
            end,
        },
        intensity: *intensity,
        quality: quality(*carried),
    }
}

#[test]
fn her_cues_and_a_touch_play_as_on_the_web() {
    let steps = record().performing;
    let mut performing = Performing::default();
    let (mut played, mut sampled, mut touched) = (0, 0, 0);
    for (at, step) in steps.iter().enumerate() {
        match step {
            Step::New(name) => {
                assert_eq!(name[0], "new");
                performing = Performing::default();
            }
            Step::Play(_, seconds, now_ms, units) => {
                played += 1;
                performing.play(&units.iter().map(unit).collect::<Vec<_>>(), *seconds, *now_ms);
            }
            Step::At(name, value) => match name.as_str() {
                "stop" => performing.stop(value.unwrap()),
                "attend" => performing.attend(*value),
                other => panic!("{other}"),
            },
            Step::Sample(_, seconds, base, speaking, does, levels, carried, seen) => {
                sampled += 1;
                let [
                    brow,
                    brow_tilt,
                    eye_cry,
                    eye_dizzy,
                    eye_squeeze,
                    anger,
                    speechless,
                    maniac,
                    silly,
                    lovestruck,
                ] = *base;
                let base = Face {
                    pose: Pose {
                        brow,
                        ..Pose::default()
                    },
                    brow_tilt,
                    eye_cry,
                    eye_dizzy,
                    eye_squeeze,
                    stickers: faces([anger, speechless, maniac, silly, lovestruck]),
                    ..Face::default()
                };
                same(&asked(&performing.sample(*seconds, &base, *speaking)), does, at);
                let ambient = performing.ambient();
                let own = performing.levels();
                same(
                    &[ambient, own.active, own.feeling, own.thinking, own.touch_share()],
                    levels,
                    ("levels", at),
                );
                assert_eq!(own.quality.is_some(), carried.is_some(), "at {at}");
                if let (Some(own), Some(web)) = (&own.quality, carried) {
                    same(&quality_values(own), web, ("quality", at));
                }
                let seen = seen.as_ref().map(|(id, reaction)| (id.as_str(), reaction.as_str()));
                assert_eq!(
                    own.seen().map(|(id, reaction)| (id, reaction.name())),
                    seen,
                    "seen at {at}"
                );
                touched += usize::from(seen.is_some());
            }
        }
    }
    assert!(played > 60 && sampled == 540 && touched > 30, "{played} {touched}");
}
