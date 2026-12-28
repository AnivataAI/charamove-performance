//! Her body as she speaks is the web's (`src/anime25drig/speakingRecord.fixture.ts` records it).

use charamove_performance::Viseme;
use charamove_performance::beats::{Beats, Form, Gestures, MusicMode, Timing, Unit};
use charamove_performance::line::Line;
use charamove_performance::prosody::{Accent, Delivery, Gesture, Prosody, heard, unquoted};
use charamove_performance::quality::{Quality, Style, response_scale};
use charamove_performance::speaking::{Speaking, Voice};
use charamove_performance::timeline::Span;
use charamove_performance::visemes::Cue;
use serde::Deserialize;

#[derive(Deserialize)]
struct Record {
    beats: Vec<BeatStep>,
    pose: Vec<PoseStep>,
    response: Vec<(Moving, f64)>,
    styled: Vec<(String, [f64; 8], [f64; 8])>,
    quoted: Vec<(String, String)>,
    heard: Vec<Heard>,
    lines: Vec<Lined>,
}

/// Each step's first field is its name.
#[derive(Deserialize)]
#[serde(untagged)]
#[allow(dead_code, clippy::large_enum_variant)]
enum BeatStep {
    Replace(String, f64, f64, Vec<Given>),
    Sample(String, f64, [f64; 7], [f64; 2], [f64; 8], [f64; 2], [f64; 8], String),
    Clear(String, f64),
}

/// A sound's shapes (until when, stressed or not), its length, and its stresses.
type Heard = (Vec<(f64, bool)>, f64, Vec<(f64, f64)>);

/// A line's shapes (which, how long, stressed, how open), what its chances start from, and each frame's pose and
/// whether a pause has begun.
type Lined = (Vec<(String, f64, bool, f64)>, u32, Vec<(f64, [f64; 8], bool)>);

/// How much of her each thing moves, and its quality.
type Moving = Vec<(f64, [f64; 8])>;

/// A unit's id, family, form, times, intensity and quality.
type Given = (String, String, String, [Option<f64>; 7], f64, [f64; 8]);

/// Where in the text, the gesture, when and how strongly.
type Stress = (usize, Option<String>, f64, f64);

/// Each step's first field is its name.
#[derive(Deserialize)]
#[serde(untagged)]
#[allow(dead_code, clippy::large_enum_variant)]
enum PoseStep {
    Line(String, f64, f64, Option<f64>, Option<f64>, Vec<Stress>),
    Sample(String, f64, bool, Option<f64>, [f64; 3], [f64; 8], [f64; 7], [f64; 8]),
}

fn record() -> Record {
    serde_json::from_str(include_str!("../fixtures/speaking.json")).expect("the record reads")
}

/// As far as the exponentials, powers and sines of the two may end apart.
fn same(ours: &[f64], webs: &[f64], at: impl std::fmt::Debug) {
    assert_eq!(ours.len(), webs.len(), "at {at:?}");
    for (index, (our, web)) in ours.iter().zip(webs).enumerate() {
        assert!(
            (our - web).abs() < 1e-9,
            "value {index} at {at:?}: {our}, the web's {web}"
        );
    }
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

fn values(q: &Quality) -> [f64; 8] {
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

fn gesture(name: &str) -> Option<Gesture> {
    Some(match name {
        "question" => Gesture::Question,
        "contrast" => Gesture::Contrast,
        "laugh" => Gesture::Laugh,
        "hesitate" => Gesture::Hesitate,
        "tease" => Gesture::Tease,
        "check-in" => Gesture::CheckIn,
        "accent" | "presence" => return None,
        other => panic!("{other}"),
    })
}

fn mode(name: &str) -> MusicMode {
    match name {
        "listen" => MusicMode::Listen,
        "hum" => MusicMode::Hum,
        "sing" => MusicMode::Sing,
        "settle" => MusicMode::Settle,
        other => panic!("{other}"),
    }
}

#[test]
fn her_beats_play_out_as_the_webs_do() {
    let mut beats = Beats::default();
    for step in record().beats {
        match step {
            BeatStep::Replace(_, now, wall, units) => {
                let units = units
                    .into_iter()
                    .map(|(id, family, form, times, intensity, given)| Unit {
                        id,
                        form: if family == "music" {
                            Form::Music(mode(&form))
                        } else {
                            Form::Voice(gesture(&form))
                        },
                        timing: Timing {
                            start: times[0].unwrap(),
                            ready: times[1].unwrap(),
                            stroke_start: times[2].unwrap(),
                            stroke_peak: times[3].unwrap(),
                            stroke_end: times[4].unwrap(),
                            relax: times[5],
                            end: times[6],
                        },
                        intensity,
                        quality: quality(given),
                    });
                beats.replace(units, wall, now);
            }
            BeatStep::Clear(_, now) => beats.clear(now),
            BeatStep::Sample(_, now, gestures, voice, voice_quality, music, music_quality, music_mode) => {
                let ours = beats.sample(now);
                let g = ours.gestures;
                let shares = [
                    g.question,
                    g.contrast,
                    g.laugh,
                    g.laugh_pulse,
                    g.hesitate,
                    g.tease,
                    g.check_in,
                ];
                same(&shares, &gestures, now);
                same(&[ours.voice.extent, ours.voice.power], &voice, now);
                same(&values(&ours.voice_quality), &voice_quality, now);
                same(&[ours.music.extent, ours.music.power], &music, now);
                same(&values(&ours.music_quality), &music_quality, now);
                assert_eq!(ours.music_mode, mode(&music_mode), "at {now}");
            }
        }
    }
}

#[test]
fn her_beats_move_her_as_the_webs_do() {
    let mut speaking = Speaking::default();
    for step in record().pose {
        match step {
            PoseStep::Line(_, now, wall, started, duration, stresses) => {
                let line = started.zip(duration).map(|(started_ms, duration_ms)| Prosody {
                    utterance: String::new(),
                    started_ms,
                    duration_ms,
                    accents: stresses
                        .into_iter()
                        .map(|(text_offset, name, offset_ms, intensity)| Accent {
                            text_offset: Some(text_offset),
                            delivery: match name.as_deref() {
                                None => Delivery::Beat,
                                Some("none") => Delivery::None,
                                Some(name) => Delivery::Gesture(gesture(name).unwrap()),
                            },
                            offset_ms,
                            intensity,
                        })
                        .collect(),
                });
                speaking.set_prosody(line.as_ref(), now, wall);
            }
            PoseStep::Sample(_, now, active, energy, [phrase, brow, head], given, g, pose) => {
                let voice = Voice {
                    active,
                    energy,
                    phrase,
                    brow,
                    head,
                    quality: quality(given),
                    gestures: Gestures {
                        question: g[0],
                        contrast: g[1],
                        laugh: g[2],
                        laugh_pulse: g[3],
                        hesitate: g[4],
                        tease: g[5],
                        check_in: g[6],
                    },
                };
                let ours = speaking.sample(now, &voice);
                let ours = [
                    ours.brow,
                    ours.eye_open,
                    ours.head_pitch,
                    ours.head_roll,
                    ours.body,
                    ours.arm_y,
                    ours.arm_pos,
                    speaking.smile,
                ];
                same(&ours, &pose, now);
            }
        }
    }
}

#[test]
fn she_follows_as_quickly_as_on_the_web() {
    for (moving, scale) in record().response {
        let moving: Vec<_> = moving
            .into_iter()
            .map(|(weight, given)| (weight, quality(given)))
            .collect();
        same(&[response_scale(&moving)], &[scale], &moving);
    }
}

#[test]
fn what_she_quotes_is_blanked_out_as_on_the_web() {
    for (text, web) in record().quoted {
        let ours = unquoted(&text.encode_utf16().collect::<Vec<_>>());
        assert_eq!(String::from_utf16(&ours).unwrap(), web, "{text}");
    }
}

#[test]
fn her_voices_own_stresses_are_the_webs() {
    for (spans, seconds, web) in record().heard {
        let spans: Vec<Span> = spans
            .into_iter()
            .map(|(ends_at, emphasis)| Span {
                viseme: Viseme::Open,
                ends_at,
                emphasis,
                openness: 1.0,
            })
            .collect();
        let ours: Vec<f64> = heard(&spans, seconds)
            .iter()
            .flat_map(|accent| [accent.offset_ms, accent.intensity])
            .collect();
        let web: Vec<f64> = web.into_iter().flat_map(|(at, intensity)| [at, intensity]).collect();
        same(&ours, &web, seconds);
    }
}

fn viseme(name: &str) -> Viseme {
    match name {
        "rest" => Viseme::Rest,
        "closed" => Viseme::Closed,
        "open" => Viseme::Open,
        "wide" => Viseme::Wide,
        "round" => Viseme::Round,
        "narrow" => Viseme::Narrow,
        other => panic!("{other}"),
    }
}

/// The record's chances (`chances`).
fn chances(mut state: u32) -> impl FnMut() -> f64 {
    move || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(state) / 4_294_967_296.0
    }
}

#[test]
fn her_mouth_goes_along_a_line_as_the_webs_does() {
    for (cues, seed, frames) in record().lines {
        let cues: Vec<Cue> = cues
            .iter()
            .map(|(name, duration, emphasis, openness)| Cue {
                viseme: viseme(name),
                duration: *duration,
                emphasis: *emphasis,
                openness: *openness,
                consonant: false,
                stop: false,
                offset: 0,
            })
            .collect();
        let mut chances = chances(seed);
        // The web takes one first, for the mouth of a line with no text.
        chances();
        let mut line = Line::new(&cues, &mut chances);
        for (now, web, pause) in frames {
            let said = line.sample(now);
            let mouth = said.mouth;
            let ours = [
                mouth.jaw,
                mouth.wide,
                mouth.round,
                mouth.narrow,
                mouth.seal,
                said.phrase,
                said.brow,
                said.head,
            ];
            same(&ours, &web, (seed, now));
            assert_eq!(line.take_pause(now), pause, "at {now} of {seed}");
        }
    }
}

#[test]
fn a_line_goes_on_from_where_her_voice_is() {
    let cue = |viseme, offset| Cue {
        viseme,
        duration: 0.2,
        emphasis: false,
        openness: 1.0,
        consonant: false,
        stop: false,
        offset,
    };
    let mut line = Line::new(
        &[cue(Viseme::Open, 0), cue(Viseme::Wide, 1), cue(Viseme::Round, 3)],
        &mut || 0.5,
    );
    line.sample(1.0);
    // Two units in is still the second shape, held from here on.
    line.reached(2, 1.0);
    let mouth = line.sample(1.1).mouth;
    assert_eq!((mouth.wide, mouth.round), (1.0, 0.0));
    line.reached(3, 1.0);
    assert_eq!(line.sample(1.1).mouth.round, 1.0);
}

#[test]
fn a_performance_is_carried_as_on_the_web() {
    for (style, given, web) in record().styled {
        let style = match style.as_str() {
            "restrained" => Style::Restrained,
            "even" => Style::Even,
            "open" => Style::Open,
            other => panic!("{other}"),
        };
        assert_eq!(quality(given).styled(style), quality(web), "{style:?}");
    }
}
