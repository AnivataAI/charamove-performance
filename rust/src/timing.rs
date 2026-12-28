//! How long a line takes to say, by its text alone (`src/speech/textTiming.ts`).

use crate::text::{bounded, is_han, is_hangul, is_kana, is_latin, is_space};

/// How much longer each shape is held than it is written.
pub const ARTICULATION_SCALE: f64 = 1.28;
pub const WORD_GAP_SECONDS: f64 = 0.05;
pub const MINOR_PAUSE_SECONDS: f64 = 0.18;
pub const MAJOR_PAUSE_SECONDS: f64 = 0.32;
pub const HESITATION_SECONDS: f64 = 0.24;
/// No line is said in less.
const MIN_SPEECH_MS: f64 = 650.0;

/// How long the mouth rests for a space or a punctuation mark; none for anything else.
pub fn pause_seconds(c: char) -> Option<f64> {
    match c {
        '\r' | '\n' => Some(MAJOR_PAUSE_SECONDS),
        _ if is_space(c) => Some(WORD_GAP_SECONDS),
        '。' | '.' | '!' | '！' | '？' | '?' => Some(MAJOR_PAUSE_SECONDS),
        '，' | '、' | ',' | ';' | '；' | ':' | '：' => Some(MINOR_PAUSE_SECONDS),
        '…' | '—' | '–' | '-' => Some(HESITATION_SECONDS),
        _ => None,
    }
}

pub fn is_major_pause(seconds: f64) -> bool {
    seconds >= MAJOR_PAUSE_SECONDS - 0.001
}

/// How much of her phrase a pause this long keeps.
pub fn pause_activity(seconds: f64) -> f64 {
    if is_major_pause(seconds) {
        0.0
    } else if seconds >= HESITATION_SECONDS - 0.001 {
        0.08
    } else if seconds >= MINOR_PAUSE_SECONDS - 0.001 {
        0.18
    } else {
        0.58
    }
}

/// How long `text` takes to say, in milliseconds. `locale`: the language it is read in, when known.
pub fn duration_ms(text: &str, locale: Option<&str>) -> f64 {
    speech_ms(text, locale, 1.0)
}

/// As [`duration_ms`], with room for a voice slower than the text suggests.
pub fn tail_ms(text: &str, locale: Option<&str>) -> f64 {
    speech_ms(text, locale, 1.32)
}

fn speech_ms(text: &str, locale: Option<&str>, pace: f64) -> f64 {
    let seconds = *prefix_seconds(text, locale).last().expect("a clock has its start");
    round((seconds * 1000.0 * pace).max(MIN_SPEECH_MS))
}

/// `text` as it is read: in compatibility form, to its first 2000 UTF-16 units. [`prefix_ms`] counts in it.
pub fn as_read(text: &str) -> String {
    bounded(text).chars.into_iter().collect()
}

/// When each UTF-16 offset of `text`, in compatibility form, is said: milliseconds from its start.
pub fn prefix_ms(text: &str, locale: Option<&str>) -> Vec<f64> {
    prefix_seconds(text, locale)
        .into_iter()
        .map(|s| round((s * 1000.0).max(MIN_SPEECH_MS)))
        .collect()
}

/// To the nearest whole number, halves up, as JavaScript's `Math.round`.
pub fn round(value: f64) -> f64 {
    let floor = value.floor();
    if value - floor >= 0.5 { floor + 1.0 } else { floor }
}

fn prefix_seconds(text: &str, locale: Option<&str>) -> Vec<f64> {
    let line = bounded(text);
    let language = Language::of(locale);
    let mut seconds = 0.22;
    let mut clock = vec![seconds];
    let mut i = 0;
    while i < line.chars.len() {
        let c = line.chars[i];
        if is_latin(c) || c.is_numeric() {
            // A word, or a number, is one thing said: its length sets how long.
            let (mut length, mut numeric) = (0, true);
            while let Some(&c) = line.chars.get(i).filter(|c| is_latin(**c) || c.is_numeric()) {
                for unit in 1..c.len_utf16() {
                    clock.push(seconds + token_seconds(length + unit, false));
                }
                length += c.len_utf16();
                numeric &= c.is_numeric();
                clock.push(seconds + token_seconds(length, numeric));
                i += 1;
            }
            seconds = clock[clock.len() - 1];
        } else {
            for _ in 1..c.len_utf16() {
                clock.push(seconds);
            }
            seconds += symbol_seconds(c, language);
            clock.push(seconds);
            i += 1;
        }
    }
    if line.split {
        clock.push(seconds);
    }
    clock
}

fn token_seconds(length: usize, numeric: bool) -> f64 {
    let length = length as f64;
    (if numeric {
        (length * 0.15).clamp(0.16, 0.9)
    } else {
        (0.17 + length * 0.052).clamp(0.23, 0.78)
    }) * ARTICULATION_SCALE
}

fn symbol_seconds(c: char, language: Language) -> f64 {
    if let Some(pause) = pause_seconds(c) {
        return pause;
    }
    let (kana, hangul) = (is_kana(c), is_hangul(c));
    if !(kana || hangul || is_han(c)) {
        0.0
    } else if kana || language == Language::Japanese {
        0.135 * ARTICULATION_SCALE
    } else if hangul || language == Language::Korean {
        0.165 * ARTICULATION_SCALE
    } else {
        0.205 * ARTICULATION_SCALE
    }
}

/// The languages a line is read differently in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Language {
    Japanese,
    Korean,
    Other,
}

impl Language {
    pub(crate) fn of(locale: Option<&str>) -> Language {
        let locale = locale.unwrap_or_default().to_lowercase();
        if locale.starts_with("ja") {
            Language::Japanese
        } else if locale.starts_with("ko") {
            Language::Korean
        } else {
            Language::Other
        }
    }
}
