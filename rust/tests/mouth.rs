//! Her mouth is the web's to the last bit (`src/speech/mouthRecord.fixture.ts` records it).

use charamove_performance::jaw::{self, Mouth};
use charamove_performance::timeline::{Places, Voicing, align_to_voice, articulation};
use charamove_performance::{Viseme, timing, visemes};
use serde::Deserialize;

#[derive(Deserialize)]
struct Record {
    sounds: Vec<Sound>,
    lines: Vec<Line>,
    loudness: Vec<(Option<f64>, [f64; 5])>,
    articulation: Vec<(String, f64, Option<f64>, [f64; 5])>,
}

#[derive(Deserialize)]
struct Sound {
    rate: f64,
    parts: Vec<(usize, f64)>,
    duration: f64,
    voicing: Option<Voiced>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Voiced {
    voice_start: f64,
    voice_end: f64,
    pauses: Vec<(f64, f64)>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Line {
    text: String,
    locale: Option<String>,
    readings: Vec<(String, Vec<String>)>,
    cues: Vec<(String, f64, bool, f64, bool, bool)>,
    prefix: Vec<f64>,
    duration: f64,
    tail: f64,
    on_sounds: Vec<Laid>,
}

#[derive(Deserialize)]
struct Laid {
    spans: Vec<(String, f64, bool, f64)>,
    places: Option<Vec<(f64, f64)>>,
    mouths: Vec<(f64, f64, f64, String, f64, f64)>,
}

fn record() -> Record {
    serde_json::from_str(include_str!("../fixtures/mouth.json")).expect("the record reads")
}

fn name(viseme: Viseme) -> String {
    format!("{viseme:?}").to_lowercase()
}

fn samples(parts: &[(usize, f64)]) -> Vec<f32> {
    parts
        .iter()
        .flat_map(|(count, amplitude)| {
            (0..*count).map(move |i| ((((i * 37) % 200) as f64 / 100.0 - 1.0) * amplitude) as f32)
        })
        .collect()
}

fn values(mouth: Mouth) -> [f64; 5] {
    [mouth.jaw, mouth.wide, mouth.round, mouth.narrow, mouth.seal]
}

fn cues(line: &Line) -> Vec<visemes::Cue> {
    let mut asked = line.readings.iter();
    let cues = visemes::compile(&line.text, line.locale.as_deref(), &mut |run| {
        let (text, syllables) = asked.next().expect("a run the web read too");
        assert_eq!(run, text, "in {:?}", line.text);
        Some(syllables.clone())
    });
    assert!(asked.next().is_none(), "every run is read: {:?}", line.text);
    cues
}

#[test]
fn a_line_is_the_same_row_of_shapes_and_takes_as_long() {
    for line in record().lines {
        let locale = line.locale.as_deref();
        let row: Vec<_> = cues(&line)
            .iter()
            .map(|c| (name(c.viseme), c.duration, c.emphasis, c.openness, c.consonant, c.stop))
            .collect();
        assert_eq!(row, line.cues, "{:?}", line.text);
        assert_eq!(timing::prefix_ms(&line.text, locale), line.prefix, "{:?}", line.text);
        assert_eq!(
            (
                timing::duration_ms(&line.text, locale),
                timing::tail_ms(&line.text, locale)
            ),
            (line.duration, line.tail),
            "{:?}",
            line.text
        );
    }
}

#[test]
fn it_is_laid_on_a_sound_the_same() {
    let record = record();
    let voicings: Vec<_> = record
        .sounds
        .iter()
        .map(|s| Voicing::of(&samples(&s.parts), s.rate))
        .collect();
    for (sound, voicing) in record.sounds.iter().zip(&voicings) {
        let expected = sound.voicing.as_ref().map(|v| Voicing {
            start: v.voice_start,
            end: v.voice_end,
            pauses: v.pauses.clone(),
        });
        assert_eq!(*voicing, expected);
    }
    for line in &record.lines {
        let cues = cues(line);
        for ((sound, voicing), laid) in record.sounds.iter().zip(&voicings).zip(&line.on_sounds) {
            let spans = align_to_voice(&cues, sound.duration, voicing.as_ref());
            assert_eq!(
                spans
                    .iter()
                    .map(|s| (name(s.viseme), s.ends_at, s.emphasis, s.openness))
                    .collect::<Vec<_>>(),
                laid.spans,
                "{:?}",
                line.text
            );
            let places = Places::of(&line.text, voicing.as_ref());
            assert_eq!(places.is_some(), laid.places.is_some(), "{:?}", line.text);
            for (offset, seconds) in laid.places.iter().flatten() {
                assert_eq!(
                    places.as_ref().unwrap().said_at(*offset),
                    *seconds,
                    "{:?} at {offset}",
                    line.text
                );
            }
            for (seconds, loudness, energy, viseme, amount, openness) in &laid.mouths {
                let now = articulation(&spans, *seconds, *loudness);
                assert_eq!(
                    (now.energy, name(now.viseme), now.amount, now.openness),
                    (*energy, viseme.clone(), *amount, *openness),
                    "{:?} at {seconds}",
                    line.text
                );
            }
        }
    }
}

#[test]
fn a_shape_asks_the_same_of_the_face() {
    let record = record();
    for (energy, expected) in record.loudness {
        assert_eq!(values(jaw::loudness(energy)), expected, "{energy:?}");
    }
    for (viseme, amount, openness, expected) in record.articulation {
        let shape = [
            Viseme::Rest,
            Viseme::Closed,
            Viseme::Open,
            Viseme::Wide,
            Viseme::Round,
            Viseme::Narrow,
        ]
        .into_iter()
        .find(|v| name(*v) == viseme)
        .unwrap();
        assert_eq!(
            values(jaw::articulation(shape, amount, openness.unwrap_or(1.0))),
            expected,
            "{viseme} {amount} {openness:?}"
        );
    }
}

#[test]
fn each_shape_knows_where_in_the_line_it_is_said_from() {
    // ﬁ is one character as given and two as read; が is two as given and one as read.
    let row = visemes::compile("ﬁか\u{3099}😀お", Some("ja"), &mut |_| None);
    let at = |shape: Viseme| {
        row.iter()
            .filter(|c| c.viseme == shape)
            .map(|c| c.offset)
            .collect::<Vec<_>>()
    };
    assert_eq!(at(Viseme::Open), [1]);
    assert_eq!(at(Viseme::Round), [5]);
    // Chinese, one syllable a character.
    let row = visemes::compile("𠮷好", None, &mut |_| Some(vec!["ji".into(), "hao".into()]));
    assert_eq!(row.iter().map(|c| c.offset).collect::<Vec<_>>(), [0, 0, 2, 2]);
}

#[test]
fn chinese_with_nothing_to_read_it_by_still_moves() {
    let row = visemes::compile("你好", Some("zh"), &mut |_| None);
    assert!(row.iter().all(|c| c.viseme != Viseme::Rest) && !row.is_empty());
}

/// A line is normalized piece by piece, to know where each piece came from: the pieces together are the whole.
#[test]
fn in_pieces_a_line_normalizes_as_in_one() {
    use unicode_normalization::UnicodeNormalization;
    let whole: Vec<char> = ('\0'..=char::MAX)
        .filter(|c| !('가'..='힣').contains(c) && std::iter::once(*c).nfd().count() > 1)
        .chain(['가', '각'])
        .collect();
    let mut parts: Vec<char> = whole
        .iter()
        .flat_map(|c| std::iter::once(*c).nfd())
        .chain(whole.iter().copied())
        .collect();
    parts.sort_unstable();
    parts.dedup();
    let mut seed = 1u64;
    let mut any = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 33) as usize
    };
    // Neighbours in the alphabet are of one script, so what composes meets often.
    for _ in 0..200_000 {
        let near = any() % parts.len();
        let text: String = (0..4).map(|_| parts[(near + any() % 24) % parts.len()]).collect();
        assert_eq!(
            timing::as_read(&text),
            text.nfkc().collect::<String>(),
            "{:?}",
            text.escape_unicode().to_string()
        );
    }
}
