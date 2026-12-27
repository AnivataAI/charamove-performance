//! A line's text as a row of mouth shapes (`src/speech/textVisemes.ts`): Chinese by its pinyin,
//! English by its spelling, kana by its vowels, numbers varied, punctuation and spaces as rests.

use crate::Viseme;
use crate::text::{bounded, is_han, is_kana};
use crate::timing::{ARTICULATION_SCALE, Language, pause_seconds};

/// One mouth shape of a line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cue {
    pub viseme: Viseme,
    /// How long it is held, in seconds.
    pub duration: f64,
    /// A stressed vowel.
    pub emphasis: bool,
    /// How far this vowel opens against its shape's usual opening: a u is a smaller round than an
    /// o, an i a flatter spread than an e.
    pub openness: f64,
    /// A consonant beside a vowel, or a っ: however long a note is held, this is not what holds it.
    pub consonant: bool,
    /// A っ: a silence in the voice, unlike the lips of a p.
    pub stop: bool,
    /// Where in the line it is said from: a UTF-16 offset in the text as given. An English word is
    /// said from its start throughout.
    pub offset: usize,
}

/// A u against an o, an i against an e.
const CLOSE_ROUND: f64 = 0.65;
const CLOSE_SPREAD: f64 = 0.72;

/// How far a mouth is open, and in what shape.
type Mouth = (Viseme, f64);
const NARROW: Mouth = (Viseme::Narrow, 1.0);
const KANA_I: Mouth = (Viseme::Wide, CLOSE_SPREAD);
const KANA_U: Mouth = (Viseme::Round, CLOSE_ROUND);

/// How a run of Chinese characters reads, without tones: one entry for each character (code point), in
/// order, whatever it is given back for one that has no reading; `None` when there is no dictionary.
pub type Readings<'a> = dyn FnMut(&str) -> Option<Vec<String>> + 'a;

/// The row of mouth shapes for `text`. `locale`: the language it is read in, when known; in
/// Japanese its characters are not read as Chinese, and `readings` is not asked.
pub fn compile(text: &str, locale: Option<&str>, readings: &mut Readings) -> Vec<Cue> {
    let line = bounded(text);
    let mut row = Row {
        cues: Vec::new(),
        offset: 0,
    };
    let japanese = Language::of(locale) == Language::Japanese;
    let mut from = 0;
    while from < line.chars.len() {
        let han = !japanese && is_han(line.chars[from]);
        let to = if japanese {
            line.chars.len()
        } else {
            (from..line.chars.len())
                .find(|i| is_han(line.chars[*i]) != han)
                .unwrap_or(line.chars.len())
        };
        let run = Run {
            chars: &line.chars[from..to],
            offsets: &line.offsets[from..to],
        };
        if han {
            row.han(&run, readings)
        } else {
            row.non_han(&run, japanese)
        }
        from = to;
    }
    coalesce(row.cues)
}

/// Characters read together, and where each came from.
struct Run<'a> {
    chars: &'a [char],
    offsets: &'a [usize],
}

struct Row {
    cues: Vec<Cue>,
    offset: usize,
}

impl Row {
    fn push(&mut self, viseme: Viseme, seconds: f64, emphasis: bool, openness: f64) {
        let duration = if viseme == Viseme::Rest {
            seconds
        } else {
            seconds * ARTICULATION_SCALE
        };
        self.cues.push(Cue {
            viseme,
            duration,
            emphasis,
            openness,
            consonant: false,
            stop: false,
            offset: self.offset,
        });
    }

    fn consonant(&mut self, viseme: Viseme, seconds: f64, openness: f64) {
        self.push(viseme, seconds, false, openness);
        if let Some(cue) = self.cues.last_mut() {
            cue.consonant = true;
        }
    }

    fn han(&mut self, run: &Run, readings: &mut Readings) {
        match readings(&run.chars.iter().collect::<String>()) {
            Some(syllables) => {
                for (i, syllable) in syllables.iter().enumerate() {
                    self.offset = run.offsets[i.min(run.offsets.len() - 1)];
                    self.syllable(syllable);
                }
            }
            // With nothing to read it by, one shape a character, varied by its code point.
            None => {
                for (c, offset) in run.chars.iter().zip(run.offsets) {
                    self.offset = *offset;
                    let viseme = varied(*c);
                    self.push(viseme, 0.195, viseme == Viseme::Open, 1.0);
                }
            }
        }
    }

    /// A Chinese syllable: its initial briefly, then the vowel it is held in.
    fn syllable(&mut self, raw: &str) {
        let syllable: String = raw
            .to_lowercase()
            .chars()
            .filter(|c| c.is_ascii_lowercase() || *c == 'ü')
            .collect();
        if syllable.is_empty() {
            return;
        }
        let initial = if ["ch", "sh", "zh"].iter().any(|i| syllable.starts_with(i)) {
            &syllable[..2]
        } else if syllable.starts_with(|c: char| c.is_ascii_lowercase() && !"aeiouv".contains(c)) {
            &syllable[..1]
        } else {
            ""
        };
        match initial {
            "" => {}
            "b" | "p" | "m" => self.consonant(Viseme::Closed, 0.05, 1.0),
            // A w glides in from a u.
            "w" => self.consonant(Viseme::Round, 0.06, CLOSE_ROUND),
            _ => self.consonant(Viseme::Narrow, 0.05, 1.0),
        }
        let rest = &syllable[initial.len()..];
        let last = if rest.is_empty() { &syllable } else { rest };
        let apical = last == "i" && matches!(initial, "ch" | "sh" | "zh" | "c" | "r" | "s" | "z");
        let (viseme, openness) = if apical { NARROW } else { final_vowel(last) };
        self.push(
            viseme,
            if initial.is_empty() { 0.195 } else { 0.145 },
            last.contains('a'),
            openness,
        );
    }

    fn non_han(&mut self, run: &Run, japanese: bool) {
        let mut from = 0;
        while from < run.chars.len() {
            let start = (from..run.chars.len())
                .find(|i| run.chars[*i].is_ascii_alphabetic())
                .unwrap_or(run.chars.len());
            self.symbols(
                &Run {
                    chars: &run.chars[from..start],
                    offsets: &run.offsets[from..start],
                },
                japanese,
            );
            let mut end = start;
            while end < run.chars.len()
                && (run.chars[end].is_ascii_alphabetic()
                    || (matches!(run.chars[end], '\'' | '’')
                        && run.chars.get(end + 1).is_some_and(char::is_ascii_alphabetic)))
            {
                end += 1;
            }
            if end > start {
                self.offset = run.offsets[start];
                self.word(
                    &run.chars[start..end]
                        .iter()
                        .map(char::to_ascii_lowercase)
                        .collect::<Vec<_>>(),
                );
            }
            from = end;
        }
    }

    fn symbols(&mut self, run: &Run, japanese: bool) {
        for (i, &c) in run.chars.iter().enumerate() {
            self.offset = run.offsets[i];
            if is_kana(c) || c == 'ー' || (japanese && is_han(c)) {
                self.kana(run.chars, i);
            } else if let Some(pause) = pause_seconds(c) {
                self.push(Viseme::Rest, pause, false, 1.0);
            } else if c.is_numeric() {
                let viseme = [Viseme::Narrow, Viseme::Wide, Viseme::Open, Viseme::Round][c as usize % 4];
                self.push(viseme, 0.15, viseme == Viseme::Open, 1.0);
            }
        }
    }

    /// One kana, or a kanji said in Japanese.
    fn kana(&mut self, chars: &[char], i: usize) {
        let kana = hiragana(chars[i]);
        let next = chars.get(i + 1).copied().map(hiragana);
        if kana == 'っ' {
            self.consonant(Viseme::Closed, 0.135, 1.0);
            if let Some(cue) = self.cues.last_mut() {
                cue.stop = true;
            }
            return;
        }
        if kana == 'ん' {
            // An n takes the place of what follows it: the lips meet before a b, p or m.
            let viseme = if next.is_some_and(is_labial) {
                Viseme::Closed
            } else {
                Viseme::Narrow
            };
            self.push(viseme, 0.135, false, 1.0);
            return;
        }
        if is_labial(kana) {
            self.consonant(Viseme::Closed, 0.04, 1.0);
        }
        if gives_way(chars[i], next) {
            // きょ is one beat, held in its o; ふぁ comes in from the rounding of its ふ.
            if "うくぐふ".contains(kana) {
                self.consonant(Viseme::Round, 0.04, CLOSE_ROUND);
            } else if kana != 'ゔ' {
                self.consonant(Viseme::Narrow, 0.04, 1.0);
            }
            return;
        }
        if let Some((viseme, openness)) = japanese_mouth(&chars[..=i]) {
            self.push(viseme, 0.135, viseme == Viseme::Open, openness);
        }
    }

    /// An English word, by its spelling, and the breath after it.
    fn word(&mut self, word: &[char]) {
        let mut i = 0;
        // Its first vowel is the stressed one.
        let mut first = true;
        while i < word.len() {
            let pair = (word[i], word.get(i + 1).copied().unwrap_or('\0'));
            let vowel = match pair {
                ('t' | 's' | 'c' | 'z', 'h') => {
                    self.consonant(Viseme::Narrow, 0.055, 1.0);
                    i += 2;
                    continue;
                }
                ('j', _) => {
                    self.consonant(Viseme::Narrow, 0.055, 1.0);
                    i += 1;
                    continue;
                }
                ('b' | 'm' | 'p', _) => {
                    self.consonant(Viseme::Closed, 0.05, 1.0);
                    i += 1;
                    continue;
                }
                ('o', 'o') => (Viseme::Round, 0.13, CLOSE_ROUND, 2),
                ('o', 'u' | 'w' | 'a' | 'r') => (Viseme::Round, 0.13, 1.0, 2),
                ('e' | 'i', 'e') => (Viseme::Wide, 0.12, CLOSE_SPREAD, 2),
                ('e', 'a' | 'i' | 'y') => (Viseme::Wide, 0.12, 1.0, 2),
                ('a', 'i' | 'y' | 'u' | 'w') => (Viseme::Open, 0.13, 1.0, 2),
                ('o', _) => (Viseme::Round, 0.11, 1.0, 1),
                ('u', _) => (Viseme::Round, 0.11, CLOSE_ROUND, 1),
                ('e', _) => (Viseme::Wide, 0.105, 1.0, 1),
                ('i' | 'y', _) => (Viseme::Wide, 0.105, CLOSE_SPREAD, 1),
                ('a', _) => (Viseme::Open, 0.12, 1.0, 1),
                ('f' | 'v', _) => {
                    self.consonant(Viseme::Narrow, 0.06, 1.0);
                    i += 1;
                    continue;
                }
                ('w' | 'q', _) => {
                    self.consonant(Viseme::Round, 0.06, CLOSE_ROUND);
                    i += 1;
                    continue;
                }
                _ => {
                    self.consonant(Viseme::Narrow, 0.05, 1.0);
                    i += 1;
                    continue;
                }
            };
            let (viseme, seconds, openness, letters) = vowel;
            self.push(viseme, seconds, first, openness);
            first = false;
            i += letters;
        }
        self.push(Viseme::Rest, 0.035, false, 1.0);
    }
}

/// The mouth a Chinese final is held in: its main vowel, not whichever letter comes first.
fn final_vowel(last: &str) -> Mouth {
    if last.contains('a') {
        // a leads wherever it is (ai, ao, ian, uang): hao is open, not round.
        (Viseme::Open, 1.0)
    } else if last.contains('o') {
        (Viseme::Round, 1.0)
    } else if last.contains(['u', 'ü', 'v']) && !last.contains('e') {
        (Viseme::Round, CLOSE_ROUND)
    } else if last.contains('e') {
        (Viseme::Wide, 1.0)
    } else if last.contains('i') {
        (Viseme::Wide, CLOSE_SPREAD)
    } else {
        NARROW
    }
}

/// The kana of each vowel, small ones included. A katakana reads as its hiragana.
fn kana_vowel(kana: char) -> Option<Mouth> {
    Some(match kana {
        _ if "あかがさざただなはばぱまやらわぁゃゎゕゖ".contains(kana) => (Viseme::Open, 1.0),
        _ if "いきぎしじちぢにひびぴみりゐぃ".contains(kana) => KANA_I,
        _ if "うくぐすずつづぬふぶぷむゆるゔぅゅ".contains(kana) => KANA_U,
        _ if "えけげせぜてでねへべぺめれゑぇ".contains(kana) => (Viseme::Wide, 1.0),
        _ if "おこごそぞとどのほぼぽもよろをぉょ".contains(kana) => (Viseme::Round, 1.0),
        _ => return None,
    })
}

fn is_labial(kana: char) -> bool {
    "ばびぶべぼぱぴぷぺぽまみむめもゔ".contains(kana)
}

fn is_small(kana: char) -> bool {
    "ぁぃぅぇぉゃゅょゎ".contains(kana)
}

/// Whether the small kana `next` takes the vowel of `c` (きょ, ティ, トゥ) and does not just draw it
/// out (ねぇ, ありがとぅ).
fn gives_way(c: char, next: Option<char>) -> bool {
    let kana = hiragana(c);
    let Some(next) = next.filter(|n| is_small(*n) && !is_small(kana)) else {
        return false;
    };
    let vowel = kana_vowel(kana);
    if vowel == kana_vowel(next) && !"ゃゅょゎ".contains(next) {
        return false;
    }
    vowel == Some(KANA_I) || vowel == Some(KANA_U) || "てでテデトド".contains(c)
}

/// The mouth the last of `chars` is held in, or none when it has none of its own. A ー is held in
/// that of the kana it lengthens.
fn japanese_mouth(chars: &[char]) -> Option<Mouth> {
    let Some(&c) = chars.iter().rev().find(|c| **c != 'ー') else {
        return Some(NARROW);
    };
    match hiragana(c) {
        'ん' => Some(NARROW),
        'っ' => Some((Viseme::Closed, 1.0)),
        kana => kana_vowel(kana).or_else(|| is_han(kana).then(|| (varied(kana), 1.0))),
    }
}

fn hiragana(c: char) -> char {
    if matches!(c, 'ァ'..='ヶ') {
        char::from_u32(c as u32 - 0x60).unwrap_or(c)
    } else {
        c
    }
}

/// A shape for a character with no reading, by its code point.
fn varied(c: char) -> Viseme {
    [Viseme::Narrow, Viseme::Open, Viseme::Wide, Viseme::Round][c as usize % 4]
}

/// The same shape twice running is one, while it is short.
fn coalesce(cues: Vec<Cue>) -> Vec<Cue> {
    let mut row: Vec<Cue> = Vec::with_capacity(cues.len());
    for cue in cues {
        let limit = if cue.viseme == Viseme::Rest { 0.64 } else { 0.28 };
        match row.last_mut() {
            Some(last)
                if last.viseme == cue.viseme
                    && last.openness == cue.openness
                    // Lips held shut through an ん are held apart from those of the p after it.
                    && (cue.viseme != Viseme::Closed || last.consonant == cue.consonant)
                    && last.duration + cue.duration <= limit =>
            {
                last.duration += cue.duration;
                last.emphasis |= cue.emphasis;
                last.stop |= cue.stop;
                // Run into a vowel of its own shape, a consonant is part of it.
                last.consonant &= cue.consonant;
            }
            _ => row.push(cue),
        }
    }
    row
}
