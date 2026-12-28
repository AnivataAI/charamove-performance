//! What moves her lands on her as on the web (`src/anime25drig/composeRecord.fixture.ts` records it).

use charamove_performance::clips::ClipPose;
use charamove_performance::compose::{self, Acting, Face, Pose, Sources, StickerPose, Stickers};
use charamove_performance::gate::{Gate, Weights};
use charamove_performance::looks::Look;
use charamove_performance::speaking::Offset;
use charamove_performance::thinking::ThinkingPose;
use serde::Deserialize;

#[derive(Deserialize)]
struct Frame {
    before: ([f64; 9], [f64; 26]),
    gate: [[f64; 3]; 8],
    looking: [f64; 6],
    clip: [f64; 18],
    groove: [f64; 9],
    thinking: [f64; 9],
    sway: [f64; 4],
    acting: [f64; 23],
    sticker: [f64; 20],
    speaking: [f64; 7],
    shown: [f64; 5],
    riding: [f64; 9],
    posed: ([f64; 9], [f64; 26]),
    rest: f64,
    mouth: [f64; 5],
    smile: f64,
    after: [f64; 26],
}

fn same(ours: &[f64], webs: &[f64], at: impl std::fmt::Debug) {
    assert_eq!(ours.len(), webs.len(), "at {at:?}");
    for (index, (our, web)) in ours.iter().zip(webs).enumerate() {
        assert!(
            (our - web).abs() < 1e-9,
            "value {index} at {at:?}: {our}, the web's {web}"
        );
    }
}

fn pose([angle_x, angle_y, angle_z, body, arm_y, arm_pos, eye_x, eye_y, brow]: [f64; 9]) -> Pose {
    Pose {
        angle_x,
        angle_y,
        angle_z,
        body,
        arm_y,
        arm_pos,
        eye_x,
        eye_y,
        brow,
    }
}

fn pose_values(p: &Pose) -> [f64; 9] {
    [
        p.angle_x, p.angle_y, p.angle_z, p.body, p.arm_y, p.arm_pos, p.eye_x, p.eye_y, p.brow,
    ]
}

fn stickers([anger, speechless, maniac, silly, lovestruck]: [f64; 5]) -> Stickers {
    Stickers {
        anger,
        speechless,
        maniac,
        silly,
        lovestruck,
    }
}

fn sticker_values(s: &Stickers) -> [f64; 5] {
    [s.anger, s.speechless, s.maniac, s.silly, s.lovestruck]
}

fn face((at, f): &([f64; 9], [f64; 26])) -> Face {
    Face {
        pose: pose(*at),
        lid_l: f[0],
        lid_r: f[1],
        iris_scale: f[2],
        brow_tilt: f[3],
        brow_tilt_l: f[4],
        brow_tilt_r: f[5],
        eye_smile: f[6],
        eye_wide: f[7],
        eye_dizzy: f[8],
        eye_squeeze: f[9],
        eye_cry: f[10],
        stickers: stickers([f[11], f[12], f[13], f[14], f[15]]),
        lip_curve: f[16],
        jaw: f[17],
        mouth_wide: f[18],
        mouth_round: f[19],
        mouth_narrow: f[20],
        mouth_seal: f[21],
        mouth_cy: f[22],
        mouth_cang: f[23],
        mouth_scale: f[24],
        bust: f[25],
    }
}

fn face_values(f: &Face) -> [f64; 26] {
    let [anger, speechless, maniac, silly, lovestruck] = sticker_values(&f.stickers);
    [
        f.lid_l,
        f.lid_r,
        f.iris_scale,
        f.brow_tilt,
        f.brow_tilt_l,
        f.brow_tilt_r,
        f.eye_smile,
        f.eye_wide,
        f.eye_dizzy,
        f.eye_squeeze,
        f.eye_cry,
        anger,
        speechless,
        maniac,
        silly,
        lovestruck,
        f.lip_curve,
        f.jaw,
        f.mouth_wide,
        f.mouth_round,
        f.mouth_narrow,
        f.mouth_seal,
        f.mouth_cy,
        f.mouth_cang,
        f.mouth_scale,
        f.bust,
    ]
}

fn sources(frame: &Frame) -> Sources {
    let [angle_x, angle_y, angle_z, body, eye_x, eye_y] = frame.looking;
    let looking = Look {
        angle_x,
        angle_y,
        angle_z,
        body,
        eye_x,
        eye_y,
    };
    let c = frame.clip;
    let clip = ClipPose {
        angle_x: c[0],
        angle_y: c[1],
        angle_z: c[2],
        body: c[3],
        eye_x: c[4],
        eye_y: c[5],
        brow: c[6],
        brow_tilt: c[7],
        eye_open: c[8],
        iris: c[9],
        eye_smile: c[10],
        eye_wide: c[11],
        wink: c[12],
        mouth_form: c[13],
        mouth_open: c[14],
        mouth_round: c[15],
        arm_y: c[16],
        arm_pos: c[17],
        ambient: 1.0,
    };
    let t = frame.thinking;
    let thinking = ThinkingPose {
        angle_x: t[0],
        angle_y: t[1],
        angle_z: t[2],
        eye_x: t[3],
        eye_y: t[4],
        brow: t[5],
        mouth_cy: t[6],
        mouth_cang: t[7],
        mouth_scale: t[8],
    };
    let [angle_x, angle_y, angle_z, body] = frame.sway;
    let sway = Pose {
        angle_x,
        angle_y,
        angle_z,
        body,
        ..Pose::default()
    };
    let a = frame.acting;
    let acting = Acting {
        pose: pose([0.0, a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]]),
        brow_tilt: a[8],
        eye_open: a[9],
        iris: a[10],
        eye_smile: a[11],
        eye_wide: a[12],
        eye_dizzy: a[13],
        eye_squeeze: a[14],
        eye_cry: a[15],
        mouth_form: a[16],
        stickers: stickers([a[17], a[18], a[19], a[20], a[21]]),
        bust: a[22],
    };
    let s = frame.sticker;
    let sticker = StickerPose {
        pose: pose([s[0], s[1], s[2], s[3], 0.0, 0.0, s[4], s[5], s[6]]),
        brow_tilt: s[7],
        brow_tilt_l: s[8],
        brow_tilt_r: s[9],
        eye_open: s[10],
        iris: s[11],
        mouth_form: s[12],
        mouth_open: s[13],
        mouth_cy: s[14],
        mouth_cang: s[15],
        mouth_scale: s[16],
        lovestruck_mouth_open: s[17],
        lovestruck_mouth_round: s[18],
        lovestruck_mouth_scale: s[19],
    };
    let [brow, eye_open, head_pitch, head_roll, body, arm_y, arm_pos] = frame.speaking;
    let speaking = Offset {
        brow,
        eye_open,
        head_pitch,
        head_roll,
        body,
        arm_y,
        arm_pos,
    };
    Sources {
        looking,
        clip,
        groove: pose(frame.groove),
        thinking,
        sway,
        acting,
        sticker,
        speaking,
    }
}

#[test]
fn what_moves_her_lands_on_her_as_on_the_web() {
    let frames: Vec<Frame> = serde_json::from_str(include_str!("../fixtures/compose.json")).expect("the record reads");
    assert_eq!(frames.len(), 160);
    for (at, frame) in frames.iter().enumerate() {
        let weights = |[gaze, head_body, expression]: [f64; 3]| Weights {
            gaze,
            head_body,
            expression,
        };
        let g = frame.gate;
        let gate = Gate {
            ambient: weights(g[0]),
            random: weights(g[1]),
            groove: weights(g[2]),
            thinking: weights(g[3]),
            performance: weights(g[4]),
            stylized: weights(g[5]),
            co_speech: weights(g[6]),
            speech_mouth: g[7][0],
            groove_mouth: g[7][1],
        };
        let sources = sources(frame);
        let mut her = face(&frame.before);
        let shown = compose::stickers(&her, &sources.acting);
        same(&sticker_values(&shown), &frame.shown, ("shown", at));
        let riding = compose::pose(&mut her, &gate, &sources);
        same(&pose_values(&riding), &frame.riding, ("riding", at));
        same(&pose_values(&her.pose), &frame.posed.0, ("posed", at));
        same(&face_values(&her), &frame.posed.1, ("posed face", at));
        compose::expression(
            &mut her,
            &sources.acting,
            &sources.sticker,
            frame.rest,
            gate.performance.expression,
            gate.stylized.expression,
        );
        compose::speech(
            &mut her,
            frame.mouth,
            sources.speaking.eye_open,
            frame.smile,
            gate.co_speech.expression,
        );
        same(&face_values(&her), &frame.after, ("after", at));
    }
}
