//! Her idle life is the web's (`src/anime25drig/idleRecord.fixture.ts` records it): asked the same
//! questions, given the same answers and drawing the same chances, she moves the same.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use charamove_performance::chance::Chance;
use charamove_performance::clips::{Clip, ClipPose, Clips, IdleMood};
use charamove_performance::direction::{
    GlanceChoice, GlanceManner, GlanceMoment, GlancePicker, IdleChoice, IdlePicker, ThinkingPicker, ThinkingShift,
    TurnEdge,
};
use charamove_performance::gate::{Beat, Gate, Gating, Occupancy, Owner, Owners, Scales, Weights};
use charamove_performance::looks::Looks;
use charamove_performance::thinking::{Thinking, ThinkingPose};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Record {
    looks: Part<(f64, bool, bool, Vec<f64>, f64)>,
    clips: Part<ClipFrame>,
    thinking: Part<(f64, bool, [f64; 2], Vec<f64>)>,
    gate: Vec<GateFrame>,
}

/// When, whether clips may play and whether her body is taken; her pose, the clip and its feeling.
type ClipFrame = (f64, bool, bool, Vec<f64>, Option<String>, Option<String>);

/// What whoever directs her was asked, what they were told with it, and what they answered.
type Asked = (String, Vec<Value>, Value);

#[derive(Deserialize)]
struct Part<F> {
    #[serde(default)]
    drawn: Vec<f64>,
    asked: Vec<Asked>,
    frames: Vec<F>,
}

#[derive(Deserialize)]
struct GateFrame(
    f64,
    [String; 3],
    [f64; 7],
    [f64; 4],
    [f64; 4],
    String,
    Vec<f64>,
    Vec<f64>,
);

fn record() -> Record {
    serde_json::from_str(include_str!("../fixtures/idle.json")).expect("the record reads")
}

/// As far as the exponentials and sines of the two may end apart.
const CLOSE: f64 = 1e-9;

fn same(ours: &[f64], webs: &[f64], at: impl std::fmt::Debug) {
    assert_eq!(ours.len(), webs.len(), "at {at:?}");
    for (index, (our, web)) in ours.iter().zip(webs).enumerate() {
        assert!(
            (our - web).abs() < CLOSE,
            "value {index} at {at:?}: {our}, the web's {web}"
        );
    }
}

/// Whoever directed her on the web, answering as they did.
#[derive(Clone)]
struct Director(Rc<RefCell<VecDeque<Asked>>>);

impl Director {
    fn new(asked: Vec<Asked>) -> Self {
        Director(Rc::new(RefCell::new(asked.into())))
    }

    fn ask(&self, question: &str, given: Vec<Value>) -> Value {
        let (asked, with, answer) = self.0.borrow_mut().pop_front().expect("a question the web asked too");
        assert_eq!(question, asked);
        assert_eq!(given.len(), with.len(), "{question}");
        for (ours, webs) in given.iter().zip(&with) {
            match (numbers(ours), numbers(webs)) {
                (Some(ours), Some(webs)) => same(&ours, &webs, question),
                _ => assert_eq!(ours, webs, "{question}"),
            }
        }
        answer
    }

    fn wait(&self, question: &str, given: Vec<Value>) -> f64 {
        self.ask(question, given).as_f64().unwrap()
    }
}

fn numbers(value: &Value) -> Option<Vec<f64>> {
    match value {
        Value::Array(values) => values.iter().map(Value::as_f64).collect(),
        _ => value.as_f64().map(|value| vec![value]),
    }
}

fn number(value: &Value, key: &str) -> f64 {
    value[key].as_f64().unwrap_or_else(|| panic!("{key} in {value}"))
}

fn edge(turn: Option<TurnEdge>) -> Value {
    match turn {
        None => Value::Null,
        Some(TurnEdge::Start) => json!("start"),
        Some(TurnEdge::End) => json!("end"),
    }
}

impl GlancePicker for Director {
    fn first_delay(&mut self, _: Chance) -> f64 {
        self.wait("first", vec![])
    }
    fn resume_delay(&mut self, _: Chance) -> f64 {
        self.wait("resume", vec![])
    }
    fn turn_delay(&mut self, speaking: bool, _: Chance) -> f64 {
        self.wait("turn", vec![json!(speaking)])
    }
    fn late_delay(&mut self, _: Chance) -> f64 {
        self.wait("late", vec![])
    }
    fn choose(&mut self, moment: &GlanceMoment, _: Chance) -> GlanceChoice {
        let given = vec![
            edge(moment.turn),
            json!(moment.speaking),
            json!(moment.gaze_x),
            json!(moment.gaze_y),
        ];
        let answer = self.ask("choose", given);
        let manner = &answer["manner"];
        let is = |key: &str| manner[key].as_bool().unwrap();
        GlanceChoice {
            gaze_x: number(&answer, "gazeX"),
            gaze_y: number(&answer, "gazeY"),
            manner: GlanceManner {
                turn_share: number(manner, "turnShare"),
                pace: number(manner, "pace"),
                roll_and_torso: is("rollAndTorso"),
                roll_scale: number(manner, "rollScale"),
                roll_walk: number(manner, "rollWalk"),
                roll_reach: number(manner, "rollReach"),
                roll_pace: number(manner, "rollPace"),
                wait_for_roll: is("waitForRoll"),
                wait_for_torso: is("waitForTorso"),
            },
        }
    }
    fn hold(&mut self, moment: &GlanceMoment, choice: &GlanceChoice, _: Chance) -> f64 {
        self.wait("hold", vec![edge(moment.turn), json!(choice.gaze_x)])
    }
}

const CLIPS: [(Clip, &str); 10] = [
    (Clip::PostureShift, "postureShift"),
    (Clip::HeadDrift, "headDrift"),
    (Clip::ShoulderEase, "shoulderEase"),
    (Clip::SoftBlink, "softBlink"),
    (Clip::Smile, "smile"),
    (Clip::CuriousTilt, "curiousTilt"),
    (Clip::Ponder, "ponder"),
    (Clip::Hum, "hum"),
    (Clip::Yawn, "yawn"),
    (Clip::Wink, "wink"),
];
const MOODS: [(IdleMood, &str); 4] = [
    (IdleMood::Content, "content"),
    (IdleMood::Relaxed, "relaxed"),
    (IdleMood::Curious, "curious"),
    (IdleMood::Pensive, "pensive"),
];

fn named<T: Copy>(names: &[(T, &str)], name: &str) -> T {
    names
        .iter()
        .find(|(_, known)| *known == name)
        .unwrap_or_else(|| panic!("{name}"))
        .0
}

fn name<T: PartialEq>(names: &[(T, &'static str)], value: T) -> &'static str {
    names.iter().find(|(known, _)| *known == value).unwrap().1
}

impl IdlePicker for Director {
    fn first_delay(&mut self, _: Chance) -> f64 {
        self.wait("first", vec![])
    }
    fn resume_delay(&mut self, displaced: bool, _: Chance) -> f64 {
        self.wait("resume", vec![json!(displaced)])
    }
    fn choose(&mut self, last: Option<Clip>, _: Chance) -> IdleChoice {
        let answer = self.ask("choose", vec![json!(last.map(|clip| name(&CLIPS, clip)))]);
        IdleChoice {
            clip: named(&CLIPS, answer["action"].as_str().unwrap()),
            duration: number(&answer, "durationSeconds"),
            direction: number(&answer, "direction"),
            intensity: number(&answer, "intensity"),
            mood: answer["mood"].as_str().map(|mood| named(&MOODS, mood)),
            rest: number(&answer, "restSeconds"),
        }
    }
}

fn thought(pose: &ThinkingPose) -> [f64; 9] {
    [
        pose.angle_x,
        pose.angle_y,
        pose.angle_z,
        pose.eye_x,
        pose.eye_y,
        pose.brow,
        pose.mouth_cy,
        pose.mouth_cang,
        pose.mouth_scale,
    ]
}

impl ThinkingPicker for Director {
    fn start(&mut self, now: f64, _: Chance) -> f64 {
        self.wait("start", vec![json!(now)])
    }
    fn shift(&mut self, now: f64, current: &ThinkingPose, gaze: [f64; 2], _: Chance) -> ThinkingShift {
        let answer = self.ask(
            "shift",
            vec![json!(now), json!(thought(current)), json!(gaze[0]), json!(gaze[1])],
        );
        let pose = &answer["pose"];
        ThinkingShift {
            check_in: answer["checkIn"].as_bool().unwrap(),
            pose: ThinkingPose {
                angle_x: number(pose, "angleX"),
                angle_y: number(pose, "angleY"),
                angle_z: number(pose, "angleZ"),
                eye_x: number(pose, "eyeX"),
                eye_y: number(pose, "eyeY"),
                brow: number(pose, "brow"),
                mouth_cy: number(pose, "mouthCY"),
                mouth_cang: number(pose, "mouthCAng"),
                mouth_scale: number(pose, "mouthScale"),
            },
        }
    }
    fn hold(&mut self, shift: &ThinkingShift, _: Chance) -> f64 {
        self.wait("hold", vec![json!(shift.check_in)])
    }
}

/// Plays `frames` with the chances the web drew, every one of them and no more.
fn play<F>(drawn: Vec<f64>, director: &Director, frames: Vec<F>, mut frame: impl FnMut(F, Chance)) {
    let mut drawn = drawn.into_iter();
    assert!(frames.len() > 200, "there is something to compare");
    for each in frames {
        frame(each, &mut || drawn.next().expect("a chance the web drew too"));
    }
    assert_eq!(drawn.next(), None, "every chance is drawn");
    assert!(director.0.borrow().is_empty(), "every question is asked");
}

#[test]
fn she_looks_about_the_same() {
    let Part { drawn, asked, frames } = record().looks;
    let director = Director::new(asked);
    let mut looks = Looks::new(director.clone());
    play(
        drawn,
        &director,
        frames,
        |(now, enabled, speaking, webs, look_x), chance| {
            let look = looks.sample(now, enabled, speaking, chance);
            let ours = [
                look.angle_x,
                look.angle_y,
                look.angle_z,
                look.body,
                look.eye_x,
                look.eye_y,
            ];
            same(&ours, &webs, now);
            assert_eq!(looks.look_x(), look_x, "at {now}");
        },
    );
}

#[test]
fn her_clips_play_the_same() {
    let Part { drawn, asked, frames } = record().clips;
    let director = Director::new(asked);
    let mut clips = Clips::new(director.clone());
    play(
        drawn,
        &director,
        frames,
        |(now, enabled, blocked, webs, clip, mood), chance| {
            let ClipPose {
                angle_x,
                angle_y,
                angle_z,
                body,
                eye_x,
                eye_y,
                brow,
                brow_tilt,
                eye_open,
                iris,
                eye_smile,
                eye_wide,
                wink,
                mouth_form,
                mouth_open,
                mouth_round,
                arm_y,
                arm_pos,
                ambient,
            } = clips.sample(now, enabled, blocked, chance);
            let ours = [
                angle_x,
                angle_y,
                angle_z,
                body,
                eye_x,
                eye_y,
                brow,
                brow_tilt,
                eye_open,
                iris,
                eye_smile,
                eye_wide,
                wink,
                mouth_form,
                mouth_open,
                mouth_round,
                arm_y,
                arm_pos,
                ambient,
            ];
            same(&ours, &webs, now);
            let (playing, feeling) = clips.playing().unzip();
            assert_eq!(playing.map(|clip| name(&CLIPS, clip)), clip.as_deref(), "at {now}");
            assert_eq!(
                feeling.flatten().map(|mood| name(&MOODS, mood)),
                mood.as_deref(),
                "at {now}"
            );
        },
    );
}

#[test]
fn she_thinks_the_same() {
    let Part { drawn, asked, frames } = record().thinking;
    let director = Director::new(asked);
    let mut thinking = Thinking::new(director.clone());
    play(drawn, &director, frames, |(now, enabled, gaze, webs), chance| {
        same(&thought(&thinking.sample(now, enabled, gaze, chance)), &webs, now);
    });
}

fn owner(name: &str) -> Owner {
    match name {
        "preview" => Owner::Preview,
        "speech" => Owner::Speech,
        "performance" => Owner::Performance,
        "music" => Owner::Music,
        "coSpeech" => Owner::CoSpeech,
        "mood" => Owner::Mood,
        "ambient" => Owner::Ambient,
        "idle" => Owner::Idle,
        _ => panic!("{name}"),
    }
}

fn gate_values(gate: &Gate) -> Vec<f64> {
    [
        gate.ambient,
        gate.random,
        gate.groove,
        gate.thinking,
        gate.performance,
        gate.stylized,
        gate.co_speech,
    ]
    .into_iter()
    .flat_map(
        |Weights {
             gaze,
             head_body,
             expression,
         }| [gaze, head_body, expression],
    )
    .chain([gate.speech_mouth, gate.groove_mouth])
    .collect()
}

#[test]
fn each_source_plays_as_much() {
    let mut gating = Gating::default();
    let frames = record().gate;
    assert!(frames.len() > 200, "there is something to compare");
    for (index, GateFrame(elapsed, owners, room, scales, beats, mode, target, output)) in frames.into_iter().enumerate()
    {
        let [expression, gaze, head_body] = owners.map(|name| owner(&name));
        let [glance, random, co_speech, groove, thinking, speech_mouth, groove_mouth] = room;
        let [touch, performance, stylized, random_ambient] = scales;
        let beat = |extent, power| Beat { extent, power };
        let wanted = Gate::resolve(
            &Owners {
                expression,
                gaze,
                head_body,
            },
            &Occupancy {
                glance,
                random,
                co_speech,
                groove,
                thinking,
                speech_mouth,
                groove_mouth,
            },
            &Scales {
                touch,
                performance,
                stylized,
                random_ambient,
            },
        )
        .with_beats(beat(beats[0], beats[1]), beat(beats[2], beats[3]), mode == "settle");
        same(&gate_values(&wanted), &target, ("wanted", index));
        same(
            &gate_values(&gating.sample(elapsed, wanted)),
            &output,
            ("played", index),
        );
    }
}
