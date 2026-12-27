//! A line's mouth shapes laid along its sound (`src/speech/visemeTimeline.ts`).

use crate::Viseme;
use crate::timing::pause_seconds;
use crate::visemes::Cue;

/// Quieter than this, the mouth rests whatever shape the line is in.
pub const SILENCE_ENERGY: f64 = 0.06;
/// Loudness is judged over this long, in seconds.
const FRAME_SECONDS: f64 = 0.01;
/// A quiet stretch at least this long is a pause, not the gap within a word.
const MIN_PAUSE_SECONDS: f64 = 0.12;
/// A text rest at least this long is a pause to be placed (punctuation), not a gap.
const TEXT_PAUSE_SECONDS: f64 = 0.1;
/// What an unplaced pause costs, in shares of the stretch it is placed in.
const SKIP_COST: f64 = 0.15;

/// A mouth shape on the line's sound.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Span {
    pub viseme: Viseme,
    /// Until when, in seconds into the sound.
    pub ends_at: f64,
    pub emphasis: bool,
    /// As [`Cue::openness`].
    pub openness: f64,
}

impl Span {
    fn of(cue: &Cue, ends_at: f64) -> Span {
        Span {
            viseme: cue.viseme,
            ends_at,
            emphasis: cue.emphasis,
            openness: cue.openness,
        }
    }
}

/// The mouth at a moment of the sound.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Articulation {
    pub energy: f64,
    pub viseme: Viseme,
    pub amount: f64,
    pub openness: f64,
}

/// The mouth `seconds` into sound laid out as `spans`, at that loudness: loudness opens it, the text
/// gives its shape. Without a text to go by, loudness only opens and closes it: a loud syllable is
/// not a wide one.
pub fn articulation(spans: &[Span], seconds: f64, loudness: f64) -> Articulation {
    // Sound that is not a number is heard as silence.
    let energy = if loudness.is_finite() {
        loudness.clamp(0.0, 1.0) + 0.0
    } else {
        0.0
    };
    if energy < SILENCE_ENERGY {
        return Articulation {
            energy,
            viseme: Viseme::Rest,
            amount: 0.0,
            openness: 1.0,
        };
    }
    match viseme_at(spans, seconds) {
        None => Articulation {
            energy,
            viseme: Viseme::Open,
            amount: energy,
            openness: 1.0,
        },
        Some(span) => Articulation {
            energy,
            viseme: span.viseme,
            amount: amount(energy, span.emphasis),
            openness: span.openness,
        },
    }
}

/// How far a shape is made at a loudness.
pub fn amount(energy: f64, emphasis: bool) -> f64 {
    (if emphasis { energy * 1.18 } else { energy }).clamp(0.0, 1.0)
}

/// The shape `seconds` falls in, or the last.
pub fn viseme_at(spans: &[Span], seconds: f64) -> Option<&Span> {
    if !seconds.is_finite() || seconds < 0.0 {
        return None;
    }
    spans.iter().find(|span| seconds < span.ends_at).or(spans.last())
}

/// Where a line's sound is voiced, and where it pauses within, in seconds.
#[derive(Debug, Clone, PartialEq)]
pub struct Voicing {
    pub start: f64,
    pub end: f64,
    pub pauses: Vec<(f64, f64)>,
}

impl Voicing {
    /// From one channel's samples; none when nothing in them is voiced.
    pub fn of(samples: &[f32], sample_rate: f64) -> Option<Voicing> {
        let step = ((sample_rate * FRAME_SECONDS + 0.5).floor() as usize).max(1);
        let frames: Vec<f64> = samples
            .chunks(step)
            .map(|frame| (frame.iter().map(|s| f64::from(*s) * f64::from(*s)).sum::<f64>() / frame.len() as f64).sqrt())
            .collect();
        let mut sorted = frames.clone();
        sorted.sort_by(f64::total_cmp);
        let loud = *sorted.get((frames.len() as f64 * 0.9).floor() as usize)?;
        let quiet = (loud * 0.12).max(0.004);
        let first = frames.iter().position(|rms| *rms > quiet)?;
        let last = frames.iter().rposition(|rms| *rms > quiet)?;
        let mut pauses = Vec::new();
        let mut run = None;
        for (i, rms) in frames.iter().enumerate().take(last + 1).skip(first) {
            if *rms > quiet {
                if let Some(from) = run.take()
                    && (i - from) as f64 * FRAME_SECONDS >= MIN_PAUSE_SECONDS
                {
                    pauses.push((from as f64 * FRAME_SECONDS, i as f64 * FRAME_SECONDS));
                }
            } else {
                run.get_or_insert(i);
            }
        }
        Some(Voicing {
            start: first as f64 * FRAME_SECONDS,
            end: (last + 1) as f64 * FRAME_SECONDS,
            pauses,
        })
    }

    fn is_voiced(&self) -> bool {
        self.end > self.start
    }
}

fn is_held(cue: &Cue) -> bool {
    cue.duration.is_finite() && cue.duration > 0.0
}

/// The line's shapes spread evenly over all its sound.
pub fn align(cues: &[Cue], duration: f64) -> Vec<Span> {
    let nominal: f64 = cues.iter().filter(|c| is_held(c)).fold(0.0, |sum, c| sum + c.duration);
    if !duration.is_finite() || duration <= 0.0 || nominal <= 0.0 {
        return Vec::new();
    }
    let scale = duration / nominal;
    let mut cursor = 0.0;
    cues.iter()
        .filter(|c| is_held(c))
        .map(|cue| {
            cursor += cue.duration * scale;
            Span::of(cue, cursor)
        })
        .collect()
}

/// The line's shapes laid on the sound as it was spoken: the mouth starts with the voice and stops
/// with it, and the text's pauses (its commas and full stops) fall in the sound's own pauses, in
/// order, and then each っ between two sounds in one of those left over, since it is a silence too;
/// between those anchors the shapes are spread evenly. Without voicing, spread over all.
pub fn align_to_voice(cues: &[Cue], duration: f64, voicing: Option<&Voicing>) -> Vec<Span> {
    let Some(voicing) = voicing.filter(|v| v.is_voiced()) else {
        return align(cues, duration);
    };
    let mut kept: Vec<&Cue> = cues.iter().filter(|c| is_held(c)).collect();
    // The full stop a text ends on comes after the voice; no pause within it is that one.
    while kept.last().is_some_and(|c| c.viseme == Viseme::Rest) {
        kept.pop();
    }
    let nominal = kept.iter().fold(0.0, |sum, c| sum + c.duration);
    if nominal <= 0.0 {
        return Vec::new();
    }
    // The text's own pauses, where they fall in its nominal time.
    let (mut pauses, mut stops) = (Vec::new(), Vec::new());
    let mut at = 0.0;
    for (i, cue) in kept.iter().enumerate() {
        let end = at + cue.duration;
        if cue.viseme == Viseme::Rest && cue.duration >= TEXT_PAUSE_SECONDS {
            pauses.push((at, end));
        }
        // っっ is one silence. One without a sound on either side is not between two: the voice
        // starts or ends there, or pauses.
        if cue.stop && i > 0 && !kept[i - 1].stop {
            let after = (i..kept.len()).find(|j| !kept[*j].stop);
            let stop_end = kept[i + 1..after.unwrap_or(kept.len())]
                .iter()
                .fold(end, |sum, c| sum + c.duration);
            if kept[i - 1].viseme != Viseme::Rest && after.is_some_and(|j| kept[j].viseme != Viseme::Rest) {
                stops.push((at, stop_end));
            }
        }
        at = end;
    }
    let whole = [(0.0, voicing.start), (nominal, duration.min(voicing.end))];
    let anchors = anchor_pauses(
        &anchor_pauses(&whole, &pauses, &voicing.pauses),
        &stops,
        &voicing.pauses,
    );
    let mut spans = Vec::with_capacity(kept.len() + 1);
    if voicing.start > 0.03 {
        spans.push(Span {
            viseme: Viseme::Rest,
            ends_at: voicing.start,
            emphasis: false,
            openness: 1.0,
        });
    }
    let mut cursor = 0.0;
    for cue in kept {
        cursor += cue.duration;
        spans.push(Span::of(cue, along(&anchors, cursor)));
    }
    spans
}

/// A place in the text, and where in the sound it is said.
type Anchor = (f64, f64);

/// The place `at` of the text on its sound, between `anchors`; the last of them past it.
fn along(anchors: &[Anchor], at: f64) -> f64 {
    for pair in anchors.windows(2) {
        let ((t0, a0), (t1, a1)) = (pair[0], pair[1]);
        if at <= t1 {
            return if t1 > t0 {
                a0 + ((at - t0) / (t1 - t0)) * (a1 - a0)
            } else {
                a1
            };
        }
    }
    anchors[anchors.len() - 1].1
}

/// `anchors` with the text's pauses put in the sound's, each within the stretch between two anchors
/// it falls in.
fn anchor_pauses(anchors: &[Anchor], text: &[(f64, f64)], audio: &[(f64, f64)]) -> Vec<Anchor> {
    let within = |pauses: &[(f64, f64)], from: f64, to: f64| -> Vec<(f64, f64)> {
        pauses.iter().copied().filter(|p| p.0 >= from && p.1 <= to).collect()
    };
    let shares = |pauses: &[(f64, f64)], from: f64, to: f64| -> Vec<f64> {
        pauses
            .iter()
            .map(|p| ((p.0 + p.1) / 2.0 - from) / (to - from))
            .collect()
    };
    let mut placed = vec![anchors[0]];
    for pair in anchors.windows(2) {
        let ((n0, a0), (n1, a1)) = (pair[0], pair[1]);
        // A stretch that is a pause already placed has nothing left to place in it.
        if n1 > n0 && a1 > a0 && !audio.contains(&(a0, a1)) {
            let (in_text, in_audio) = (within(text, n0, n1), within(audio, a0, a1));
            for (t, a) in match_in_order(&shares(&in_text, n0, n1), &shares(&in_audio, a0, a1)) {
                placed.extend([(in_text[t].0, in_audio[a].0), (in_text[t].1, in_audio[a].1)]);
            }
        }
        placed.push((n1, a1));
    }
    placed
}

/// Pairs of (text, sound) pauses, in order, as close in place as can be.
fn match_in_order(text: &[f64], audio: &[f64]) -> Vec<(usize, usize)> {
    let mut cost = vec![vec![0.0f64; audio.len() + 1]; text.len() + 1];
    for (i, row) in cost.iter_mut().enumerate() {
        row[0] = i as f64 * SKIP_COST;
    }
    for (j, first) in cost[0].iter_mut().enumerate() {
        *first = j as f64 * SKIP_COST;
    }
    let paired = |cost: &[Vec<f64>], i: usize, j: usize| cost[i - 1][j - 1] + (text[i - 1] - audio[j - 1]).abs();
    for i in 1..=text.len() {
        for j in 1..=audio.len() {
            cost[i][j] = paired(&cost, i, j)
                .min(cost[i - 1][j] + SKIP_COST)
                .min(cost[i][j - 1] + SKIP_COST);
        }
    }
    let mut pairs = Vec::new();
    let (mut i, mut j) = (text.len(), audio.len());
    while i > 0 && j > 0 {
        if cost[i][j] == paired(&cost, i, j) {
            pairs.push((i - 1, j - 1));
            i -= 1;
            j -= 1;
        } else if cost[i][j] == cost[i - 1][j] + SKIP_COST {
            i -= 1;
        } else {
            j -= 1;
        }
    }
    pairs.reverse();
    pairs
}

/// Where each place in a line's text is said on its sound.
#[derive(Debug, Clone, PartialEq)]
pub struct Places {
    anchors: Vec<Anchor>,
}

impl Places {
    /// The text starts with the voice and ends with it, its pauses (punctuation) fall in the sound's
    /// pauses, in order, and between those it goes by its share of the characters. None without
    /// voicing.
    pub fn of(text: &str, voicing: Option<&Voicing>) -> Option<Places> {
        let voicing = voicing.filter(|v| v.is_voiced() && !text.is_empty())?;
        let mut pauses = Vec::new();
        let (mut offset, mut run) = (0usize, None);
        for c in text.chars() {
            if pause_seconds(c).is_some_and(|seconds| seconds >= TEXT_PAUSE_SECONDS) {
                run.get_or_insert(offset);
            } else if let Some(from) = run.take()
                // A pause before the first word or after the last is not between words.
                && from > 0
            {
                pauses.push((from as f64, offset as f64));
            }
            offset += c.len_utf16();
        }
        // The full stop a text ends on is after the voice, as it is for the mouth.
        let length = run.filter(|from| *from > 0).unwrap_or(offset) as f64;
        let voiced = voicing.end - voicing.start;
        let matched = match_in_order(
            &pauses.iter().map(|p| (p.0 + p.1) / 2.0 / length).collect::<Vec<_>>(),
            &voicing
                .pauses
                .iter()
                .map(|p| ((p.0 + p.1) / 2.0 - voicing.start) / voiced)
                .collect::<Vec<_>>(),
        );
        let mut anchors = vec![(0.0, voicing.start)];
        for (t, a) in matched {
            anchors.extend([(pauses[t].0, voicing.pauses[a].0), (pauses[t].1, voicing.pauses[a].1)]);
        }
        anchors.push((length, voicing.end));
        Some(Places { anchors })
    }

    /// When the place `offset` (in UTF-16 units) is said, in seconds into the sound.
    pub fn said_at(&self, offset: f64) -> f64 {
        let length = self.anchors[self.anchors.len() - 1].0;
        along(&self.anchors, offset.min(length).max(0.0))
    }
}
