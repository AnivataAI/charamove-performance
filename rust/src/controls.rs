//! What a director may ask of her, one control at a time: her head, gaze, eyes, brows, mouth, comic
//! faces, hands and body, each in its own units, and how it goes into the driver
//! (`src/anime25drig/{directedPose,actingField,faceShift}.ts`).

use crate::compose::{Acting, Pose};

macro_rules! controls {
    ($($control:ident $name:literal,)*) => {
        /// One of them.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum Control { $($control,)* }

        impl Control {
            pub const ALL: [Control; COUNT] = [$(Control::$control,)*];

            pub fn name(self) -> &'static str {
                match self { $(Control::$control => $name,)* }
            }

            pub fn parse(name: &str) -> Option<Control> {
                match name { $($name => Some(Control::$control),)* _ => None }
            }
        }
    };
}

/// How many there are.
pub const COUNT: usize = 48;

controls! {
    HeadTurn "headTurn",
    HeadNod "headNod",
    HeadTilt "headTilt",
    TorsoTurn "torsoTurn",
    TorsoLean "torsoLean",
    TorsoRise "torsoRise",
    TorsoPitch "torsoPitch",
    GazeHorizontal "gazeHorizontal",
    GazeVertical "gazeVertical",
    LeftArmRaise "leftArmRaise",
    RightArmRaise "rightArmRaise",
    LeftArmSwing "leftArmSwing",
    RightArmSwing "rightArmSwing",
    EyeOpenLeft "eyeOpenLeft",
    EyeOpenRight "eyeOpenRight",
    EyeSmile "eyeSmile",
    EyeWide "eyeWide",
    BrowLift "browLift",
    BrowTiltLeft "browTiltLeft",
    BrowTiltRight "browTiltRight",
    MouthSmile "mouthSmile",
    MouthOpen "mouthOpen",
    MouthWide "mouthWide",
    MouthRound "mouthRound",
    MouthNarrow "mouthNarrow",
    MouthSeal "mouthSeal",
    MusicNotes "musicNotes",
    QuestionMark "questionMark",
    SleepZ "sleepZ",
    Sparkles "sparkles",
    Blush "blush",
    Angry "angry",
    Speechless "speechless",
    Maniac "maniac",
    Silly "silly",
    Lovestruck "lovestruck",
    Cry "cry",
    Dizzy "dizzy",
    HairSway "hairSway",
    ChestSway "chestSway",
    LeftHandWave "leftHandWave",
    LeftHandPoint "leftHandPoint",
    LeftHandChest "leftHandChest",
    LeftHandChin "leftHandChin",
    RightHandWave "rightHandWave",
    RightHandPoint "rightHandPoint",
    RightHandChest "rightHandChest",
    RightHandChin "rightHandChin",
}

/// Which of her channels a control is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Channel {
    Mouth,
    Expression,
    Gaze,
    HeadBody,
}

/// How far a control goes, and where it is when nothing asks for it (the performance contract's).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Range {
    pub min: f64,
    pub max: f64,
    pub rest: f64,
}

/// Something for each control.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PerControl<T>(pub [T; COUNT]);

impl<T: Copy + Default> Default for PerControl<T> {
    fn default() -> Self {
        PerControl([T::default(); COUNT])
    }
}

impl<T: Copy> PerControl<T> {
    pub fn of(each: impl Fn(Control) -> T) -> Self {
        PerControl(Control::ALL.map(each))
    }

    pub fn iter(&self) -> impl Iterator<Item = (Control, T)> + '_ {
        Control::ALL.into_iter().zip(self.0)
    }
}

impl<T> std::ops::Index<Control> for PerControl<T> {
    type Output = T;

    fn index(&self, control: Control) -> &T {
        &self.0[control as usize]
    }
}

impl<T> std::ops::IndexMut<Control> for PerControl<T> {
    fn index_mut(&mut self, control: Control) -> &mut T {
        &mut self.0[control as usize]
    }
}

/// How far a head tilt goes at most, in radians, and how the driver's roll gets there: slowly at
/// first, which everyday motion keeps to, then past a knee faster (the player's `headRollRadians`).
const HEAD_TILT_RADIANS: f64 = 0.42;
const HEAD_ROLL_RADIANS: f64 = 0.15;
const HEAD_TILT_KNEE: f64 = 0.45;

/// The driver's roll that rolls her head by `radians`, up to the full tilt.
pub fn head_roll(radians: f64) -> f64 {
    if radians == 0.0 {
        return 0.0;
    }
    let roll = radians.abs().min(HEAD_TILT_RADIANS);
    let knee = HEAD_TILT_KNEE * HEAD_ROLL_RADIANS;
    if roll <= knee {
        return radians.signum() * roll / HEAD_ROLL_RADIANS;
    }
    let past_knee = 1.0 - HEAD_TILT_KNEE;
    let linear = past_knee * HEAD_ROLL_RADIANS;
    let curve = HEAD_TILT_RADIANS - HEAD_ROLL_RADIANS;
    let past = (-linear + (linear * linear + 4.0 * curve * (roll - knee)).sqrt()) / (2.0 * curve);
    radians.signum() * (HEAD_TILT_KNEE + past_knee * past)
}

impl Control {
    pub fn channel(self) -> Channel {
        use Control as C;
        match self {
            C::GazeHorizontal | C::GazeVertical => Channel::Gaze,
            _ if self.articulates() => Channel::Mouth,
            C::HeadTurn
            | C::HeadNod
            | C::HeadTilt
            | C::TorsoTurn
            | C::TorsoLean
            | C::TorsoRise
            | C::TorsoPitch
            | C::LeftArmRaise
            | C::RightArmRaise
            | C::LeftArmSwing
            | C::RightArmSwing
            | C::HairSway
            | C::ChestSway
            | C::LeftHandWave
            | C::LeftHandPoint
            | C::LeftHandChest
            | C::LeftHandChin
            | C::RightHandWave
            | C::RightHandPoint
            | C::RightHandChest
            | C::RightHandChin => Channel::HeadBody,
            _ => Channel::Expression,
        }
    }

    /// Her mouth's shapes, which her voice takes while it sounds.
    pub fn articulates(self) -> bool {
        matches!(
            self,
            Control::MouthOpen | Control::MouthWide | Control::MouthRound | Control::MouthNarrow | Control::MouthSeal
        )
    }

    /// Where in a change of face it goes: her eyes' aim first, then her lids, her brows and mouth,
    /// her head after, her body last.
    pub fn stage(self) -> u8 {
        use Control as C;
        match self {
            C::GazeHorizontal | C::GazeVertical => 0,
            C::EyeOpenLeft | C::EyeOpenRight | C::EyeSmile | C::EyeWide | C::Cry | C::Dizzy => 1,
            C::HeadTurn | C::HeadNod | C::HeadTilt => 3,
            C::TorsoTurn
            | C::TorsoLean
            | C::TorsoRise
            | C::TorsoPitch
            | C::LeftArmRaise
            | C::RightArmRaise
            | C::LeftArmSwing
            | C::RightArmSwing
            | C::HairSway
            | C::ChestSway => 4,
            _ => 2,
        }
    }

    /// Her head, body and eyes' aim may go past their goal and back, wind up first and travel in
    /// arcs; her lids, brows and mouth only open and close.
    pub fn carries_momentum(self) -> bool {
        matches!(self.stage(), 0 | 3 | 4)
    }

    /// Where she looks and how she holds her head and body: a move of it sets off at once and
    /// settles in, where her lids and mouth ease both ways.
    pub fn swings(self) -> bool {
        self.carries_momentum() && !matches!(self, Control::HairSway | Control::ChestSway)
    }

    /// A move along it bows another off its straight line, at its middle: a turning head dips, a
    /// nod tips it aside a little, a look across sinks. Which, by what share of the move, and
    /// whether to the side it happens to take.
    pub fn arc(self) -> Option<(Control, f64, bool)> {
        match self {
            Control::HeadTurn => Some((Control::HeadNod, -0.45, false)),
            Control::HeadNod => Some((Control::HeadTilt, 0.35, true)),
            Control::GazeHorizontal => Some((Control::GazeVertical, -0.25, false)),
            Control::TorsoTurn => Some((Control::TorsoRise, -0.3, false)),
            _ => None,
        }
    }

    /// `value` in the driver's units. Up is positive here and down there; a tilt is its share of
    /// the full one, not of the roll that everyday motion keeps to.
    pub fn driven(self, value: f64) -> f64 {
        match self {
            Control::GazeVertical => -value,
            Control::HeadTilt => head_roll(value * HEAD_TILT_RADIANS),
            Control::HairSway => value * 1.5,
            Control::ChestSway => value * 4.0,
            _ => value,
        }
    }

    /// What `pose` asks of it.
    pub(crate) fn posed(self, pose: &Pose) -> f64 {
        match self {
            Control::HeadTurn => pose.angle_x,
            Control::HeadNod => pose.angle_y,
            Control::HeadTilt => pose.angle_z,
            Control::TorsoLean => pose.body,
            Control::GazeHorizontal => pose.eye_x,
            Control::GazeVertical => pose.eye_y,
            Control::BrowLift => pose.brow,
            _ => 0.0,
        }
    }

    /// Whether `acting` moves it, or what it goes with.
    pub(crate) fn moved_by(self, acting: &Acting) -> bool {
        use Control as C;
        let part = match self {
            C::EyeOpenLeft | C::EyeOpenRight => acting.eye_open,
            C::BrowTiltLeft | C::BrowTiltRight => acting.brow_tilt,
            C::LeftArmRaise | C::RightArmRaise => acting.pose.arm_y,
            C::LeftArmSwing | C::RightArmSwing => acting.pose.arm_pos,
            C::HeadTurn => 0.0,
            C::EyeSmile => acting.eye_smile,
            C::EyeWide => acting.eye_wide,
            C::MouthSmile => acting.mouth_form,
            C::Angry => acting.stickers.anger,
            C::Speechless => acting.stickers.speechless,
            C::Maniac => acting.stickers.maniac,
            C::Silly => acting.stickers.silly,
            C::Lovestruck => acting.stickers.lovestruck,
            C::Cry => acting.eye_cry,
            C::Dizzy => acting.eye_dizzy,
            C::ChestSway => acting.bust,
            _ => self.posed(&acting.pose),
        };
        part.abs() > 1e-6
    }
}
