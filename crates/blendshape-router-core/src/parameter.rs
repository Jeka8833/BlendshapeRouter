// Numbers are part of the public API: never change or reuse them. The first 88 follow VRCFaceTracking.
// After a change run the tests: they update the copy in blendshape-router-ffi.
/// Everything the library accepts. The first 88 have the order of `UnifiedExpressions` in VRCFaceTracking.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
#[repr(i32)]
pub enum Parameter {
    /// 0 to 1.
    EyeSquintRight = 0,
    /// 0 to 1.
    EyeSquintLeft = 1,
    /// 0 to 1.
    EyeWideRight = 2,
    /// 0 to 1.
    EyeWideLeft = 3,
    /// 0 to 1.
    BrowPinchRight = 4,
    /// 0 to 1.
    BrowPinchLeft = 5,
    /// 0 to 1.
    BrowLowererRight = 6,
    /// 0 to 1.
    BrowLowererLeft = 7,
    /// 0 to 1.
    BrowInnerUpRight = 8,
    /// 0 to 1.
    BrowInnerUpLeft = 9,
    /// 0 to 1.
    BrowOuterUpRight = 10,
    /// 0 to 1.
    BrowOuterUpLeft = 11,
    /// 0 to 1.
    NasalDilationRight = 12,
    /// 0 to 1.
    NasalDilationLeft = 13,
    /// 0 to 1.
    NasalConstrictRight = 14,
    /// 0 to 1.
    NasalConstrictLeft = 15,
    /// 0 to 1.
    CheekSquintRight = 16,
    /// 0 to 1.
    CheekSquintLeft = 17,
    /// 0 to 1.
    CheekPuffRight = 18,
    /// 0 to 1.
    CheekPuffLeft = 19,
    /// 0 to 1.
    CheekSuckRight = 20,
    /// 0 to 1.
    CheekSuckLeft = 21,
    /// 0 to 1.
    JawOpen = 22,
    /// 0 to 1.
    JawRight = 23,
    /// 0 to 1.
    JawLeft = 24,
    /// 0 to 1.
    JawForward = 25,
    /// 0 to 1.
    JawBackward = 26,
    /// 0 to 1.
    JawClench = 27,
    /// 0 to 1.
    JawMandibleRaise = 28,
    /// 0 to 1.
    MouthClosed = 29,
    /// 0 to 1.
    LipSuckUpperRight = 30,
    /// 0 to 1.
    LipSuckUpperLeft = 31,
    /// 0 to 1.
    LipSuckLowerRight = 32,
    /// 0 to 1.
    LipSuckLowerLeft = 33,
    /// 0 to 1.
    LipSuckCornerRight = 34,
    /// 0 to 1.
    LipSuckCornerLeft = 35,
    /// 0 to 1.
    LipFunnelUpperRight = 36,
    /// 0 to 1.
    LipFunnelUpperLeft = 37,
    /// 0 to 1.
    LipFunnelLowerRight = 38,
    /// 0 to 1.
    LipFunnelLowerLeft = 39,
    /// 0 to 1.
    LipPuckerUpperRight = 40,
    /// 0 to 1.
    LipPuckerUpperLeft = 41,
    /// 0 to 1.
    LipPuckerLowerRight = 42,
    /// 0 to 1.
    LipPuckerLowerLeft = 43,
    /// 0 to 1.
    MouthUpperUpRight = 44,
    /// 0 to 1.
    MouthUpperUpLeft = 45,
    /// 0 to 1.
    MouthUpperDeepenRight = 46,
    /// 0 to 1.
    MouthUpperDeepenLeft = 47,
    /// 0 to 1.
    NoseSneerRight = 48,
    /// 0 to 1.
    NoseSneerLeft = 49,
    /// 0 to 1.
    MouthLowerDownRight = 50,
    /// 0 to 1.
    MouthLowerDownLeft = 51,
    /// 0 to 1.
    MouthUpperRight = 52,
    /// 0 to 1.
    MouthUpperLeft = 53,
    /// 0 to 1.
    MouthLowerRight = 54,
    /// 0 to 1.
    MouthLowerLeft = 55,
    /// 0 to 1.
    MouthCornerPullRight = 56,
    /// 0 to 1.
    MouthCornerPullLeft = 57,
    /// 0 to 1.
    MouthCornerSlantRight = 58,
    /// 0 to 1.
    MouthCornerSlantLeft = 59,
    /// 0 to 1.
    MouthFrownRight = 60,
    /// 0 to 1.
    MouthFrownLeft = 61,
    /// 0 to 1.
    MouthStretchRight = 62,
    /// 0 to 1.
    MouthStretchLeft = 63,
    /// 0 to 1.
    MouthDimpleRight = 64,
    /// 0 to 1.
    MouthDimpleLeft = 65,
    /// 0 to 1.
    MouthRaiserUpper = 66,
    /// 0 to 1.
    MouthRaiserLower = 67,
    /// 0 to 1.
    MouthPressRight = 68,
    /// 0 to 1.
    MouthPressLeft = 69,
    /// 0 to 1.
    MouthTightenerRight = 70,
    /// 0 to 1.
    MouthTightenerLeft = 71,
    /// 0 to 1.
    TongueOut = 72,
    /// 0 to 1.
    TongueUp = 73,
    /// 0 to 1.
    TongueDown = 74,
    /// 0 to 1.
    TongueRight = 75,
    /// 0 to 1.
    TongueLeft = 76,
    /// 0 to 1.
    TongueRoll = 77,
    /// 0 to 1.
    TongueBendDown = 78,
    /// 0 to 1.
    TongueCurlUp = 79,
    /// 0 to 1.
    TongueSquish = 80,
    /// 0 to 1.
    TongueFlat = 81,
    /// 0 to 1.
    TongueTwistRight = 82,
    /// 0 to 1.
    TongueTwistLeft = 83,
    /// 0 to 1.
    SoftPalateClose = 84,
    /// 0 to 1.
    ThroatSwallow = 85,
    /// 0 to 1.
    NeckFlexRight = 86,
    /// 0 to 1.
    NeckFlexLeft = 87,
    /// 0 = open, 1 = closed.
    EyeClosedRight = 88,
    /// 0 = open, 1 = closed.
    EyeClosedLeft = 89,
    /// 0 to 1.
    EyeLookUpRight = 90,
    /// 0 to 1.
    EyeLookDownRight = 91,
    /// 0 to 1.
    EyeLookInRight = 92,
    /// 0 to 1.
    EyeLookOutRight = 93,
    /// 0 to 1.
    EyeLookUpLeft = 94,
    /// 0 to 1.
    EyeLookDownLeft = 95,
    /// 0 to 1.
    EyeLookInLeft = 96,
    /// 0 to 1.
    EyeLookOutLeft = 97,
    /// Pupil diameter in centimetres, 0 to 1. 0 = no data.
    PupilDiameterRight = 98,
    /// Pupil diameter in centimetres, 0 to 1. 0 = no data.
    PupilDiameterLeft = 99,
    /// -1 to 1.
    HeadPositionX = 100,
    /// -1 to 1.
    HeadPositionY = 101,
    /// -1 to 1.
    HeadPositionZ = 102,
    /// Quaternion, 4 values: x, y, z, w.
    HeadRotation = 103,
    /// Quaternion, 4 values: x, y, z, w.
    EyeRotationRight = 104,
    /// Quaternion, 4 values: x, y, z, w.
    EyeRotationLeft = 105,
}

impl Parameter {
    /// All parameters, ordered by number.
    pub const ALL: [Parameter; 106] = [
        Parameter::EyeSquintRight,
        Parameter::EyeSquintLeft,
        Parameter::EyeWideRight,
        Parameter::EyeWideLeft,
        Parameter::BrowPinchRight,
        Parameter::BrowPinchLeft,
        Parameter::BrowLowererRight,
        Parameter::BrowLowererLeft,
        Parameter::BrowInnerUpRight,
        Parameter::BrowInnerUpLeft,
        Parameter::BrowOuterUpRight,
        Parameter::BrowOuterUpLeft,
        Parameter::NasalDilationRight,
        Parameter::NasalDilationLeft,
        Parameter::NasalConstrictRight,
        Parameter::NasalConstrictLeft,
        Parameter::CheekSquintRight,
        Parameter::CheekSquintLeft,
        Parameter::CheekPuffRight,
        Parameter::CheekPuffLeft,
        Parameter::CheekSuckRight,
        Parameter::CheekSuckLeft,
        Parameter::JawOpen,
        Parameter::JawRight,
        Parameter::JawLeft,
        Parameter::JawForward,
        Parameter::JawBackward,
        Parameter::JawClench,
        Parameter::JawMandibleRaise,
        Parameter::MouthClosed,
        Parameter::LipSuckUpperRight,
        Parameter::LipSuckUpperLeft,
        Parameter::LipSuckLowerRight,
        Parameter::LipSuckLowerLeft,
        Parameter::LipSuckCornerRight,
        Parameter::LipSuckCornerLeft,
        Parameter::LipFunnelUpperRight,
        Parameter::LipFunnelUpperLeft,
        Parameter::LipFunnelLowerRight,
        Parameter::LipFunnelLowerLeft,
        Parameter::LipPuckerUpperRight,
        Parameter::LipPuckerUpperLeft,
        Parameter::LipPuckerLowerRight,
        Parameter::LipPuckerLowerLeft,
        Parameter::MouthUpperUpRight,
        Parameter::MouthUpperUpLeft,
        Parameter::MouthUpperDeepenRight,
        Parameter::MouthUpperDeepenLeft,
        Parameter::NoseSneerRight,
        Parameter::NoseSneerLeft,
        Parameter::MouthLowerDownRight,
        Parameter::MouthLowerDownLeft,
        Parameter::MouthUpperRight,
        Parameter::MouthUpperLeft,
        Parameter::MouthLowerRight,
        Parameter::MouthLowerLeft,
        Parameter::MouthCornerPullRight,
        Parameter::MouthCornerPullLeft,
        Parameter::MouthCornerSlantRight,
        Parameter::MouthCornerSlantLeft,
        Parameter::MouthFrownRight,
        Parameter::MouthFrownLeft,
        Parameter::MouthStretchRight,
        Parameter::MouthStretchLeft,
        Parameter::MouthDimpleRight,
        Parameter::MouthDimpleLeft,
        Parameter::MouthRaiserUpper,
        Parameter::MouthRaiserLower,
        Parameter::MouthPressRight,
        Parameter::MouthPressLeft,
        Parameter::MouthTightenerRight,
        Parameter::MouthTightenerLeft,
        Parameter::TongueOut,
        Parameter::TongueUp,
        Parameter::TongueDown,
        Parameter::TongueRight,
        Parameter::TongueLeft,
        Parameter::TongueRoll,
        Parameter::TongueBendDown,
        Parameter::TongueCurlUp,
        Parameter::TongueSquish,
        Parameter::TongueFlat,
        Parameter::TongueTwistRight,
        Parameter::TongueTwistLeft,
        Parameter::SoftPalateClose,
        Parameter::ThroatSwallow,
        Parameter::NeckFlexRight,
        Parameter::NeckFlexLeft,
        Parameter::EyeClosedRight,
        Parameter::EyeClosedLeft,
        Parameter::EyeLookUpRight,
        Parameter::EyeLookDownRight,
        Parameter::EyeLookInRight,
        Parameter::EyeLookOutRight,
        Parameter::EyeLookUpLeft,
        Parameter::EyeLookDownLeft,
        Parameter::EyeLookInLeft,
        Parameter::EyeLookOutLeft,
        Parameter::PupilDiameterRight,
        Parameter::PupilDiameterLeft,
        Parameter::HeadPositionX,
        Parameter::HeadPositionY,
        Parameter::HeadPositionZ,
        Parameter::HeadRotation,
        Parameter::EyeRotationRight,
        Parameter::EyeRotationLeft,
    ];
}

impl Parameter {
    /// The 88 shapes of Unified Expressions, in the order of VRCFaceTracking.
    pub fn unified_expressions() -> &'static [Parameter] {
        &Self::ALL[..88]
    }
    /// The stable number.
    pub fn number(self) -> i32 {
        self as i32
    }
    /// From the stable number.
    pub fn from_number(number: i32) -> Option<Parameter> {
        usize::try_from(number).ok().and_then(|n| Self::ALL.get(n)).copied()
    }
    /// Whether the value is a rotation.
    pub fn is_rotation(self) -> bool {
        matches!(self, Self::HeadRotation | Self::EyeRotationRight | Self::EyeRotationLeft)
    }
    /// Smallest and largest value of a number.
    pub(crate) fn range(self) -> (f64, f64) {
        match self {
            Self::HeadPositionX | Self::HeadPositionY | Self::HeadPositionZ => (-1.0, 1.0),
            _ => (0.0, 1.0),
        }
    }
    /// How many values it takes in a frame: 4 for a rotation, 1 for a number.
    pub fn value_count(self) -> usize {
        if self.is_rotation() { 4 } else { 1 }
    }
}
