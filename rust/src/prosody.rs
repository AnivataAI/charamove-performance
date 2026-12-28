//! A line's beats: where its stresses fall and the gesture each carries (`src/speech/prosody.ts`,
//! `src/speech/phraseGestures.ts`).

use std::ops::Range;

pub use crate::text::is_space;
use crate::timeline::Span;
use crate::timing::round;

/// A gesture a beat of her voice carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Gesture {
    Question,
    Contrast,
    Laugh,
    Hesitate,
    Tease,
    CheckIn,
}

/// What a stress does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Delivery {
    /// A plain beat.
    #[default]
    Beat,
    Gesture(Gesture),
    /// Nothing: it was decided she lets it pass. The line keeps it all the same.
    None,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Accent {
    /// The words it falls on, as a UTF-16 offset in the line; none for one her voice's sound gave.
    pub text_offset: Option<usize>,
    pub delivery: Delivery,
    /// Into the line, in milliseconds.
    pub offset_ms: f64,
    pub intensity: f64,
}

/// The beats of one line, in time.
#[derive(Debug, Clone, PartialEq)]
pub struct Prosody {
    pub utterance: String,
    /// On the wall clock.
    pub started_ms: f64,
    pub duration_ms: f64,
    pub accents: Vec<Accent>,
}

/// Two stresses in a voice's sound this near are one, in milliseconds.
const ONE: f64 = 360.0;
/// The most stresses taken from a sound: as many as fit half a minute of it.
pub const MAX_HEARD: usize = 85;

/// The stresses in a voice's sound, `seconds` long, as its shapes are laid along it: each run of
/// stressed ones is one, at its middle.
pub fn heard(spans: &[Span], seconds: f64) -> Vec<Accent> {
    let mut accents: Vec<Accent> = Vec::new();
    if seconds.is_nan() || round(seconds * 1000.0) <= 0.0 {
        return accents;
    }
    let mut stress = |from: f64, to: f64| {
        let offset_ms = round(((from + to) / 2.0).clamp(0.0, seconds) * 1000.0);
        match accents.last_mut().filter(|last| offset_ms - last.offset_ms < ONE) {
            Some(last) => {
                last.offset_ms = last.offset_ms.max(offset_ms);
                last.intensity = (last.intensity + 0.12).min(1.0);
            }
            None => accents.push(Accent {
                text_offset: None,
                delivery: Delivery::Beat,
                offset_ms,
                intensity: 0.78,
            }),
        }
    };
    let (mut at, mut run) = (0.0, None::<(f64, f64)>);
    for span in spans {
        let end = span.ends_at.max(at);
        if span.emphasis {
            run = Some((run.map_or(at, |(from, _)| from), end));
        } else if let Some((from, to)) = run.take() {
            stress(from, to);
        }
        at = end;
    }
    if let Some((from, to)) = run {
        stress(from, to);
    }
    accents.truncate(MAX_HEARD);
    accents
}

/// Beats this far past, and this far ahead, in milliseconds, are the ones to have playing
/// (`src/motion/speechSource.ts`).
const BEHIND: f64 = 1100.0;
const AHEAD: f64 = 4000.0;

impl Prosody {
    /// Which of its stresses are near enough to `now_ms`, on the wall clock, to have playing.
    pub fn near(&self, now_ms: f64) -> Range<usize> {
        let elapsed = now_ms - self.started_ms;
        let past = self
            .accents
            .iter()
            .take_while(|accent| accent.offset_ms + BEHIND < elapsed)
            .count();
        let ahead = self.accents[past..]
            .iter()
            .take_while(|accent| accent.offset_ms <= elapsed + AHEAD)
            .count();
        past..past + ahead
    }
}

/// `text` with what she quotes, code and links blanked out: none of it is her own delivery. Its
/// UTF-16 offsets stay.
pub fn unquoted(text: &[u16]) -> Vec<u16> {
    const PAIRS: [(char, char); 6] = [
        ('`', '`'),
        ('“', '”'),
        ('‘', '’'),
        ('「', '」'),
        ('『', '』'),
        ('"', '"'),
    ];
    let fence: Vec<u16> = "```".encode_utf16().collect();
    let links: [Vec<u16>; 2] = ["http://", "https://"].map(|link| link.encode_utf16().collect());
    let is = |unit: u16, c: char| u32::from(unit) == u32::from(c);
    // Past `close` in what follows `from`, or to the end while it is still open.
    let past = |from: usize, close: &[u16]| {
        (from..text.len())
            .find(|&at| text[at..].starts_with(close))
            .map_or(text.len(), |at| at + close.len())
    };
    let mut out = text.to_vec();
    let mut at = 0;
    while at < text.len() {
        let rest = &text[at..];
        let space = |unit: u16| char::from_u32(unit.into()).is_some_and(is_space);
        let end = if rest.starts_with(&fence) {
            past(at + 3, &fence)
        } else if let Some((_, close)) = PAIRS.iter().find(|(open, _)| is(text[at], *open)) {
            past(at + 1, &[*close as u16])
        } else if let Some(link) = links
            .iter()
            .find(|link| rest.starts_with(link) && rest.len() > link.len() && !space(rest[link.len()]))
        {
            (at + link.len()..text.len())
                .find(|&at| space(text[at]))
                .unwrap_or(text.len())
        } else {
            at += 1;
            continue;
        };
        out[at..end].fill(u16::from(b' '));
        at = end;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_has_playing_what_is_a_little_past_and_a_while_ahead() {
        let accent = |offset_ms| Accent {
            text_offset: None,
            delivery: Delivery::Beat,
            offset_ms,
            intensity: 1.0,
        };
        let line = Prosody {
            utterance: String::new(),
            started_ms: 1000.0,
            duration_ms: 9000.0,
            accents: [400.0, 1000.0, 5000.0, 8000.0].map(accent).to_vec(),
        };
        assert_eq!(line.near(0.0), 0..2);
        assert_eq!(line.near(2500.0), 0..3, "400 is 1100 past");
        assert_eq!(line.near(2501.0), 1..3);
        assert_eq!(line.near(20_000.0), 4..4);
    }
}
