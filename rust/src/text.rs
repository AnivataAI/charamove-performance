//! A line as it is read: in compatibility form, cut to length, and its characters by script.

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::{canonical_combining_class, compose};
use unicode_script::{Script, UnicodeScript};

/// The most of a line that is read, in UTF-16 units.
pub const MAX_UNITS: usize = 2000;

/// A line in compatibility form (NFKC), to its first [`MAX_UNITS`] UTF-16 units.
pub struct Bounded {
    pub chars: Vec<char>,
    /// The UTF-16 offset in the line as given of what each character came from.
    pub offsets: Vec<usize>,
    /// The cut fell inside a character: its first unit is counted, and says nothing.
    pub split: bool,
}

pub fn bounded(text: &str) -> Bounded {
    let mut out = Bounded {
        chars: Vec::new(),
        offsets: Vec::new(),
        split: false,
    };
    let mut units = 0;
    // What normalizes together: a character and whatever marks or composes with it.
    let mut cluster = String::new();
    let (mut start, mut at) = (0, 0);
    for c in text.chars() {
        if !cluster.is_empty() && !joins(&cluster, c) {
            if !out.take(&cluster, start, &mut units) {
                return out;
            }
            cluster.clear();
        }
        if cluster.is_empty() {
            start = at;
        }
        cluster.push(c);
        at += c.len_utf16();
    }
    out.take(&cluster, start, &mut units);
    out
}

/// Whether `c` normalizes together with the `cluster` before it.
fn joins(cluster: &str, c: char) -> bool {
    // Taken apart: a character that is two in one can lose its first to the one before.
    let Some(first) = std::iter::once(c).nfkd().next() else {
        return false;
    };
    canonical_combining_class(first) != 0 || cluster.nfkc().last().is_some_and(|last| compose(last, first).is_some())
}

impl Bounded {
    /// Adds a cluster; false once the line is as long as is read.
    fn take(&mut self, cluster: &str, start: usize, units: &mut usize) -> bool {
        for c in cluster.nfkc() {
            if *units + c.len_utf16() > MAX_UNITS {
                self.split = *units < MAX_UNITS;
                return false;
            }
            *units += c.len_utf16();
            self.chars.push(c);
            self.offsets.push(start);
        }
        true
    }
}

pub fn is_han(c: char) -> bool {
    c.script() == Script::Han
}

pub fn is_kana(c: char) -> bool {
    matches!(c.script(), Script::Hiragana | Script::Katakana)
}

pub fn is_hangul(c: char) -> bool {
    c.script() == Script::Hangul
}

pub fn is_latin(c: char) -> bool {
    c.script() == Script::Latin
}

/// A space as JavaScript's `\s` has it.
pub fn is_space(c: char) -> bool {
    c == '\u{feff}' || (c.is_whitespace() && c != '\u{85}')
}
