//! How a figure moves over time, written once and run on every platform.
//!
//! So far:
//!
//! - Her mouth: a line's text as a row of mouth shapes ([`visemes`]), how long it takes to say
//!   ([`timing`]), the row laid along the line's sound ([`timeline`]), and what a shape asks of the
//!   face ([`jaw`]). The numbers are the web's (`src/speech/`, `src/anime25drig/speechDriver.ts`) to
//!   the last bit, for finite numbers and characters both sides' Unicode versions know:
//!   `tests/mouth.rs` holds them to `fixtures/mouth.json`, which the web records.
//! - Her idle life: her looking about ([`looks`]), her small clips ([`clips`]), her thinking pose
//!   ([`thinking`]), and how much of each source of her pose plays ([`gate`]). What she does and when
//!   is decided by whoever directs her ([`direction`]), what is left to chance is handed in
//!   ([`chance`]). `tests/idle.rs` holds them to `fixtures/idle.json`, which the web records.
//! - Her as she speaks: her mouth along a line with no sound to go by ([`line`]), a line's beats
//!   ([`prosody`]), how each plays out ([`beats`]), what they do to her pose ([`speaking`]), and how
//!   quickly she follows ([`quality`]). `tests/speaking.rs` holds them to `fixtures/speaking.json`.
//! - Her performing: what each cue asks of her and how several are laid out ([`cues`]), what a touch
//!   does ([`touch`]), both as they play ([`performing`]), her sticker faces acted out
//!   ([`stylized`]), and how she bears herself between ([`bearing`]). `tests/performing.rs` holds
//!   them to `fixtures/performing.json`.
//! - Her as a director has her: what may be asked of her ([`controls`]), a pose and a look held, and
//!   how she gets from one to the next ([`directed`]), and a score of beats, on words or at a time
//!   ([`score`]), laid over it ([`acting`]). `tests/directed.rs` holds them to
//!   `fixtures/directed.json`.
//! - What reaches her and what she is in the middle of: which performances she is given at all
//!   ([`admission`]), her behaviors from start to end ([`schedule`]), what a pointer does on her
//!   ([`gesture`]), and what is told of it ([`encounter`]). `tests/interacting.rs` holds them to
//!   `fixtures/interacting.json`.
//! - All of it, her acting and her sticker faces landed on her once a frame ([`compose`]).
//!   `tests/compose.rs` holds it to `fixtures/compose.json`.

pub mod acting;
pub mod admission;
pub mod bearing;
pub mod beats;
pub mod chance;
pub mod clips;
pub mod compose;
pub mod controls;
pub mod cues;
pub mod directed;
pub mod direction;
pub mod ease;
pub mod encounter;
pub mod gate;
pub mod gesture;
pub mod jaw;
pub mod line;
pub mod looks;
pub mod performing;
pub mod prosody;
pub mod quality;
pub mod schedule;
pub mod score;
pub mod speaking;
pub mod stylized;
mod text;
pub mod thinking;
pub mod timeline;
pub mod timing;
pub mod touch;
pub mod visemes;

/// A mouth shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Viseme {
    Rest,
    Closed,
    Open,
    Wide,
    Round,
    Narrow,
}
