//! What moves her, from every source, onto her face and pose once a frame
//! (`src/anime25drig/{driverComposition,poseCompositor,performanceExpressionApply}.ts`).
//!
//! A frame goes through in this order: [`stickers`] says which sticker faces show, [`pose`] lands
//! everything that moves her head, body, arms, gaze and brow, [`expression`] her acting's and her
//! sticker faces' looks, and [`speech`] her words' mouth and the smile of a laugh.

use crate::clips::ClipPose;
use crate::ease::smootherstep;
use crate::gate::{Gate, Weights};
use crate::looks::Look;
use crate::speaking::Offset;
use crate::thinking::ThinkingPose;

/// What several sources move at once: offsets, or where they have got to.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Pose {
    pub angle_x: f64,
    pub angle_y: f64,
    pub angle_z: f64,
    pub body: f64,
    pub arm_y: f64,
    pub arm_pos: f64,
    pub eye_x: f64,
    pub eye_y: f64,
    pub brow: f64,
}

impl Pose {
    /// `offset` onto it, each part as far as the channel it falls in plays, eased toward the end
    /// of its range: what comes after has room left.
    fn add(&mut self, offset: &Pose, plays: &Weights) {
        let (head_body, gaze, expression) = (share(plays.head_body), share(plays.gaze), share(plays.expression));
        for (value, offset, amount) in [
            (&mut self.angle_x, offset.angle_x, head_body),
            (&mut self.angle_y, offset.angle_y, head_body),
            (&mut self.angle_z, offset.angle_z, head_body),
            (&mut self.body, offset.body, head_body),
            (&mut self.arm_y, offset.arm_y, head_body),
            (&mut self.arm_pos, offset.arm_pos, head_body),
            (&mut self.eye_x, offset.eye_x, gaze),
            (&mut self.eye_y, offset.eye_y, gaze),
            (&mut self.brow, offset.brow, expression),
        ] {
            if amount > 0.0 {
                *value = signed(*value, offset * amount);
            }
        }
    }
}

impl From<&Look> for Pose {
    fn from(look: &Look) -> Pose {
        Pose {
            angle_x: look.angle_x,
            angle_y: look.angle_y,
            angle_z: look.angle_z,
            body: look.body,
            eye_x: look.eye_x,
            eye_y: look.eye_y,
            ..Pose::default()
        }
    }
}

impl From<&ClipPose> for Pose {
    fn from(clip: &ClipPose) -> Pose {
        Pose {
            angle_x: clip.angle_x,
            angle_y: clip.angle_y,
            angle_z: clip.angle_z,
            body: clip.body,
            arm_y: clip.arm_y,
            arm_pos: clip.arm_pos,
            eye_x: clip.eye_x,
            eye_y: clip.eye_y,
            brow: clip.brow,
        }
    }
}

impl From<&ThinkingPose> for Pose {
    fn from(thinking: &ThinkingPose) -> Pose {
        Pose {
            angle_x: thinking.angle_x,
            angle_y: thinking.angle_y,
            angle_z: thinking.angle_z,
            eye_x: thinking.eye_x,
            eye_y: thinking.eye_y,
            brow: thinking.brow,
            ..Pose::default()
        }
    }
}

impl From<&Offset> for Pose {
    fn from(speaking: &Offset) -> Pose {
        Pose {
            angle_y: speaking.head_pitch,
            angle_z: speaking.head_roll,
            body: speaking.body,
            arm_y: speaking.arm_y,
            arm_pos: speaking.arm_pos,
            brow: speaking.brow,
            ..Pose::default()
        }
    }
}

/// How far each sticker face is on.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Stickers {
    pub anger: f64,
    pub speechless: f64,
    pub maniac: f64,
    pub silly: f64,
    pub lovestruck: f64,
}

/// Everything about her a source here writes, as the figure takes it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Face {
    pub pose: Pose,
    pub lid_l: f64,
    pub lid_r: f64,
    pub iris_scale: f64,
    pub brow_tilt: f64,
    pub brow_tilt_l: f64,
    pub brow_tilt_r: f64,
    pub eye_smile: f64,
    pub eye_wide: f64,
    pub eye_dizzy: f64,
    pub eye_squeeze: f64,
    pub eye_cry: f64,
    pub stickers: Stickers,
    pub lip_curve: f64,
    pub jaw: f64,
    pub mouth_wide: f64,
    pub mouth_round: f64,
    pub mouth_narrow: f64,
    pub mouth_seal: f64,
    pub mouth_cy: f64,
    pub mouth_cang: f64,
    pub mouth_scale: f64,
    pub bust: f64,
}

/// How much her bust moves with her, as she is drawn.
const BUST: f64 = 2.5;

impl Default for Face {
    /// As she is drawn.
    fn default() -> Face {
        Face {
            pose: Pose::default(),
            lid_l: 1.0,
            lid_r: 1.0,
            iris_scale: 1.0,
            brow_tilt: 0.0,
            brow_tilt_l: 0.0,
            brow_tilt_r: 0.0,
            eye_smile: 0.0,
            eye_wide: 0.0,
            eye_dizzy: 0.0,
            eye_squeeze: 0.0,
            eye_cry: 0.0,
            stickers: Stickers::default(),
            lip_curve: 0.0,
            jaw: 0.0,
            mouth_wide: 0.0,
            mouth_round: 0.0,
            mouth_narrow: 0.0,
            mouth_seal: 0.0,
            mouth_cy: 0.0,
            mouth_cang: 0.0,
            mouth_scale: 1.0,
            bust: BUST,
        }
    }
}

/// What her acting asks of her: her cues and her reaction to a touch, summed
/// (`PerformanceExpressionOffset`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Acting {
    pub pose: Pose,
    pub brow_tilt: f64,
    pub eye_open: f64,
    pub iris: f64,
    pub eye_smile: f64,
    pub eye_wide: f64,
    pub eye_dizzy: f64,
    pub eye_squeeze: f64,
    pub eye_cry: f64,
    pub mouth_form: f64,
    pub stickers: Stickers,
    pub bust: f64,
}

impl Acting {
    fn parts(&mut self) -> [&mut f64; 24] {
        let (pose, stickers) = (&mut self.pose, &mut self.stickers);
        [
            &mut pose.angle_x,
            &mut pose.angle_y,
            &mut pose.angle_z,
            &mut pose.body,
            &mut pose.arm_y,
            &mut pose.arm_pos,
            &mut pose.eye_x,
            &mut pose.eye_y,
            &mut pose.brow,
            &mut self.brow_tilt,
            &mut self.eye_open,
            &mut self.iris,
            &mut self.eye_smile,
            &mut self.eye_wide,
            &mut self.eye_dizzy,
            &mut self.eye_squeeze,
            &mut self.eye_cry,
            &mut self.mouth_form,
            &mut self.bust,
            &mut stickers.anger,
            &mut stickers.speechless,
            &mut stickers.maniac,
            &mut stickers.silly,
            &mut stickers.lovestruck,
        ]
    }

    /// `other` onto it, `amount` of it.
    pub(crate) fn add(&mut self, other: &Acting, amount: f64) {
        let mut other = *other;
        for (value, other) in self.parts().into_iter().zip(other.parts()) {
            *value += *other * amount;
        }
    }

    pub(crate) fn scale(&mut self, amount: f64) {
        for value in self.parts() {
            *value *= amount;
        }
    }
}

/// How her sticker faces move her as they play (`StylizedExpressionMotion`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StickerPose {
    pub pose: Pose,
    pub brow_tilt: f64,
    pub brow_tilt_l: f64,
    pub brow_tilt_r: f64,
    pub eye_open: f64,
    pub iris: f64,
    pub mouth_form: f64,
    pub mouth_open: f64,
    pub mouth_cy: f64,
    pub mouth_cang: f64,
    pub mouth_scale: f64,
    /// Her lovestruck mouth, which gives way to her voice.
    pub lovestruck_mouth_open: f64,
    pub lovestruck_mouth_round: f64,
    pub lovestruck_mouth_scale: f64,
}

/// What moves her this frame, before the gate.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Sources {
    pub looking: Look,
    pub clip: ClipPose,
    /// Her sway to a song.
    pub groove: Pose,
    pub thinking: ThinkingPose,
    /// Her breath, and standing her weight's shift.
    pub sway: Pose,
    pub acting: Acting,
    pub sticker: StickerPose,
    pub speaking: Offset,
}

/// How much further her acting nods and rolls her head than the rest of it.
const ACTING_NOD_EXTRA: f64 = 0.1;
const ACTING_ROLL_EXTRA: f64 = 0.18;
/// ...and her voice nods it, and moves her brow and eyes.
const SPEECH_NOD_EXTRA: f64 = 0.15;
const SPEECH_FACE_EXTRA: f64 = 0.12;

/// Which sticker faces show, `acting` counted in: a dizzy, squeezed or crying face blocks them.
pub fn stickers(face: &Face, acting: &Acting) -> Stickers {
    let blocked = unit(face.eye_dizzy, acting.eye_dizzy)
        .max(unit(face.eye_squeeze, acting.eye_squeeze))
        .max(unit(face.eye_cry, acting.eye_cry));
    let (on, asked) = (&face.stickers, &acting.stickers);
    let shows = |on: f64, asked: f64| unit(on, asked) * (1.0 - blocked);
    Stickers {
        anger: shows(on.anger, asked.anger),
        speechless: shows(on.speechless, asked.speechless),
        maniac: shows(on.maniac, asked.maniac),
        silly: shows(on.silly, asked.silly),
        lovestruck: shows(on.lovestruck, asked.lovestruck),
    }
}

/// Everything that moves her head, body, arms, gaze and brow, onto them at once; with it the rest
/// of what her clips, her thinking and her acting's bust do. Gives back the part that follows her
/// breath and her voice, which rides on a pose she is directed to.
pub fn pose(face: &mut Face, gate: &Gate, sources: &Sources) -> Pose {
    let speaking = Pose::from(&sources.speaking);
    let voice_extra = Pose {
        angle_y: sources.speaking.head_pitch * SPEECH_NOD_EXTRA,
        brow: sources.speaking.brow * SPEECH_FACE_EXTRA,
        ..Pose::default()
    };
    let mut riding = Pose::default();
    for (offset, plays) in [
        (&sources.sway, &gate.ambient),
        (&speaking, &gate.co_speech),
        (&voice_extra, &gate.co_speech),
    ] {
        riding.add(offset, plays);
    }
    let acting_extra = Pose {
        angle_y: sources.acting.pose.angle_y * ACTING_NOD_EXTRA,
        angle_z: sources.acting.pose.angle_z * ACTING_ROLL_EXTRA,
        ..Pose::default()
    };
    let mut sum = Pose::default();
    for (offset, plays) in [
        (&Pose::from(&sources.looking), &gate.ambient),
        (&Pose::from(&sources.clip), &gate.random),
        (&sources.groove, &gate.groove),
        (&Pose::from(&sources.thinking), &gate.thinking),
        (&sources.sway, &gate.ambient),
        (&sources.acting.pose, &gate.performance),
        (&sources.sticker.pose, &gate.stylized),
        (&speaking, &gate.co_speech),
        (&acting_extra, &gate.performance),
        (&voice_extra, &gate.co_speech),
    ] {
        sum.add(offset, plays);
    }
    face.pose.add(
        &sum,
        &Weights {
            gaze: 1.0,
            head_body: 1.0,
            expression: 1.0,
        },
    );

    // A voice or a song has her mouth; an idle mood only colours a free one.
    let free = (1.0 - gate.speech_mouth.clamp(0.0, 1.0)) * (1.0 - gate.groove_mouth.clamp(0.0, 1.0));
    clip(face, &sources.clip, gate.random.expression.clamp(0.0, 1.0), free);
    let amount = gate.thinking.expression.clamp(0.0, 1.0);
    if amount > 0.0 {
        face.mouth_cy = signed(face.mouth_cy, sources.thinking.mouth_cy * amount);
        face.mouth_cang = signed(face.mouth_cang, sources.thinking.mouth_cang * amount);
        face.mouth_scale = mouth_scale(face.mouth_scale, sources.thinking.mouth_scale * amount);
    }
    face.bust = mix(
        face.bust,
        sources.acting.bust * gate.performance.head_body,
        0.0,
        4.0,
        BUST,
    );
    riding
}

/// The face of one of her clips.
fn clip(face: &mut Face, clip: &ClipPose, amount: f64, free: f64) {
    if amount <= 0.0 {
        return;
    }
    face.eye_smile = unit(face.eye_smile, clip.eye_smile * amount);
    face.eye_wide = unit(face.eye_wide, clip.eye_wide * amount);
    // A wink only ever shuts a lid.
    if clip.wink != 0.0 {
        face.lid_l = lid(face.lid_l, -clip.wink.max(0.0) * amount);
        face.lid_r = lid(face.lid_r, -(-clip.wink).max(0.0) * amount);
    }
    let mouth = amount * free;
    if mouth > 0.0 {
        face.lip_curve = signed(face.lip_curve, clip.mouth_form * mouth);
        face.jaw = face.jaw.max(clip.mouth_open * mouth);
        face.mouth_round = face.mouth_round.max(clip.mouth_round * mouth);
    }
    face.brow_tilt = signed(face.brow_tilt, clip.brow_tilt * amount);
    lids(face, clip.eye_open * amount);
    face.iris_scale = iris(face.iris_scale, clip.iris * amount);
}

/// The looks of her acting and her sticker faces, as far as each plays (`acts`, `sticks`: their
/// gates' expression). `rest` is how far her voice leaves her mouth at rest, already eased.
pub fn expression(face: &mut Face, acting: &Acting, sticker: &StickerPose, rest: f64, acts: f64, sticks: f64) {
    let (acts, sticks) = (acts.clamp(0.0, 1.0), sticks.clamp(0.0, 1.0));
    face.brow_tilt = signed(face.brow_tilt, acting.brow_tilt * acts);
    lids(face, acting.eye_open * acts);
    face.lip_curve = signed(face.lip_curve, acting.mouth_form * acts);
    face.iris_scale = iris(face.iris_scale, acting.iris * acts);
    let asked = &acting.stickers;
    for (value, offset) in [
        (&mut face.eye_dizzy, acting.eye_dizzy),
        (&mut face.eye_squeeze, acting.eye_squeeze),
        (&mut face.eye_cry, acting.eye_cry),
        (&mut face.eye_smile, acting.eye_smile),
        (&mut face.eye_wide, acting.eye_wide),
        (&mut face.stickers.anger, asked.anger),
        (&mut face.stickers.speechless, asked.speechless),
        (&mut face.stickers.maniac, asked.maniac),
        (&mut face.stickers.silly, asked.silly),
        (&mut face.stickers.lovestruck, asked.lovestruck),
    ] {
        *value = unit(*value, offset * acts);
    }

    for (value, offset) in [
        (&mut face.brow_tilt_l, sticker.brow_tilt_l),
        (&mut face.brow_tilt_r, sticker.brow_tilt_r),
        (&mut face.brow_tilt, sticker.brow_tilt),
        (&mut face.lip_curve, sticker.mouth_form),
        (&mut face.mouth_cy, sticker.mouth_cy),
        (&mut face.mouth_cang, sticker.mouth_cang),
    ] {
        *value = signed(*value, offset * sticks);
    }
    lids(face, sticker.eye_open * sticks);
    face.iris_scale = iris(face.iris_scale, sticker.iris * sticks);
    // Her lovestruck mouth gives way to her voice by an eased share, not at once.
    let lovestruck = 0.18 + 0.82 * rest.clamp(0.0, 1.0);
    face.jaw = face
        .jaw
        .max(sticker.mouth_open * sticks)
        .max(sticker.lovestruck_mouth_open * lovestruck * sticks);
    face.mouth_round = face
        .mouth_round
        .max(sticker.lovestruck_mouth_round * lovestruck * sticks);
    let scale = sticker.mouth_scale + sticker.lovestruck_mouth_scale * lovestruck;
    face.mouth_scale = mouth_scale(face.mouth_scale, scale * sticks);
}

/// How far a laugh smiles in her eyes and the corners of her mouth.
const LAUGH_EYE_SMILE: f64 = 0.65;
const LAUGH_LIP_CURVE: f64 = 0.6;

/// The mouth her words shape (how open, wide, round, narrow and shut), her eyes with the beat of
/// them and the smile of a laugh, as far as her voice has her face (`plays`: its gate's expression).
pub fn speech(face: &mut Face, [open, wide, round, narrow, seal]: [f64; 5], eye_open: f64, smile: f64, plays: f64) {
    face.jaw = face.jaw.max(open);
    face.mouth_wide = face.mouth_wide.max(wide);
    face.mouth_round = face.mouth_round.max(round);
    face.mouth_narrow = face.mouth_narrow.max(narrow);
    face.mouth_seal = face.mouth_seal.max(seal);
    let eye_open = eye_open * plays;
    lids(face, eye_open + finite(eye_open) * SPEECH_FACE_EXTRA);
    // The words keep the mouth's opening and shape. From a low or crying mouth a laugh lifts the
    // corners by as much (a wry smile), rather than snapping a sad mouth into a happy one.
    let smile = smile * plays;
    if smile > 0.0 {
        face.eye_smile = face.eye_smile.max(smile * LAUGH_EYE_SMILE);
        let lift = smile * LAUGH_LIP_CURVE;
        face.lip_curve = if face.lip_curve >= 0.0 {
            face.lip_curve.max(lift)
        } else {
            (face.lip_curve + lift).min(lift)
        };
    }
}

fn lids(face: &mut Face, offset: f64) {
    face.lid_l = lid(face.lid_l, offset);
    face.lid_r = lid(face.lid_r, offset);
}

/// A lid below this is shut, and what would open it a little leaves it so.
const SHUT: f64 = 0.12;

/// A lid opened or closed by `offset`: one that is shut stays shut (`mixEyeOpen`).
pub fn lid(open: f64, offset: f64) -> f64 {
    let (open, offset) = (open.clamp(0.0, 1.0), finite(offset));
    let influence = if offset > 0.0 { smootherstep(open / SHUT) } else { 1.0 };
    (open + offset * influence).clamp(0.0, 1.0)
}

fn unit(base: f64, offset: f64) -> f64 {
    mix(base, offset, 0.0, 1.0, 0.0)
}

fn signed(base: f64, offset: f64) -> f64 {
    mix(base, offset, -1.0, 1.0, 0.0)
}

fn iris(base: f64, offset: f64) -> f64 {
    mix(base, offset, 0.5, 1.3, 1.0)
}

fn mouth_scale(base: f64, offset: f64) -> f64 {
    mix(base, offset, 0.5, 1.5, 1.0)
}

/// Where a channel stops moving in step with what is asked of it, of the way to its end.
const EASES_FROM: f64 = 0.8;

/// `offset` onto `base` in a channel that runs from `min` to `max` and rests at `neutral`: in full
/// most of the way out, then ever less, so that it never stops dead at its end
/// (`mixBoundedExpressionChannel`).
pub fn mix(base: f64, offset: f64, min: f64, max: f64, neutral: f64) -> f64 {
    let (base, offset) = (finite(base).clamp(min, max), finite(offset));
    let direction = if offset > 0.0 { 1.0 } else { -1.0 };
    let end = if offset > 0.0 { max } else { min };
    let span = (end - neutral).abs();
    if offset == 0.0 || span <= 0.0 {
        return base;
    }
    let (mut value, mut left) = (base, offset.abs());
    for until in [neutral, neutral + direction * span * EASES_FROM] {
        let step = left.min((direction * (until - value)).max(0.0));
        value += direction * step;
        left -= step;
        if left <= 0.0 {
            return value.clamp(min, max);
        }
    }
    let room = (direction * (end - value)).max(0.0);
    if room <= 0.0 {
        return value.clamp(min, max);
    }
    (value + direction * (left * room / (left + room))).clamp(min, max)
}

fn share(value: f64) -> f64 {
    finite(value).clamp(0.0, 1.0)
}

fn finite(value: f64) -> f64 {
    if value.is_finite() { value } else { 0.0 }
}
