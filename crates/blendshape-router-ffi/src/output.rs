// Made by tests/enums.rs. Numbers are part of the public API: never change or reuse them.
use boltffi::*;

/// Every value the library can send, for all protocols. The prefix names the protocol.
#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum Output {
    #[cfg(feature = "vrcft")]
    /// `v2/EyeSquintRight`.
    VrcV2EyeSquintRight = 1000,
    #[cfg(feature = "vrcft")]
    /// `v2/EyeSquintLeft`.
    VrcV2EyeSquintLeft = 1001,
    #[cfg(feature = "vrcft")]
    /// `v2/EyeWideRight`.
    VrcV2EyeWideRight = 1002,
    #[cfg(feature = "vrcft")]
    /// `v2/EyeWideLeft`.
    VrcV2EyeWideLeft = 1003,
    #[cfg(feature = "vrcft")]
    /// `v2/BrowPinchRight`.
    VrcV2BrowPinchRight = 1004,
    #[cfg(feature = "vrcft")]
    /// `v2/BrowPinchLeft`.
    VrcV2BrowPinchLeft = 1005,
    #[cfg(feature = "vrcft")]
    /// `v2/BrowLowererRight`.
    VrcV2BrowLowererRight = 1006,
    #[cfg(feature = "vrcft")]
    /// `v2/BrowLowererLeft`.
    VrcV2BrowLowererLeft = 1007,
    #[cfg(feature = "vrcft")]
    /// `v2/BrowInnerUpRight`.
    VrcV2BrowInnerUpRight = 1008,
    #[cfg(feature = "vrcft")]
    /// `v2/BrowInnerUpLeft`.
    VrcV2BrowInnerUpLeft = 1009,
    #[cfg(feature = "vrcft")]
    /// `v2/BrowOuterUpRight`.
    VrcV2BrowOuterUpRight = 1010,
    #[cfg(feature = "vrcft")]
    /// `v2/BrowOuterUpLeft`.
    VrcV2BrowOuterUpLeft = 1011,
    #[cfg(feature = "vrcft")]
    /// `v2/NasalDilationRight`.
    VrcV2NasalDilationRight = 1012,
    #[cfg(feature = "vrcft")]
    /// `v2/NasalDilationLeft`.
    VrcV2NasalDilationLeft = 1013,
    #[cfg(feature = "vrcft")]
    /// `v2/NasalConstrictRight`.
    VrcV2NasalConstrictRight = 1014,
    #[cfg(feature = "vrcft")]
    /// `v2/NasalConstrictLeft`.
    VrcV2NasalConstrictLeft = 1015,
    #[cfg(feature = "vrcft")]
    /// `v2/CheekSquintRight`.
    VrcV2CheekSquintRight = 1016,
    #[cfg(feature = "vrcft")]
    /// `v2/CheekSquintLeft`.
    VrcV2CheekSquintLeft = 1017,
    #[cfg(feature = "vrcft")]
    /// `v2/CheekPuffRight`.
    VrcV2CheekPuffRight = 1018,
    #[cfg(feature = "vrcft")]
    /// `v2/CheekPuffLeft`.
    VrcV2CheekPuffLeft = 1019,
    #[cfg(feature = "vrcft")]
    /// `v2/CheekSuckRight`.
    VrcV2CheekSuckRight = 1020,
    #[cfg(feature = "vrcft")]
    /// `v2/CheekSuckLeft`.
    VrcV2CheekSuckLeft = 1021,
    #[cfg(feature = "vrcft")]
    /// `v2/JawOpen`.
    VrcV2JawOpen = 1022,
    #[cfg(feature = "vrcft")]
    /// `v2/JawRight`.
    VrcV2JawRight = 1023,
    #[cfg(feature = "vrcft")]
    /// `v2/JawLeft`.
    VrcV2JawLeft = 1024,
    #[cfg(feature = "vrcft")]
    /// `v2/JawForward`.
    VrcV2JawForward = 1025,
    #[cfg(feature = "vrcft")]
    /// `v2/JawBackward`.
    VrcV2JawBackward = 1026,
    #[cfg(feature = "vrcft")]
    /// `v2/JawClench`.
    VrcV2JawClench = 1027,
    #[cfg(feature = "vrcft")]
    /// `v2/JawMandibleRaise`.
    VrcV2JawMandibleRaise = 1028,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthClosed`.
    VrcV2MouthClosed = 1029,
    #[cfg(feature = "vrcft")]
    /// `v2/LipSuckUpperRight`.
    VrcV2LipSuckUpperRight = 1030,
    #[cfg(feature = "vrcft")]
    /// `v2/LipSuckUpperLeft`.
    VrcV2LipSuckUpperLeft = 1031,
    #[cfg(feature = "vrcft")]
    /// `v2/LipSuckLowerRight`.
    VrcV2LipSuckLowerRight = 1032,
    #[cfg(feature = "vrcft")]
    /// `v2/LipSuckLowerLeft`.
    VrcV2LipSuckLowerLeft = 1033,
    #[cfg(feature = "vrcft")]
    /// `v2/LipSuckCornerRight`.
    VrcV2LipSuckCornerRight = 1034,
    #[cfg(feature = "vrcft")]
    /// `v2/LipSuckCornerLeft`.
    VrcV2LipSuckCornerLeft = 1035,
    #[cfg(feature = "vrcft")]
    /// `v2/LipFunnelUpperRight`.
    VrcV2LipFunnelUpperRight = 1036,
    #[cfg(feature = "vrcft")]
    /// `v2/LipFunnelUpperLeft`.
    VrcV2LipFunnelUpperLeft = 1037,
    #[cfg(feature = "vrcft")]
    /// `v2/LipFunnelLowerRight`.
    VrcV2LipFunnelLowerRight = 1038,
    #[cfg(feature = "vrcft")]
    /// `v2/LipFunnelLowerLeft`.
    VrcV2LipFunnelLowerLeft = 1039,
    #[cfg(feature = "vrcft")]
    /// `v2/LipPuckerUpperRight`.
    VrcV2LipPuckerUpperRight = 1040,
    #[cfg(feature = "vrcft")]
    /// `v2/LipPuckerUpperLeft`.
    VrcV2LipPuckerUpperLeft = 1041,
    #[cfg(feature = "vrcft")]
    /// `v2/LipPuckerLowerRight`.
    VrcV2LipPuckerLowerRight = 1042,
    #[cfg(feature = "vrcft")]
    /// `v2/LipPuckerLowerLeft`.
    VrcV2LipPuckerLowerLeft = 1043,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthUpperUpRight`.
    VrcV2MouthUpperUpRight = 1044,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthUpperUpLeft`.
    VrcV2MouthUpperUpLeft = 1045,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthUpperDeepenRight`.
    VrcV2MouthUpperDeepenRight = 1046,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthUpperDeepenLeft`.
    VrcV2MouthUpperDeepenLeft = 1047,
    #[cfg(feature = "vrcft")]
    /// `v2/NoseSneerRight`.
    VrcV2NoseSneerRight = 1048,
    #[cfg(feature = "vrcft")]
    /// `v2/NoseSneerLeft`.
    VrcV2NoseSneerLeft = 1049,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthLowerDownRight`.
    VrcV2MouthLowerDownRight = 1050,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthLowerDownLeft`.
    VrcV2MouthLowerDownLeft = 1051,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthUpperRight`.
    VrcV2MouthUpperRight = 1052,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthUpperLeft`.
    VrcV2MouthUpperLeft = 1053,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthLowerRight`.
    VrcV2MouthLowerRight = 1054,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthLowerLeft`.
    VrcV2MouthLowerLeft = 1055,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthCornerPullRight`.
    VrcV2MouthCornerPullRight = 1056,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthCornerPullLeft`.
    VrcV2MouthCornerPullLeft = 1057,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthCornerSlantRight`.
    VrcV2MouthCornerSlantRight = 1058,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthCornerSlantLeft`.
    VrcV2MouthCornerSlantLeft = 1059,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthFrownRight`.
    VrcV2MouthFrownRight = 1060,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthFrownLeft`.
    VrcV2MouthFrownLeft = 1061,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthStretchRight`.
    VrcV2MouthStretchRight = 1062,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthStretchLeft`.
    VrcV2MouthStretchLeft = 1063,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthDimpleRight`.
    VrcV2MouthDimpleRight = 1064,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthDimpleLeft`.
    VrcV2MouthDimpleLeft = 1065,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthRaiserUpper`.
    VrcV2MouthRaiserUpper = 1066,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthRaiserLower`.
    VrcV2MouthRaiserLower = 1067,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthPressRight`.
    VrcV2MouthPressRight = 1068,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthPressLeft`.
    VrcV2MouthPressLeft = 1069,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthTightenerRight`.
    VrcV2MouthTightenerRight = 1070,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthTightenerLeft`.
    VrcV2MouthTightenerLeft = 1071,
    #[cfg(feature = "vrcft")]
    /// `v2/TongueOut`.
    VrcV2TongueOut = 1072,
    #[cfg(feature = "vrcft")]
    /// `v2/TongueUp`.
    VrcV2TongueUp = 1073,
    #[cfg(feature = "vrcft")]
    /// `v2/TongueDown`.
    VrcV2TongueDown = 1074,
    #[cfg(feature = "vrcft")]
    /// `v2/TongueRight`.
    VrcV2TongueRight = 1075,
    #[cfg(feature = "vrcft")]
    /// `v2/TongueLeft`.
    VrcV2TongueLeft = 1076,
    #[cfg(feature = "vrcft")]
    /// `v2/TongueRoll`.
    VrcV2TongueRoll = 1077,
    #[cfg(feature = "vrcft")]
    /// `v2/TongueBendDown`.
    VrcV2TongueBendDown = 1078,
    #[cfg(feature = "vrcft")]
    /// `v2/TongueCurlUp`.
    VrcV2TongueCurlUp = 1079,
    #[cfg(feature = "vrcft")]
    /// `v2/TongueSquish`.
    VrcV2TongueSquish = 1080,
    #[cfg(feature = "vrcft")]
    /// `v2/TongueFlat`.
    VrcV2TongueFlat = 1081,
    #[cfg(feature = "vrcft")]
    /// `v2/TongueTwistRight`.
    VrcV2TongueTwistRight = 1082,
    #[cfg(feature = "vrcft")]
    /// `v2/TongueTwistLeft`.
    VrcV2TongueTwistLeft = 1083,
    #[cfg(feature = "vrcft")]
    /// `v2/SoftPalateClose`.
    VrcV2SoftPalateClose = 1084,
    #[cfg(feature = "vrcft")]
    /// `v2/ThroatSwallow`.
    VrcV2ThroatSwallow = 1085,
    #[cfg(feature = "vrcft")]
    /// `v2/NeckFlexRight`.
    VrcV2NeckFlexRight = 1086,
    #[cfg(feature = "vrcft")]
    /// `v2/NeckFlexLeft`.
    VrcV2NeckFlexLeft = 1087,
    #[cfg(feature = "vrcft")]
    /// `v2/BrowUpLeft`.
    VrcV2BrowUpLeft = 1088,
    #[cfg(feature = "vrcft")]
    /// `v2/BrowUpRight`.
    VrcV2BrowUpRight = 1089,
    #[cfg(feature = "vrcft")]
    /// `v2/BrowDownLeft`.
    VrcV2BrowDownLeft = 1090,
    #[cfg(feature = "vrcft")]
    /// `v2/BrowDownRight`.
    VrcV2BrowDownRight = 1091,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthSmileLeft`.
    VrcV2MouthSmileLeft = 1092,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthSmileRight`.
    VrcV2MouthSmileRight = 1093,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthSadLeft`.
    VrcV2MouthSadLeft = 1094,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthSadRight`.
    VrcV2MouthSadRight = 1095,
    #[cfg(feature = "vrcft")]
    /// `v2/EyeX`.
    VrcV2EyeX = 1096,
    #[cfg(feature = "vrcft")]
    /// `v2/EyeY`.
    VrcV2EyeY = 1097,
    #[cfg(feature = "vrcft")]
    /// `v2/EyeLeftX`.
    VrcV2EyeLeftX = 1098,
    #[cfg(feature = "vrcft")]
    /// `v2/EyeLeftY`.
    VrcV2EyeLeftY = 1099,
    #[cfg(feature = "vrcft")]
    /// `v2/EyeRightX`.
    VrcV2EyeRightX = 1100,
    #[cfg(feature = "vrcft")]
    /// `v2/EyeRightY`.
    VrcV2EyeRightY = 1101,
    #[cfg(feature = "vrcft")]
    /// `v2/EyeOpenLeft`.
    VrcV2EyeOpenLeft = 1102,
    #[cfg(feature = "vrcft")]
    /// `v2/EyeOpenRight`.
    VrcV2EyeOpenRight = 1103,
    #[cfg(feature = "vrcft")]
    /// `v2/EyeOpen`.
    VrcV2EyeOpen = 1104,
    #[cfg(feature = "vrcft")]
    /// `v2/EyeClosedLeft`.
    VrcV2EyeClosedLeft = 1105,
    #[cfg(feature = "vrcft")]
    /// `v2/EyeClosedRight`.
    VrcV2EyeClosedRight = 1106,
    #[cfg(feature = "vrcft")]
    /// `v2/EyeClosed`.
    VrcV2EyeClosed = 1107,
    #[cfg(feature = "vrcft")]
    /// `v2/EyeWide`.
    VrcV2EyeWide = 1108,
    #[cfg(feature = "vrcft")]
    /// `v2/EyeLidLeft`.
    VrcV2EyeLidLeft = 1109,
    #[cfg(feature = "vrcft")]
    /// `v2/EyeLidRight`.
    VrcV2EyeLidRight = 1110,
    #[cfg(feature = "vrcft")]
    /// `v2/EyeLid`.
    VrcV2EyeLid = 1111,
    #[cfg(feature = "vrcft")]
    /// `v2/EyeSquint`.
    VrcV2EyeSquint = 1112,
    #[cfg(feature = "vrcft")]
    /// `v2/EyesSquint`.
    VrcV2EyesSquint = 1113,
    #[cfg(feature = "vrcft")]
    /// `v2/PupilDiameterLeft`.
    VrcV2PupilDiameterLeft = 1114,
    #[cfg(feature = "vrcft")]
    /// `v2/PupilDiameterRight`.
    VrcV2PupilDiameterRight = 1115,
    #[cfg(feature = "vrcft")]
    /// `v2/PupilDiameter`.
    VrcV2PupilDiameter = 1116,
    #[cfg(feature = "vrcft")]
    /// `v2/BrowUp`.
    VrcV2BrowUp = 1117,
    #[cfg(feature = "vrcft")]
    /// `v2/BrowDown`.
    VrcV2BrowDown = 1118,
    #[cfg(feature = "vrcft")]
    /// `v2/BrowInnerUp`.
    VrcV2BrowInnerUp = 1119,
    #[cfg(feature = "vrcft")]
    /// `v2/BrowOuterUp`.
    VrcV2BrowOuterUp = 1120,
    #[cfg(feature = "vrcft")]
    /// `v2/BrowExpressionLeft`.
    VrcV2BrowExpressionLeft = 1121,
    #[cfg(feature = "vrcft")]
    /// `v2/BrowExpressionRight`.
    VrcV2BrowExpressionRight = 1122,
    #[cfg(feature = "vrcft")]
    /// `v2/BrowExpression`.
    VrcV2BrowExpression = 1123,
    #[cfg(feature = "vrcft")]
    /// `v2/JawX`.
    VrcV2JawX = 1124,
    #[cfg(feature = "vrcft")]
    /// `v2/JawZ`.
    VrcV2JawZ = 1125,
    #[cfg(feature = "vrcft")]
    /// `v2/CheekSquint`.
    VrcV2CheekSquint = 1126,
    #[cfg(feature = "vrcft")]
    /// `v2/CheekPuffSuckLeft`.
    VrcV2CheekPuffSuckLeft = 1127,
    #[cfg(feature = "vrcft")]
    /// `v2/CheekPuffSuckRight`.
    VrcV2CheekPuffSuckRight = 1128,
    #[cfg(feature = "vrcft")]
    /// `v2/CheekPuffSuck`.
    VrcV2CheekPuffSuck = 1129,
    #[cfg(feature = "vrcft")]
    /// `v2/CheekSuck`.
    VrcV2CheekSuck = 1130,
    #[cfg(feature = "vrcft")]
    /// `v2/LipSuckUpper`.
    VrcV2LipSuckUpper = 1131,
    #[cfg(feature = "vrcft")]
    /// `v2/LipSuckLower`.
    VrcV2LipSuckLower = 1132,
    #[cfg(feature = "vrcft")]
    /// `v2/LipSuck`.
    VrcV2LipSuck = 1133,
    #[cfg(feature = "vrcft")]
    /// `v2/LipFunnelUpper`.
    VrcV2LipFunnelUpper = 1134,
    #[cfg(feature = "vrcft")]
    /// `v2/LipFunnelLower`.
    VrcV2LipFunnelLower = 1135,
    #[cfg(feature = "vrcft")]
    /// `v2/LipFunnel`.
    VrcV2LipFunnel = 1136,
    #[cfg(feature = "vrcft")]
    /// `v2/LipPuckerUpper`.
    VrcV2LipPuckerUpper = 1137,
    #[cfg(feature = "vrcft")]
    /// `v2/LipPuckerLower`.
    VrcV2LipPuckerLower = 1138,
    #[cfg(feature = "vrcft")]
    /// `v2/LipPuckerLeft`.
    VrcV2LipPuckerLeft = 1139,
    #[cfg(feature = "vrcft")]
    /// `v2/LipPuckerRight`.
    VrcV2LipPuckerRight = 1140,
    #[cfg(feature = "vrcft")]
    /// `v2/LipPucker`.
    VrcV2LipPucker = 1141,
    #[cfg(feature = "vrcft")]
    /// `v2/LipSuckFunnelUpper`.
    VrcV2LipSuckFunnelUpper = 1142,
    #[cfg(feature = "vrcft")]
    /// `v2/LipSuckFunnelUpperLeft`.
    VrcV2LipSuckFunnelUpperLeft = 1143,
    #[cfg(feature = "vrcft")]
    /// `v2/LipSuckFunnelUpperRight`.
    VrcV2LipSuckFunnelUpperRight = 1144,
    #[cfg(feature = "vrcft")]
    /// `v2/LipSuckFunnelLower`.
    VrcV2LipSuckFunnelLower = 1145,
    #[cfg(feature = "vrcft")]
    /// `v2/LipSuckFunnelLowerLeft`.
    VrcV2LipSuckFunnelLowerLeft = 1146,
    #[cfg(feature = "vrcft")]
    /// `v2/LipSuckFunnelLowerRight`.
    VrcV2LipSuckFunnelLowerRight = 1147,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthUpperX`.
    VrcV2MouthUpperX = 1148,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthLowerX`.
    VrcV2MouthLowerX = 1149,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthX`.
    VrcV2MouthX = 1150,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthUpperUp`.
    VrcV2MouthUpperUp = 1151,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthLowerDown`.
    VrcV2MouthLowerDown = 1152,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthOpen`.
    VrcV2MouthOpen = 1153,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthStretch`.
    VrcV2MouthStretch = 1154,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthTightener`.
    VrcV2MouthTightener = 1155,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthPress`.
    VrcV2MouthPress = 1156,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthDimple`.
    VrcV2MouthDimple = 1157,
    #[cfg(feature = "vrcft")]
    /// `v2/NoseSneer`.
    VrcV2NoseSneer = 1158,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthTightenerStretch`.
    VrcV2MouthTightenerStretch = 1159,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthTightenerStretchLeft`.
    VrcV2MouthTightenerStretchLeft = 1160,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthTightenerStretchRight`.
    VrcV2MouthTightenerStretchRight = 1161,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthCornerYLeft`.
    VrcV2MouthCornerYLeft = 1162,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthCornerYRight`.
    VrcV2MouthCornerYRight = 1163,
    #[cfg(feature = "vrcft")]
    /// `v2/MouthCornerY`.
    VrcV2MouthCornerY = 1164,
    #[cfg(feature = "vrcft")]
    /// `v2/SmileFrownLeft`.
    VrcV2SmileFrownLeft = 1165,
    #[cfg(feature = "vrcft")]
    /// `v2/SmileFrownRight`.
    VrcV2SmileFrownRight = 1166,
    #[cfg(feature = "vrcft")]
    /// `v2/SmileFrown`.
    VrcV2SmileFrown = 1167,
    #[cfg(feature = "vrcft")]
    /// `v2/SmileSadLeft`.
    VrcV2SmileSadLeft = 1168,
    #[cfg(feature = "vrcft")]
    /// `v2/SmileSadRight`.
    VrcV2SmileSadRight = 1169,
    #[cfg(feature = "vrcft")]
    /// `v2/SmileSad`.
    VrcV2SmileSad = 1170,
    #[cfg(feature = "vrcft")]
    /// `v2/TongueX`.
    VrcV2TongueX = 1171,
    #[cfg(feature = "vrcft")]
    /// `v2/TongueY`.
    VrcV2TongueY = 1172,
    #[cfg(feature = "vrcft")]
    /// `v2/TongueArchY`.
    VrcV2TongueArchY = 1173,
    #[cfg(feature = "vrcft")]
    /// `v2/TongueShape`.
    VrcV2TongueShape = 1174,
    #[cfg(feature = "vrcft")]
    /// `v2/Head/Yaw`.
    VrcV2HeadYaw = 1175,
    #[cfg(feature = "vrcft")]
    /// `v2/Head/Pitch`.
    VrcV2HeadPitch = 1176,
    #[cfg(feature = "vrcft")]
    /// `v2/Head/Roll`.
    VrcV2HeadRoll = 1177,
    #[cfg(feature = "vrcft")]
    /// `v2/Head/PosX`.
    VrcV2HeadPosX = 1178,
    #[cfg(feature = "vrcft")]
    /// `v2/Head/PosY`.
    VrcV2HeadPosY = 1179,
    #[cfg(feature = "vrcft")]
    /// `v2/Head/PosZ`.
    VrcV2HeadPosZ = 1180,
    #[cfg(feature = "vrcft")]
    /// `v2/PupilDilation`.
    VrcV2PupilDilation = 1181,
    #[cfg(feature = "vrcft")]
    /// `JawOpen`.
    VrcJawOpen = 2000,
    #[cfg(feature = "vrcft")]
    /// `MouthApeShape`.
    VrcMouthApeShape = 2001,
    #[cfg(feature = "vrcft")]
    /// `MouthUpperOverturn`.
    VrcMouthUpperOverturn = 2002,
    #[cfg(feature = "vrcft")]
    /// `MouthLowerOverturn`.
    VrcMouthLowerOverturn = 2003,
    #[cfg(feature = "vrcft")]
    /// `MouthPout`.
    VrcMouthPout = 2004,
    #[cfg(feature = "vrcft")]
    /// `MouthSmileLeft`.
    VrcMouthSmileLeft = 2005,
    #[cfg(feature = "vrcft")]
    /// `MouthSmileRight`.
    VrcMouthSmileRight = 2006,
    #[cfg(feature = "vrcft")]
    /// `MouthSadLeft`.
    VrcMouthSadLeft = 2007,
    #[cfg(feature = "vrcft")]
    /// `MouthSadRight`.
    VrcMouthSadRight = 2008,
    #[cfg(feature = "vrcft")]
    /// `CheekSuck`.
    VrcCheekSuck = 2009,
    #[cfg(feature = "vrcft")]
    /// `MouthUpperUpLeft`.
    VrcMouthUpperUpLeft = 2010,
    #[cfg(feature = "vrcft")]
    /// `MouthUpperUpRight`.
    VrcMouthUpperUpRight = 2011,
    #[cfg(feature = "vrcft")]
    /// `MouthLowerDownLeft`.
    VrcMouthLowerDownLeft = 2012,
    #[cfg(feature = "vrcft")]
    /// `MouthLowerDownRight`.
    VrcMouthLowerDownRight = 2013,
    #[cfg(feature = "vrcft")]
    /// `MouthUpperInside`.
    VrcMouthUpperInside = 2014,
    #[cfg(feature = "vrcft")]
    /// `MouthLowerInside`.
    VrcMouthLowerInside = 2015,
    #[cfg(feature = "vrcft")]
    /// `MouthLowerOverlay`.
    VrcMouthLowerOverlay = 2016,
    #[cfg(feature = "vrcft")]
    /// `TongueLongStep1`.
    VrcTongueLongStep1 = 2017,
    #[cfg(feature = "vrcft")]
    /// `TongueLongStep2`.
    VrcTongueLongStep2 = 2018,
    #[cfg(feature = "vrcft")]
    /// `JawX`.
    VrcJawX = 2019,
    #[cfg(feature = "vrcft")]
    /// `MouthUpper`.
    VrcMouthUpper = 2020,
    #[cfg(feature = "vrcft")]
    /// `MouthLower`.
    VrcMouthLower = 2021,
    #[cfg(feature = "vrcft")]
    /// `MouthX`.
    VrcMouthX = 2022,
    #[cfg(feature = "vrcft")]
    /// `SmileSadLeft`.
    VrcSmileSadLeft = 2023,
    #[cfg(feature = "vrcft")]
    /// `SmileSadRight`.
    VrcSmileSadRight = 2024,
    #[cfg(feature = "vrcft")]
    /// `SmileSad`.
    VrcSmileSad = 2025,
    #[cfg(feature = "vrcft")]
    /// `TongueX`.
    VrcTongueX = 2026,
    #[cfg(feature = "vrcft")]
    /// `TongueY`.
    VrcTongueY = 2027,
    #[cfg(feature = "vrcft")]
    /// `TongueSteps`.
    VrcTongueSteps = 2028,
    #[cfg(feature = "vrcft")]
    /// `PuffSuckLeft`.
    VrcPuffSuckLeft = 2029,
    #[cfg(feature = "vrcft")]
    /// `PuffSuckRight`.
    VrcPuffSuckRight = 2030,
    #[cfg(feature = "vrcft")]
    /// `PuffSuck`.
    VrcPuffSuck = 2031,
    #[cfg(feature = "vrcft")]
    /// `JawOpenApe`.
    VrcJawOpenApe = 2032,
    #[cfg(feature = "vrcft")]
    /// `JawOpenPuff`.
    VrcJawOpenPuff = 2033,
    #[cfg(feature = "vrcft")]
    /// `JawOpenPuffLeft`.
    VrcJawOpenPuffLeft = 2034,
    #[cfg(feature = "vrcft")]
    /// `JawOpenPuffRight`.
    VrcJawOpenPuffRight = 2035,
    #[cfg(feature = "vrcft")]
    /// `JawOpenSuck`.
    VrcJawOpenSuck = 2036,
    #[cfg(feature = "vrcft")]
    /// `JawOpenForward`.
    VrcJawOpenForward = 2037,
    #[cfg(feature = "vrcft")]
    /// `JawOpenOverlay`.
    VrcJawOpenOverlay = 2038,
    #[cfg(feature = "vrcft")]
    /// `MouthUpperUpLeftUpperInside`.
    VrcMouthUpperUpLeftUpperInside = 2039,
    #[cfg(feature = "vrcft")]
    /// `MouthUpperUpLeftPuffLeft`.
    VrcMouthUpperUpLeftPuffLeft = 2040,
    #[cfg(feature = "vrcft")]
    /// `MouthUpperUpLeftApe`.
    VrcMouthUpperUpLeftApe = 2041,
    #[cfg(feature = "vrcft")]
    /// `MouthUpperUpLeftPout`.
    VrcMouthUpperUpLeftPout = 2042,
    #[cfg(feature = "vrcft")]
    /// `MouthUpperUpLeftOverlay`.
    VrcMouthUpperUpLeftOverlay = 2043,
    #[cfg(feature = "vrcft")]
    /// `MouthUpperUpLeftSuck`.
    VrcMouthUpperUpLeftSuck = 2044,
    #[cfg(feature = "vrcft")]
    /// `MouthUpperUpRightUpperInside`.
    VrcMouthUpperUpRightUpperInside = 2045,
    #[cfg(feature = "vrcft")]
    /// `MouthUpperUpRightPuffRight`.
    VrcMouthUpperUpRightPuffRight = 2046,
    #[cfg(feature = "vrcft")]
    /// `MouthUpperUpRightApe`.
    VrcMouthUpperUpRightApe = 2047,
    #[cfg(feature = "vrcft")]
    /// `MouthUpperUpRightPout`.
    VrcMouthUpperUpRightPout = 2048,
    #[cfg(feature = "vrcft")]
    /// `MouthUpperUpRightOverlay`.
    VrcMouthUpperUpRightOverlay = 2049,
    #[cfg(feature = "vrcft")]
    /// `MouthUpperUpRightSuck`.
    VrcMouthUpperUpRightSuck = 2050,
    #[cfg(feature = "vrcft")]
    /// `MouthUpperUpUpperInside`.
    VrcMouthUpperUpUpperInside = 2051,
    #[cfg(feature = "vrcft")]
    /// `MouthUpperUpInside`.
    VrcMouthUpperUpInside = 2052,
    #[cfg(feature = "vrcft")]
    /// `MouthUpperUpPuff`.
    VrcMouthUpperUpPuff = 2053,
    #[cfg(feature = "vrcft")]
    /// `MouthUpperUpPuffLeft`.
    VrcMouthUpperUpPuffLeft = 2054,
    #[cfg(feature = "vrcft")]
    /// `MouthUpperUpPuffRight`.
    VrcMouthUpperUpPuffRight = 2055,
    #[cfg(feature = "vrcft")]
    /// `MouthUpperUpApe`.
    VrcMouthUpperUpApe = 2056,
    #[cfg(feature = "vrcft")]
    /// `MouthUpperUpPout`.
    VrcMouthUpperUpPout = 2057,
    #[cfg(feature = "vrcft")]
    /// `MouthUpperUpOverlay`.
    VrcMouthUpperUpOverlay = 2058,
    #[cfg(feature = "vrcft")]
    /// `MouthUpperUpSuck`.
    VrcMouthUpperUpSuck = 2059,
    #[cfg(feature = "vrcft")]
    /// `MouthLowerDownLeftLowerInside`.
    VrcMouthLowerDownLeftLowerInside = 2060,
    #[cfg(feature = "vrcft")]
    /// `MouthLowerDownLeftPuffLeft`.
    VrcMouthLowerDownLeftPuffLeft = 2061,
    #[cfg(feature = "vrcft")]
    /// `MouthLowerDownLeftApe`.
    VrcMouthLowerDownLeftApe = 2062,
    #[cfg(feature = "vrcft")]
    /// `MouthLowerDownLeftPout`.
    VrcMouthLowerDownLeftPout = 2063,
    #[cfg(feature = "vrcft")]
    /// `MouthLowerDownLeftOverlay`.
    VrcMouthLowerDownLeftOverlay = 2064,
    #[cfg(feature = "vrcft")]
    /// `MouthLowerDownLeftSuck`.
    VrcMouthLowerDownLeftSuck = 2065,
    #[cfg(feature = "vrcft")]
    /// `MouthLowerDownRightLowerInside`.
    VrcMouthLowerDownRightLowerInside = 2066,
    #[cfg(feature = "vrcft")]
    /// `MouthLowerDownRightPuffRight`.
    VrcMouthLowerDownRightPuffRight = 2067,
    #[cfg(feature = "vrcft")]
    /// `MouthLowerDownRightApe`.
    VrcMouthLowerDownRightApe = 2068,
    #[cfg(feature = "vrcft")]
    /// `MouthLowerDownRightPout`.
    VrcMouthLowerDownRightPout = 2069,
    #[cfg(feature = "vrcft")]
    /// `MouthLowerDownRightOverlay`.
    VrcMouthLowerDownRightOverlay = 2070,
    #[cfg(feature = "vrcft")]
    /// `MouthLowerDownRightSuck`.
    VrcMouthLowerDownRightSuck = 2071,
    #[cfg(feature = "vrcft")]
    /// `MouthLowerDownLowerInside`.
    VrcMouthLowerDownLowerInside = 2072,
    #[cfg(feature = "vrcft")]
    /// `MouthLowerDownInside`.
    VrcMouthLowerDownInside = 2073,
    #[cfg(feature = "vrcft")]
    /// `MouthLowerDownPuff`.
    VrcMouthLowerDownPuff = 2074,
    #[cfg(feature = "vrcft")]
    /// `MouthLowerDownPuffLeft`.
    VrcMouthLowerDownPuffLeft = 2075,
    #[cfg(feature = "vrcft")]
    /// `MouthLowerDownPuffRight`.
    VrcMouthLowerDownPuffRight = 2076,
    #[cfg(feature = "vrcft")]
    /// `MouthLowerDownApe`.
    VrcMouthLowerDownApe = 2077,
    #[cfg(feature = "vrcft")]
    /// `MouthLowerDownPout`.
    VrcMouthLowerDownPout = 2078,
    #[cfg(feature = "vrcft")]
    /// `MouthLowerDownOverlay`.
    VrcMouthLowerDownOverlay = 2079,
    #[cfg(feature = "vrcft")]
    /// `MouthLowerDownSuck`.
    VrcMouthLowerDownSuck = 2080,
    #[cfg(feature = "vrcft")]
    /// `MouthUpperInsideOverturn`.
    VrcMouthUpperInsideOverturn = 2081,
    #[cfg(feature = "vrcft")]
    /// `MouthLowerInsideOverturn`.
    VrcMouthLowerInsideOverturn = 2082,
    #[cfg(feature = "vrcft")]
    /// `SmileLeftUpperOverturn`.
    VrcSmileLeftUpperOverturn = 2083,
    #[cfg(feature = "vrcft")]
    /// `SmileLeftLowerOverturn`.
    VrcSmileLeftLowerOverturn = 2084,
    #[cfg(feature = "vrcft")]
    /// `SmileLeftOverturn`.
    VrcSmileLeftOverturn = 2085,
    #[cfg(feature = "vrcft")]
    /// `SmileLeftApe`.
    VrcSmileLeftApe = 2086,
    #[cfg(feature = "vrcft")]
    /// `SmileLeftOverlay`.
    VrcSmileLeftOverlay = 2087,
    #[cfg(feature = "vrcft")]
    /// `SmileLeftPout`.
    VrcSmileLeftPout = 2088,
    #[cfg(feature = "vrcft")]
    /// `SmileRightUpperOverturn`.
    VrcSmileRightUpperOverturn = 2089,
    #[cfg(feature = "vrcft")]
    /// `SmileRightLowerOverturn`.
    VrcSmileRightLowerOverturn = 2090,
    #[cfg(feature = "vrcft")]
    /// `SmileRightOverturn`.
    VrcSmileRightOverturn = 2091,
    #[cfg(feature = "vrcft")]
    /// `SmileRightApe`.
    VrcSmileRightApe = 2092,
    #[cfg(feature = "vrcft")]
    /// `SmileRightOverlay`.
    VrcSmileRightOverlay = 2093,
    #[cfg(feature = "vrcft")]
    /// `SmileRightPout`.
    VrcSmileRightPout = 2094,
    #[cfg(feature = "vrcft")]
    /// `SmileUpperOverturn`.
    VrcSmileUpperOverturn = 2095,
    #[cfg(feature = "vrcft")]
    /// `SmileLowerOverturn`.
    VrcSmileLowerOverturn = 2096,
    #[cfg(feature = "vrcft")]
    /// `SmileOverturn`.
    VrcSmileOverturn = 2097,
    #[cfg(feature = "vrcft")]
    /// `SmileApe`.
    VrcSmileApe = 2098,
    #[cfg(feature = "vrcft")]
    /// `SmileOverlay`.
    VrcSmileOverlay = 2099,
    #[cfg(feature = "vrcft")]
    /// `SmilePout`.
    VrcSmilePout = 2100,
    #[cfg(feature = "vrcft")]
    /// `PuffLeftUpperOverturn`.
    VrcPuffLeftUpperOverturn = 2101,
    #[cfg(feature = "vrcft")]
    /// `PuffLeftLowerOverturn`.
    VrcPuffLeftLowerOverturn = 2102,
    #[cfg(feature = "vrcft")]
    /// `PuffLeftOverturn`.
    VrcPuffLeftOverturn = 2103,
    #[cfg(feature = "vrcft")]
    /// `PuffRightUpperOverturn`.
    VrcPuffRightUpperOverturn = 2104,
    #[cfg(feature = "vrcft")]
    /// `PuffRightLowerOverturn`.
    VrcPuffRightLowerOverturn = 2105,
    #[cfg(feature = "vrcft")]
    /// `PuffRightOverturn`.
    VrcPuffRightOverturn = 2106,
    #[cfg(feature = "vrcft")]
    /// `PuffUpperOverturn`.
    VrcPuffUpperOverturn = 2107,
    #[cfg(feature = "vrcft")]
    /// `PuffLowerOverturn`.
    VrcPuffLowerOverturn = 2108,
    #[cfg(feature = "vrcft")]
    /// `PuffOverturn`.
    VrcPuffOverturn = 2109,
    #[cfg(feature = "vrcft")]
    /// `EyesX`.
    VrcEyesX = 2110,
    #[cfg(feature = "vrcft")]
    /// `EyesY`.
    VrcEyesY = 2111,
    #[cfg(feature = "vrcft")]
    /// `EyeWiden`.
    VrcEyeWiden = 2112,
    #[cfg(feature = "vrcft")]
    /// `EyesSqueeze`.
    VrcEyesSqueeze = 2113,
    #[cfg(feature = "vrcft")]
    /// `CombinedEyeLid`.
    VrcCombinedEyeLid = 2114,
    #[cfg(feature = "vrcft")]
    /// `LeftEyeLidExpanded`.
    VrcLeftEyeLidExpanded = 2115,
    #[cfg(feature = "vrcft")]
    /// `RightEyeLidExpanded`.
    VrcRightEyeLidExpanded = 2116,
    #[cfg(feature = "vrcft")]
    /// `EyeLidExpanded`.
    VrcEyeLidExpanded = 2117,
    #[cfg(feature = "vrcft")]
    /// `LeftEyeLidExpandedSqueeze`.
    VrcLeftEyeLidExpandedSqueeze = 2118,
    #[cfg(feature = "vrcft")]
    /// `RightEyeLidExpandedSqueeze`.
    VrcRightEyeLidExpandedSqueeze = 2119,
    #[cfg(feature = "vrcft")]
    /// `EyeLidExpandedSqueeze`.
    VrcEyeLidExpandedSqueeze = 2120,
    #[cfg(feature = "vrcft")]
    /// `BrowsInnerUp`.
    VrcBrowsInnerUp = 2121,
    #[cfg(feature = "vrcft")]
    /// `BrowsOuterUp`.
    VrcBrowsOuterUp = 2122,
    #[cfg(feature = "vrcft")]
    /// `BrowDownLeft`.
    VrcBrowDownLeft = 2123,
    #[cfg(feature = "vrcft")]
    /// `BrowDownRight`.
    VrcBrowDownRight = 2124,
    #[cfg(feature = "vrcft")]
    /// `BrowsDown`.
    VrcBrowsDown = 2125,
    #[cfg(feature = "vrcft")]
    /// `EyesSquint`.
    VrcEyesSquint = 2126,
    #[cfg(feature = "vrcft")]
    /// `CheeksSquint`.
    VrcCheeksSquint = 2127,
    #[cfg(feature = "vrcft")]
    /// `MouthDimple`.
    VrcMouthDimple = 2128,
    #[cfg(feature = "vrcft")]
    /// `MouthPress`.
    VrcMouthPress = 2129,
    #[cfg(feature = "vrcft")]
    /// `MouthStretch`.
    VrcMouthStretch = 2130,
    #[cfg(feature = "vrcft")]
    /// `MouthTightener`.
    VrcMouthTightener = 2131,
    #[cfg(feature = "vrcft")]
    /// `NoseSneer`.
    VrcNoseSneer = 2132,
    #[cfg(feature = "vrcft")]
    /// `EyesPupilDiameter`.
    VrcEyesPupilDiameter = 2133,
    #[cfg(feature = "vrcft")]
    /// `LeftEyeX`.
    VrcLeftEyeX = 2134,
    #[cfg(feature = "vrcft")]
    /// `LeftEyeY`.
    VrcLeftEyeY = 2135,
    #[cfg(feature = "vrcft")]
    /// `RightEyeX`.
    VrcRightEyeX = 2136,
    #[cfg(feature = "vrcft")]
    /// `RightEyeY`.
    VrcRightEyeY = 2137,
    #[cfg(feature = "vrcft")]
    /// `LeftEyeWiden`.
    VrcLeftEyeWiden = 2138,
    #[cfg(feature = "vrcft")]
    /// `RightEyeWiden`.
    VrcRightEyeWiden = 2139,
    #[cfg(feature = "vrcft")]
    /// `LeftEyeSqueeze`.
    VrcLeftEyeSqueeze = 2140,
    #[cfg(feature = "vrcft")]
    /// `RightEyeSqueeze`.
    VrcRightEyeSqueeze = 2141,
    #[cfg(feature = "vrcft")]
    /// `LeftEyeLid`.
    VrcLeftEyeLid = 2142,
    #[cfg(feature = "vrcft")]
    /// `RightEyeLid`.
    VrcRightEyeLid = 2143,
    #[cfg(feature = "vrcft")]
    /// `CombinedEyeLidExpanded`.
    VrcCombinedEyeLidExpanded = 2144,
    #[cfg(feature = "vrcft")]
    /// `CombinedEyeLidExpandedSqueeze`.
    VrcCombinedEyeLidExpandedSqueeze = 2145,
    #[cfg(feature = "vrcft")]
    /// `LeftEyeWidenToggle`.
    VrcLeftEyeWidenToggle = 2146,
    #[cfg(feature = "vrcft")]
    /// `RightEyeWidenToggle`.
    VrcRightEyeWidenToggle = 2147,
    #[cfg(feature = "vrcft")]
    /// `EyesWidenToggle`.
    VrcEyesWidenToggle = 2148,
    #[cfg(feature = "vrcft")]
    /// `LeftEyeSqueezeToggle`.
    VrcLeftEyeSqueezeToggle = 2149,
    #[cfg(feature = "vrcft")]
    /// `RightEyeSqueezeToggle`.
    VrcRightEyeSqueezeToggle = 2150,
    #[cfg(feature = "vrcft")]
    /// `EyesSqueezeToggle`.
    VrcEyesSqueezeToggle = 2151,
    #[cfg(feature = "vrcft")]
    /// `JawRight`.
    VrcJawRight = 2152,
    #[cfg(feature = "vrcft")]
    /// `JawLeft`.
    VrcJawLeft = 2153,
    #[cfg(feature = "vrcft")]
    /// `JawForward`.
    VrcJawForward = 2154,
    #[cfg(feature = "vrcft")]
    /// `MouthUpperRight`.
    VrcMouthUpperRight = 2155,
    #[cfg(feature = "vrcft")]
    /// `MouthUpperLeft`.
    VrcMouthUpperLeft = 2156,
    #[cfg(feature = "vrcft")]
    /// `MouthLowerRight`.
    VrcMouthLowerRight = 2157,
    #[cfg(feature = "vrcft")]
    /// `MouthLowerLeft`.
    VrcMouthLowerLeft = 2158,
    #[cfg(feature = "vrcft")]
    /// `CheekPuffRight`.
    VrcCheekPuffRight = 2159,
    #[cfg(feature = "vrcft")]
    /// `CheekPuffLeft`.
    VrcCheekPuffLeft = 2160,
    #[cfg(feature = "vrcft")]
    /// `TongueUp`.
    VrcTongueUp = 2161,
    #[cfg(feature = "vrcft")]
    /// `TongueDown`.
    VrcTongueDown = 2162,
    #[cfg(feature = "vrcft")]
    /// `TongueLeft`.
    VrcTongueLeft = 2163,
    #[cfg(feature = "vrcft")]
    /// `TongueRight`.
    VrcTongueRight = 2164,
    #[cfg(feature = "vrcft")]
    /// `TongueRoll`.
    VrcTongueRoll = 2165,
    #[cfg(feature = "vrcft")]
    /// `BrowInnerUpLeft`.
    VrcBrowInnerUpLeft = 2166,
    #[cfg(feature = "vrcft")]
    /// `BrowInnerUpRight`.
    VrcBrowInnerUpRight = 2167,
    #[cfg(feature = "vrcft")]
    /// `BrowOuterUpLeft`.
    VrcBrowOuterUpLeft = 2168,
    #[cfg(feature = "vrcft")]
    /// `BrowOuterUpRight`.
    VrcBrowOuterUpRight = 2169,
    #[cfg(feature = "vrcft")]
    /// `EyeSquintLeft`.
    VrcEyeSquintLeft = 2170,
    #[cfg(feature = "vrcft")]
    /// `EyeSquintRight`.
    VrcEyeSquintRight = 2171,
    #[cfg(feature = "vrcft")]
    /// `CheekSquintLeft`.
    VrcCheekSquintLeft = 2172,
    #[cfg(feature = "vrcft")]
    /// `CheekSquintRight`.
    VrcCheekSquintRight = 2173,
    #[cfg(feature = "vrcft")]
    /// `MouthDimpleLeft`.
    VrcMouthDimpleLeft = 2174,
    #[cfg(feature = "vrcft")]
    /// `MouthDimpleRight`.
    VrcMouthDimpleRight = 2175,
    #[cfg(feature = "vrcft")]
    /// `MouthPressLeft`.
    VrcMouthPressLeft = 2176,
    #[cfg(feature = "vrcft")]
    /// `MouthPressRight`.
    VrcMouthPressRight = 2177,
    #[cfg(feature = "vrcft")]
    /// `MouthStretchLeft`.
    VrcMouthStretchLeft = 2178,
    #[cfg(feature = "vrcft")]
    /// `MouthStretchRight`.
    VrcMouthStretchRight = 2179,
    #[cfg(feature = "vrcft")]
    /// `MouthTightenerLeft`.
    VrcMouthTightenerLeft = 2180,
    #[cfg(feature = "vrcft")]
    /// `MouthTightenerRight`.
    VrcMouthTightenerRight = 2181,
    #[cfg(feature = "vrcft")]
    /// `NoseSneerLeft`.
    VrcNoseSneerLeft = 2182,
    #[cfg(feature = "vrcft")]
    /// `NoseSneerRight`.
    VrcNoseSneerRight = 2183,
    #[cfg(feature = "vrcft")]
    /// `MouthRaiserLower`.
    VrcMouthRaiserLower = 2184,
    #[cfg(feature = "vrcft")]
    /// `MouthRaiserUpper`.
    VrcMouthRaiserUpper = 2185,
    #[cfg(feature = "vrcft")]
    /// `EyesDilation`.
    VrcEyesDilation = 2186,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/EyeLookOutRight`.
    VrcNativeFaceEyeLookOutRight = 2400,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/EyeLookInRight`.
    VrcNativeFaceEyeLookInRight = 2401,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/EyeLookUpRight`.
    VrcNativeFaceEyeLookUpRight = 2402,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/EyeLookDownRight`.
    VrcNativeFaceEyeLookDownRight = 2403,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/EyeLookOutLeft`.
    VrcNativeFaceEyeLookOutLeft = 2404,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/EyeLookInLeft`.
    VrcNativeFaceEyeLookInLeft = 2405,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/EyeLookUpLeft`.
    VrcNativeFaceEyeLookUpLeft = 2406,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/EyeLookDownLeft`.
    VrcNativeFaceEyeLookDownLeft = 2407,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/EyeClosedRight`.
    VrcNativeFaceEyeClosedRight = 2408,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/EyeClosedLeft`.
    VrcNativeFaceEyeClosedLeft = 2409,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/EyeDilationRight`.
    VrcNativeFaceEyeDilationRight = 2410,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/EyeDilationLeft`.
    VrcNativeFaceEyeDilationLeft = 2411,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/EyeConstrictRight`.
    VrcNativeFaceEyeConstrictRight = 2412,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/EyeConstrictLeft`.
    VrcNativeFaceEyeConstrictLeft = 2413,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/EyeSquintRight`.
    VrcNativeFaceEyeSquintRight = 2414,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/EyeSquintLeft`.
    VrcNativeFaceEyeSquintLeft = 2415,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/EyeWideRight`.
    VrcNativeFaceEyeWideRight = 2416,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/EyeWideLeft`.
    VrcNativeFaceEyeWideLeft = 2417,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/BrowPinchRight`.
    VrcNativeFaceBrowPinchRight = 2418,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/BrowPinchLeft`.
    VrcNativeFaceBrowPinchLeft = 2419,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/BrowLowererRight`.
    VrcNativeFaceBrowLowererRight = 2420,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/BrowLowererLeft`.
    VrcNativeFaceBrowLowererLeft = 2421,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/BrowInnerUpRight`.
    VrcNativeFaceBrowInnerUpRight = 2422,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/BrowInnerUpLeft`.
    VrcNativeFaceBrowInnerUpLeft = 2423,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/BrowOuterUpRight`.
    VrcNativeFaceBrowOuterUpRight = 2424,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/BrowOuterUpLeft`.
    VrcNativeFaceBrowOuterUpLeft = 2425,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/NasalDilationRight`.
    VrcNativeFaceNasalDilationRight = 2426,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/NasalDilationLeft`.
    VrcNativeFaceNasalDilationLeft = 2427,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/NasalConstrictRight`.
    VrcNativeFaceNasalConstrictRight = 2428,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/NasalConstrictLeft`.
    VrcNativeFaceNasalConstrictLeft = 2429,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/CheekSquintRight`.
    VrcNativeFaceCheekSquintRight = 2430,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/CheekSquintLeft`.
    VrcNativeFaceCheekSquintLeft = 2431,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/CheekPuffRight`.
    VrcNativeFaceCheekPuffRight = 2432,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/CheekPuffLeft`.
    VrcNativeFaceCheekPuffLeft = 2433,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/CheekSuckRight`.
    VrcNativeFaceCheekSuckRight = 2434,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/CheekSuckLeft`.
    VrcNativeFaceCheekSuckLeft = 2435,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/JawOpen`.
    VrcNativeFaceJawOpen = 2436,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/JawRight`.
    VrcNativeFaceJawRight = 2437,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/JawLeft`.
    VrcNativeFaceJawLeft = 2438,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/JawForward`.
    VrcNativeFaceJawForward = 2439,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/JawBackward`.
    VrcNativeFaceJawBackward = 2440,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/JawClench`.
    VrcNativeFaceJawClench = 2441,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/JawMandibleRaise`.
    VrcNativeFaceJawMandibleRaise = 2442,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/MouthClosed`.
    VrcNativeFaceMouthClosed = 2443,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/LipSuckUpperRight`.
    VrcNativeFaceLipSuckUpperRight = 2444,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/LipSuckUpperLeft`.
    VrcNativeFaceLipSuckUpperLeft = 2445,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/LipSuckLowerRight`.
    VrcNativeFaceLipSuckLowerRight = 2446,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/LipSuckLowerLeft`.
    VrcNativeFaceLipSuckLowerLeft = 2447,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/LipSuckCornerRight`.
    VrcNativeFaceLipSuckCornerRight = 2448,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/LipSuckCornerLeft`.
    VrcNativeFaceLipSuckCornerLeft = 2449,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/LipFunnelUpperRight`.
    VrcNativeFaceLipFunnelUpperRight = 2450,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/LipFunnelUpperLeft`.
    VrcNativeFaceLipFunnelUpperLeft = 2451,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/LipFunnelLowerRight`.
    VrcNativeFaceLipFunnelLowerRight = 2452,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/LipFunnelLowerLeft`.
    VrcNativeFaceLipFunnelLowerLeft = 2453,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/LipPuckerUpperRight`.
    VrcNativeFaceLipPuckerUpperRight = 2454,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/LipPuckerUpperLeft`.
    VrcNativeFaceLipPuckerUpperLeft = 2455,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/LipPuckerLowerRight`.
    VrcNativeFaceLipPuckerLowerRight = 2456,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/LipPuckerLowerLeft`.
    VrcNativeFaceLipPuckerLowerLeft = 2457,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/MouthUpperUpRight`.
    VrcNativeFaceMouthUpperUpRight = 2458,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/MouthUpperUpLeft`.
    VrcNativeFaceMouthUpperUpLeft = 2459,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/MouthUpperDeepenRight`.
    VrcNativeFaceMouthUpperDeepenRight = 2460,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/MouthUpperDeepenLeft`.
    VrcNativeFaceMouthUpperDeepenLeft = 2461,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/NoseSneerRight`.
    VrcNativeFaceNoseSneerRight = 2462,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/NoseSneerLeft`.
    VrcNativeFaceNoseSneerLeft = 2463,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/MouthLowerDownRight`.
    VrcNativeFaceMouthLowerDownRight = 2464,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/MouthLowerDownLeft`.
    VrcNativeFaceMouthLowerDownLeft = 2465,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/MouthUpperRight`.
    VrcNativeFaceMouthUpperRight = 2466,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/MouthUpperLeft`.
    VrcNativeFaceMouthUpperLeft = 2467,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/MouthLowerRight`.
    VrcNativeFaceMouthLowerRight = 2468,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/MouthLowerLeft`.
    VrcNativeFaceMouthLowerLeft = 2469,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/MouthCornerPullRight`.
    VrcNativeFaceMouthCornerPullRight = 2470,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/MouthCornerPullLeft`.
    VrcNativeFaceMouthCornerPullLeft = 2471,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/MouthCornerSlantRight`.
    VrcNativeFaceMouthCornerSlantRight = 2472,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/MouthCornerSlantLeft`.
    VrcNativeFaceMouthCornerSlantLeft = 2473,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/MouthFrownRight`.
    VrcNativeFaceMouthFrownRight = 2474,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/MouthFrownLeft`.
    VrcNativeFaceMouthFrownLeft = 2475,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/MouthStretchRight`.
    VrcNativeFaceMouthStretchRight = 2476,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/MouthStretchLeft`.
    VrcNativeFaceMouthStretchLeft = 2477,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/MouthDimpleRight`.
    VrcNativeFaceMouthDimpleRight = 2478,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/MouthDimpleLeft`.
    VrcNativeFaceMouthDimpleLeft = 2479,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/MouthRaiserUpper`.
    VrcNativeFaceMouthRaiserUpper = 2480,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/MouthRaiserLower`.
    VrcNativeFaceMouthRaiserLower = 2481,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/MouthPressRight`.
    VrcNativeFaceMouthPressRight = 2482,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/MouthPressLeft`.
    VrcNativeFaceMouthPressLeft = 2483,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/MouthTightenerRight`.
    VrcNativeFaceMouthTightenerRight = 2484,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/MouthTightenerLeft`.
    VrcNativeFaceMouthTightenerLeft = 2485,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/TongueOut`.
    VrcNativeFaceTongueOut = 2486,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/TongueUp`.
    VrcNativeFaceTongueUp = 2487,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/TongueDown`.
    VrcNativeFaceTongueDown = 2488,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/TongueRight`.
    VrcNativeFaceTongueRight = 2489,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/TongueLeft`.
    VrcNativeFaceTongueLeft = 2490,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/TongueRoll`.
    VrcNativeFaceTongueRoll = 2491,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/TongueBendDown`.
    VrcNativeFaceTongueBendDown = 2492,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/TongueCurlUp`.
    VrcNativeFaceTongueCurlUp = 2493,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/TongueSquish`.
    VrcNativeFaceTongueSquish = 2494,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/TongueFlat`.
    VrcNativeFaceTongueFlat = 2495,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/TongueTwistRight`.
    VrcNativeFaceTongueTwistRight = 2496,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/TongueTwistLeft`.
    VrcNativeFaceTongueTwistLeft = 2497,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/SoftPalateClose`.
    VrcNativeFaceSoftPalateClose = 2498,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/ThroatSwallow`.
    VrcNativeFaceThroatSwallow = 2499,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/NeckFlexRight`.
    VrcNativeFaceNeckFlexRight = 2500,
    #[cfg(feature = "vrcft")]
    /// `/tracking/face/v1/NeckFlexLeft`.
    VrcNativeFaceNeckFlexLeft = 2501,
    #[cfg(feature = "vrcft")]
    /// `/tracking/eye/EyesClosedAmount`.
    VrcNativeEyesClosedAmount = 2900,
    #[cfg(feature = "vrcft")]
    /// `/tracking/eye/LeftRightPitchYaw`.
    VrcNativeLeftRightPitchYaw = 2901,
    #[cfg(feature = "general")]
    /// `browDown_L`.
    IfacialmocapBrowDownLeft = 3000,
    #[cfg(feature = "general")]
    /// `browDown_R`.
    IfacialmocapBrowDownRight = 3001,
    #[cfg(feature = "general")]
    /// `browInnerUp`.
    IfacialmocapBrowInnerUp = 3002,
    #[cfg(feature = "general")]
    /// `browOuterUp_L`.
    IfacialmocapBrowOuterUpLeft = 3003,
    #[cfg(feature = "general")]
    /// `browOuterUp_R`.
    IfacialmocapBrowOuterUpRight = 3004,
    #[cfg(feature = "general")]
    /// `cheekPuff`.
    IfacialmocapCheekPuff = 3005,
    #[cfg(feature = "general")]
    /// `cheekSquint_L`.
    IfacialmocapCheekSquintLeft = 3006,
    #[cfg(feature = "general")]
    /// `cheekSquint_R`.
    IfacialmocapCheekSquintRight = 3007,
    #[cfg(feature = "general")]
    /// `eyeBlink_L`.
    IfacialmocapEyeBlinkLeft = 3008,
    #[cfg(feature = "general")]
    /// `eyeBlink_R`.
    IfacialmocapEyeBlinkRight = 3009,
    #[cfg(feature = "general")]
    /// `eyeLookDown_L`.
    IfacialmocapEyeLookDownLeft = 3010,
    #[cfg(feature = "general")]
    /// `eyeLookDown_R`.
    IfacialmocapEyeLookDownRight = 3011,
    #[cfg(feature = "general")]
    /// `eyeLookIn_L`.
    IfacialmocapEyeLookInLeft = 3012,
    #[cfg(feature = "general")]
    /// `eyeLookIn_R`.
    IfacialmocapEyeLookInRight = 3013,
    #[cfg(feature = "general")]
    /// `eyeLookOut_L`.
    IfacialmocapEyeLookOutLeft = 3014,
    #[cfg(feature = "general")]
    /// `eyeLookOut_R`.
    IfacialmocapEyeLookOutRight = 3015,
    #[cfg(feature = "general")]
    /// `eyeLookUp_L`.
    IfacialmocapEyeLookUpLeft = 3016,
    #[cfg(feature = "general")]
    /// `eyeLookUp_R`.
    IfacialmocapEyeLookUpRight = 3017,
    #[cfg(feature = "general")]
    /// `eyeSquint_L`.
    IfacialmocapEyeSquintLeft = 3018,
    #[cfg(feature = "general")]
    /// `eyeSquint_R`.
    IfacialmocapEyeSquintRight = 3019,
    #[cfg(feature = "general")]
    /// `eyeWide_L`.
    IfacialmocapEyeWideLeft = 3020,
    #[cfg(feature = "general")]
    /// `eyeWide_R`.
    IfacialmocapEyeWideRight = 3021,
    #[cfg(feature = "general")]
    /// `jawForward`.
    IfacialmocapJawForward = 3022,
    #[cfg(feature = "general")]
    /// `jawLeft`.
    IfacialmocapJawLeft = 3023,
    #[cfg(feature = "general")]
    /// `jawOpen`.
    IfacialmocapJawOpen = 3024,
    #[cfg(feature = "general")]
    /// `jawRight`.
    IfacialmocapJawRight = 3025,
    #[cfg(feature = "general")]
    /// `mouthClose`.
    IfacialmocapMouthClose = 3026,
    #[cfg(feature = "general")]
    /// `mouthDimple_L`.
    IfacialmocapMouthDimpleLeft = 3027,
    #[cfg(feature = "general")]
    /// `mouthDimple_R`.
    IfacialmocapMouthDimpleRight = 3028,
    #[cfg(feature = "general")]
    /// `mouthFrown_L`.
    IfacialmocapMouthFrownLeft = 3029,
    #[cfg(feature = "general")]
    /// `mouthFrown_R`.
    IfacialmocapMouthFrownRight = 3030,
    #[cfg(feature = "general")]
    /// `mouthFunnel`.
    IfacialmocapMouthFunnel = 3031,
    #[cfg(feature = "general")]
    /// `mouthLeft`.
    IfacialmocapMouthLeft = 3032,
    #[cfg(feature = "general")]
    /// `mouthLowerDown_L`.
    IfacialmocapMouthLowerDownLeft = 3033,
    #[cfg(feature = "general")]
    /// `mouthLowerDown_R`.
    IfacialmocapMouthLowerDownRight = 3034,
    #[cfg(feature = "general")]
    /// `mouthPress_L`.
    IfacialmocapMouthPressLeft = 3035,
    #[cfg(feature = "general")]
    /// `mouthPress_R`.
    IfacialmocapMouthPressRight = 3036,
    #[cfg(feature = "general")]
    /// `mouthPucker`.
    IfacialmocapMouthPucker = 3037,
    #[cfg(feature = "general")]
    /// `mouthRight`.
    IfacialmocapMouthRight = 3038,
    #[cfg(feature = "general")]
    /// `mouthRollLower`.
    IfacialmocapMouthRollLower = 3039,
    #[cfg(feature = "general")]
    /// `mouthRollUpper`.
    IfacialmocapMouthRollUpper = 3040,
    #[cfg(feature = "general")]
    /// `mouthShrugLower`.
    IfacialmocapMouthShrugLower = 3041,
    #[cfg(feature = "general")]
    /// `mouthShrugUpper`.
    IfacialmocapMouthShrugUpper = 3042,
    #[cfg(feature = "general")]
    /// `mouthSmile_L`.
    IfacialmocapMouthSmileLeft = 3043,
    #[cfg(feature = "general")]
    /// `mouthSmile_R`.
    IfacialmocapMouthSmileRight = 3044,
    #[cfg(feature = "general")]
    /// `mouthStretch_L`.
    IfacialmocapMouthStretchLeft = 3045,
    #[cfg(feature = "general")]
    /// `mouthStretch_R`.
    IfacialmocapMouthStretchRight = 3046,
    #[cfg(feature = "general")]
    /// `mouthUpperUp_L`.
    IfacialmocapMouthUpperUpLeft = 3047,
    #[cfg(feature = "general")]
    /// `mouthUpperUp_R`.
    IfacialmocapMouthUpperUpRight = 3048,
    #[cfg(feature = "general")]
    /// `noseSneer_L`.
    IfacialmocapNoseSneerLeft = 3049,
    #[cfg(feature = "general")]
    /// `noseSneer_R`.
    IfacialmocapNoseSneerRight = 3050,
    #[cfg(feature = "general")]
    /// `tongueOut`.
    IfacialmocapTongueOut = 3051,
    #[cfg(feature = "general")]
    /// `headrotation`.
    IfacialmocapHeadRotation = 3052,
    #[cfg(feature = "general")]
    /// `headPositionX`.
    IfacialmocapHeadPositionX = 3053,
    #[cfg(feature = "general")]
    /// `headPositionY`.
    IfacialmocapHeadPositionY = 3054,
    #[cfg(feature = "general")]
    /// `headPositionZ`.
    IfacialmocapHeadPositionZ = 3055,
    #[cfg(feature = "general")]
    /// `rightEye`.
    IfacialmocapRightEyeRotation = 3056,
    #[cfg(feature = "general")]
    /// `leftEye`.
    IfacialmocapLeftEyeRotation = 3057,
    #[cfg(feature = "general")]
    /// `browDownLeft`.
    MeowfaceBrowDownLeft = 4000,
    #[cfg(feature = "general")]
    /// `browDownRight`.
    MeowfaceBrowDownRight = 4001,
    #[cfg(feature = "general")]
    /// `browInnerUp`.
    MeowfaceBrowInnerUp = 4002,
    #[cfg(feature = "general")]
    /// `browInnerUpLeft`.
    MeowfaceBrowInnerUpLeft = 4003,
    #[cfg(feature = "general")]
    /// `browInnerUpRight`.
    MeowfaceBrowInnerUpRight = 4004,
    #[cfg(feature = "general")]
    /// `browOuterUpLeft`.
    MeowfaceBrowOuterUpLeft = 4005,
    #[cfg(feature = "general")]
    /// `browOuterUpRight`.
    MeowfaceBrowOuterUpRight = 4006,
    #[cfg(feature = "general")]
    /// `cheekPuff`.
    MeowfaceCheekPuff = 4007,
    #[cfg(feature = "general")]
    /// `eyeBlinkLeft`.
    MeowfaceEyeBlinkLeft = 4008,
    #[cfg(feature = "general")]
    /// `eyeBlinkRight`.
    MeowfaceEyeBlinkRight = 4009,
    #[cfg(feature = "general")]
    /// `eyeLookDownLeft`.
    MeowfaceEyeLookDownLeft = 4010,
    #[cfg(feature = "general")]
    /// `eyeLookDownRight`.
    MeowfaceEyeLookDownRight = 4011,
    #[cfg(feature = "general")]
    /// `eyeLookInLeft`.
    MeowfaceEyeLookInLeft = 4012,
    #[cfg(feature = "general")]
    /// `eyeLookInRight`.
    MeowfaceEyeLookInRight = 4013,
    #[cfg(feature = "general")]
    /// `eyeLookOutLeft`.
    MeowfaceEyeLookOutLeft = 4014,
    #[cfg(feature = "general")]
    /// `eyeLookOutRight`.
    MeowfaceEyeLookOutRight = 4015,
    #[cfg(feature = "general")]
    /// `eyeLookUpLeft`.
    MeowfaceEyeLookUpLeft = 4016,
    #[cfg(feature = "general")]
    /// `eyeLookUpRight`.
    MeowfaceEyeLookUpRight = 4017,
    #[cfg(feature = "general")]
    /// `eyeSquintLeft`.
    MeowfaceEyeSquintLeft = 4018,
    #[cfg(feature = "general")]
    /// `eyeSquintRight`.
    MeowfaceEyeSquintRight = 4019,
    #[cfg(feature = "general")]
    /// `eyeWideLeft`.
    MeowfaceEyeWideLeft = 4020,
    #[cfg(feature = "general")]
    /// `eyeWideRight`.
    MeowfaceEyeWideRight = 4021,
    #[cfg(feature = "general")]
    /// `headDown`.
    MeowfaceHeadDown = 4022,
    #[cfg(feature = "general")]
    /// `headLeft`.
    MeowfaceHeadLeft = 4023,
    #[cfg(feature = "general")]
    /// `headRight`.
    MeowfaceHeadRight = 4024,
    #[cfg(feature = "general")]
    /// `headRollLeft`.
    MeowfaceHeadRollLeft = 4025,
    #[cfg(feature = "general")]
    /// `headRollRight`.
    MeowfaceHeadRollRight = 4026,
    #[cfg(feature = "general")]
    /// `headUp`.
    MeowfaceHeadUp = 4027,
    #[cfg(feature = "general")]
    /// `jawLeft`.
    MeowfaceJawLeft = 4028,
    #[cfg(feature = "general")]
    /// `jawOpen`.
    MeowfaceJawOpen = 4029,
    #[cfg(feature = "general")]
    /// `jawRight`.
    MeowfaceJawRight = 4030,
    #[cfg(feature = "general")]
    /// `mouthFrownLeft`.
    MeowfaceMouthFrownLeft = 4031,
    #[cfg(feature = "general")]
    /// `mouthFrownRight`.
    MeowfaceMouthFrownRight = 4032,
    #[cfg(feature = "general")]
    /// `mouthFunnel`.
    MeowfaceMouthFunnel = 4033,
    #[cfg(feature = "general")]
    /// `mouthLeft`.
    MeowfaceMouthLeft = 4034,
    #[cfg(feature = "general")]
    /// `mouthLowerDownLeft`.
    MeowfaceMouthLowerDownLeft = 4035,
    #[cfg(feature = "general")]
    /// `mouthLowerDownRight`.
    MeowfaceMouthLowerDownRight = 4036,
    #[cfg(feature = "general")]
    /// `mouthPucker`.
    MeowfaceMouthPucker = 4037,
    #[cfg(feature = "general")]
    /// `mouthRight`.
    MeowfaceMouthRight = 4038,
    #[cfg(feature = "general")]
    /// `mouthRollLower`.
    MeowfaceMouthRollLower = 4039,
    #[cfg(feature = "general")]
    /// `mouthRollUpper`.
    MeowfaceMouthRollUpper = 4040,
    #[cfg(feature = "general")]
    /// `mouthShrugUpper`.
    MeowfaceMouthShrugUpper = 4041,
    #[cfg(feature = "general")]
    /// `mouthSmileLeft`.
    MeowfaceMouthSmileLeft = 4042,
    #[cfg(feature = "general")]
    /// `mouthSmileRight`.
    MeowfaceMouthSmileRight = 4043,
    #[cfg(feature = "general")]
    /// `mouthUpperUpLeft`.
    MeowfaceMouthUpperUpLeft = 4044,
    #[cfg(feature = "general")]
    /// `mouthUpperUpRight`.
    MeowfaceMouthUpperUpRight = 4045,
    #[cfg(feature = "general")]
    /// `noseSneerLeft`.
    MeowfaceNoseSneerLeft = 4046,
    #[cfg(feature = "general")]
    /// `noseSneerRight`.
    MeowfaceNoseSneerRight = 4047,
    #[cfg(feature = "general")]
    /// `tongueOut`.
    MeowfaceTongueOut = 4048,
    #[cfg(feature = "general")]
    /// `PositionX`.
    MeowfacePositionX = 4049,
    #[cfg(feature = "general")]
    /// `PositionY`.
    MeowfacePositionY = 4050,
    #[cfg(feature = "general")]
    /// `PositionZ`.
    MeowfacePositionZ = 4051,
    #[cfg(feature = "general")]
    /// `Rotation`.
    MeowfaceHeadRotation = 4052,
    #[cfg(feature = "general")]
    /// `VNyanPosX`.
    MeowfaceVNyanPosX = 4053,
    #[cfg(feature = "general")]
    /// `VNyanPosY`.
    MeowfaceVNyanPosY = 4054,
    #[cfg(feature = "general")]
    /// `VNyanPosZ`.
    MeowfaceVNyanPosZ = 4055,
    #[cfg(feature = "general")]
    /// `EyeLeft`.
    MeowfaceEyeRotationLeft = 4056,
    #[cfg(feature = "general")]
    /// `EyeRight`.
    MeowfaceEyeRotationRight = 4057,
    #[cfg(feature = "general")]
    /// `EyeSquintRight`.
    FoxyfaceEyeSquintRight = 5000,
    #[cfg(feature = "general")]
    /// `EyeSquintLeft`.
    FoxyfaceEyeSquintLeft = 5001,
    #[cfg(feature = "general")]
    /// `EyeWideRight`.
    FoxyfaceEyeWideRight = 5002,
    #[cfg(feature = "general")]
    /// `EyeWideLeft`.
    FoxyfaceEyeWideLeft = 5003,
    #[cfg(feature = "general")]
    /// `BrowPinchRight`.
    FoxyfaceBrowPinchRight = 5004,
    #[cfg(feature = "general")]
    /// `BrowPinchLeft`.
    FoxyfaceBrowPinchLeft = 5005,
    #[cfg(feature = "general")]
    /// `BrowLowererRight`.
    FoxyfaceBrowLowererRight = 5006,
    #[cfg(feature = "general")]
    /// `BrowLowererLeft`.
    FoxyfaceBrowLowererLeft = 5007,
    #[cfg(feature = "general")]
    /// `BrowInnerUpRight`.
    FoxyfaceBrowInnerUpRight = 5008,
    #[cfg(feature = "general")]
    /// `BrowInnerUpLeft`.
    FoxyfaceBrowInnerUpLeft = 5009,
    #[cfg(feature = "general")]
    /// `BrowOuterUpRight`.
    FoxyfaceBrowOuterUpRight = 5010,
    #[cfg(feature = "general")]
    /// `BrowOuterUpLeft`.
    FoxyfaceBrowOuterUpLeft = 5011,
    #[cfg(feature = "general")]
    /// `NasalDilationRight`.
    FoxyfaceNasalDilationRight = 5012,
    #[cfg(feature = "general")]
    /// `NasalDilationLeft`.
    FoxyfaceNasalDilationLeft = 5013,
    #[cfg(feature = "general")]
    /// `NasalConstrictRight`.
    FoxyfaceNasalConstrictRight = 5014,
    #[cfg(feature = "general")]
    /// `NasalConstrictLeft`.
    FoxyfaceNasalConstrictLeft = 5015,
    #[cfg(feature = "general")]
    /// `CheekSquintRight`.
    FoxyfaceCheekSquintRight = 5016,
    #[cfg(feature = "general")]
    /// `CheekSquintLeft`.
    FoxyfaceCheekSquintLeft = 5017,
    #[cfg(feature = "general")]
    /// `CheekPuffRight`.
    FoxyfaceCheekPuffRight = 5018,
    #[cfg(feature = "general")]
    /// `CheekPuffLeft`.
    FoxyfaceCheekPuffLeft = 5019,
    #[cfg(feature = "general")]
    /// `CheekSuckRight`.
    FoxyfaceCheekSuckRight = 5020,
    #[cfg(feature = "general")]
    /// `CheekSuckLeft`.
    FoxyfaceCheekSuckLeft = 5021,
    #[cfg(feature = "general")]
    /// `JawOpen`.
    FoxyfaceJawOpen = 5022,
    #[cfg(feature = "general")]
    /// `JawRight`.
    FoxyfaceJawRight = 5023,
    #[cfg(feature = "general")]
    /// `JawLeft`.
    FoxyfaceJawLeft = 5024,
    #[cfg(feature = "general")]
    /// `JawForward`.
    FoxyfaceJawForward = 5025,
    #[cfg(feature = "general")]
    /// `JawBackward`.
    FoxyfaceJawBackward = 5026,
    #[cfg(feature = "general")]
    /// `JawClench`.
    FoxyfaceJawClench = 5027,
    #[cfg(feature = "general")]
    /// `JawMandibleRaise`.
    FoxyfaceJawMandibleRaise = 5028,
    #[cfg(feature = "general")]
    /// `MouthClosed`.
    FoxyfaceMouthClosed = 5029,
    #[cfg(feature = "general")]
    /// `LipSuckUpperRight`.
    FoxyfaceLipSuckUpperRight = 5030,
    #[cfg(feature = "general")]
    /// `LipSuckUpperLeft`.
    FoxyfaceLipSuckUpperLeft = 5031,
    #[cfg(feature = "general")]
    /// `LipSuckLowerRight`.
    FoxyfaceLipSuckLowerRight = 5032,
    #[cfg(feature = "general")]
    /// `LipSuckLowerLeft`.
    FoxyfaceLipSuckLowerLeft = 5033,
    #[cfg(feature = "general")]
    /// `LipSuckCornerRight`.
    FoxyfaceLipSuckCornerRight = 5034,
    #[cfg(feature = "general")]
    /// `LipSuckCornerLeft`.
    FoxyfaceLipSuckCornerLeft = 5035,
    #[cfg(feature = "general")]
    /// `LipFunnelUpperRight`.
    FoxyfaceLipFunnelUpperRight = 5036,
    #[cfg(feature = "general")]
    /// `LipFunnelUpperLeft`.
    FoxyfaceLipFunnelUpperLeft = 5037,
    #[cfg(feature = "general")]
    /// `LipFunnelLowerRight`.
    FoxyfaceLipFunnelLowerRight = 5038,
    #[cfg(feature = "general")]
    /// `LipFunnelLowerLeft`.
    FoxyfaceLipFunnelLowerLeft = 5039,
    #[cfg(feature = "general")]
    /// `LipPuckerUpperRight`.
    FoxyfaceLipPuckerUpperRight = 5040,
    #[cfg(feature = "general")]
    /// `LipPuckerUpperLeft`.
    FoxyfaceLipPuckerUpperLeft = 5041,
    #[cfg(feature = "general")]
    /// `LipPuckerLowerRight`.
    FoxyfaceLipPuckerLowerRight = 5042,
    #[cfg(feature = "general")]
    /// `LipPuckerLowerLeft`.
    FoxyfaceLipPuckerLowerLeft = 5043,
    #[cfg(feature = "general")]
    /// `MouthUpperUpRight`.
    FoxyfaceMouthUpperUpRight = 5044,
    #[cfg(feature = "general")]
    /// `MouthUpperUpLeft`.
    FoxyfaceMouthUpperUpLeft = 5045,
    #[cfg(feature = "general")]
    /// `MouthUpperDeepenRight`.
    FoxyfaceMouthUpperDeepenRight = 5046,
    #[cfg(feature = "general")]
    /// `MouthUpperDeepenLeft`.
    FoxyfaceMouthUpperDeepenLeft = 5047,
    #[cfg(feature = "general")]
    /// `NoseSneerRight`.
    FoxyfaceNoseSneerRight = 5048,
    #[cfg(feature = "general")]
    /// `NoseSneerLeft`.
    FoxyfaceNoseSneerLeft = 5049,
    #[cfg(feature = "general")]
    /// `MouthLowerDownRight`.
    FoxyfaceMouthLowerDownRight = 5050,
    #[cfg(feature = "general")]
    /// `MouthLowerDownLeft`.
    FoxyfaceMouthLowerDownLeft = 5051,
    #[cfg(feature = "general")]
    /// `MouthUpperRight`.
    FoxyfaceMouthUpperRight = 5052,
    #[cfg(feature = "general")]
    /// `MouthUpperLeft`.
    FoxyfaceMouthUpperLeft = 5053,
    #[cfg(feature = "general")]
    /// `MouthLowerRight`.
    FoxyfaceMouthLowerRight = 5054,
    #[cfg(feature = "general")]
    /// `MouthLowerLeft`.
    FoxyfaceMouthLowerLeft = 5055,
    #[cfg(feature = "general")]
    /// `MouthCornerPullRight`.
    FoxyfaceMouthCornerPullRight = 5056,
    #[cfg(feature = "general")]
    /// `MouthCornerPullLeft`.
    FoxyfaceMouthCornerPullLeft = 5057,
    #[cfg(feature = "general")]
    /// `MouthCornerSlantRight`.
    FoxyfaceMouthCornerSlantRight = 5058,
    #[cfg(feature = "general")]
    /// `MouthCornerSlantLeft`.
    FoxyfaceMouthCornerSlantLeft = 5059,
    #[cfg(feature = "general")]
    /// `MouthFrownRight`.
    FoxyfaceMouthFrownRight = 5060,
    #[cfg(feature = "general")]
    /// `MouthFrownLeft`.
    FoxyfaceMouthFrownLeft = 5061,
    #[cfg(feature = "general")]
    /// `MouthStretchRight`.
    FoxyfaceMouthStretchRight = 5062,
    #[cfg(feature = "general")]
    /// `MouthStretchLeft`.
    FoxyfaceMouthStretchLeft = 5063,
    #[cfg(feature = "general")]
    /// `MouthDimpleRight`.
    FoxyfaceMouthDimpleRight = 5064,
    #[cfg(feature = "general")]
    /// `MouthDimpleLeft`.
    FoxyfaceMouthDimpleLeft = 5065,
    #[cfg(feature = "general")]
    /// `MouthRaiserUpper`.
    FoxyfaceMouthRaiserUpper = 5066,
    #[cfg(feature = "general")]
    /// `MouthRaiserLower`.
    FoxyfaceMouthRaiserLower = 5067,
    #[cfg(feature = "general")]
    /// `MouthPressRight`.
    FoxyfaceMouthPressRight = 5068,
    #[cfg(feature = "general")]
    /// `MouthPressLeft`.
    FoxyfaceMouthPressLeft = 5069,
    #[cfg(feature = "general")]
    /// `MouthTightenerRight`.
    FoxyfaceMouthTightenerRight = 5070,
    #[cfg(feature = "general")]
    /// `MouthTightenerLeft`.
    FoxyfaceMouthTightenerLeft = 5071,
    #[cfg(feature = "general")]
    /// `TongueOut`.
    FoxyfaceTongueOut = 5072,
    #[cfg(feature = "general")]
    /// `TongueUp`.
    FoxyfaceTongueUp = 5073,
    #[cfg(feature = "general")]
    /// `TongueDown`.
    FoxyfaceTongueDown = 5074,
    #[cfg(feature = "general")]
    /// `TongueRight`.
    FoxyfaceTongueRight = 5075,
    #[cfg(feature = "general")]
    /// `TongueLeft`.
    FoxyfaceTongueLeft = 5076,
    #[cfg(feature = "general")]
    /// `TongueRoll`.
    FoxyfaceTongueRoll = 5077,
    #[cfg(feature = "general")]
    /// `TongueBendDown`.
    FoxyfaceTongueBendDown = 5078,
    #[cfg(feature = "general")]
    /// `TongueCurlUp`.
    FoxyfaceTongueCurlUp = 5079,
    #[cfg(feature = "general")]
    /// `TongueSquish`.
    FoxyfaceTongueSquish = 5080,
    #[cfg(feature = "general")]
    /// `TongueFlat`.
    FoxyfaceTongueFlat = 5081,
    #[cfg(feature = "general")]
    /// `TongueTwistRight`.
    FoxyfaceTongueTwistRight = 5082,
    #[cfg(feature = "general")]
    /// `TongueTwistLeft`.
    FoxyfaceTongueTwistLeft = 5083,
    #[cfg(feature = "general")]
    /// `SoftPalateClose`.
    FoxyfaceSoftPalateClose = 5084,
    #[cfg(feature = "general")]
    /// `ThroatSwallow`.
    FoxyfaceThroatSwallow = 5085,
    #[cfg(feature = "general")]
    /// `NeckFlexRight`.
    FoxyfaceNeckFlexRight = 5086,
    #[cfg(feature = "general")]
    /// `NeckFlexLeft`.
    FoxyfaceNeckFlexLeft = 5087,
    #[cfg(feature = "general")]
    /// `EyeXRight`.
    FoxyfaceEyeRightX = 5088,
    #[cfg(feature = "general")]
    /// `EyeYRight`.
    FoxyfaceEyeRightY = 5089,
    #[cfg(feature = "general")]
    /// `EyeOpennessRight`.
    FoxyfaceEyeRightOpenness = 5090,
    #[cfg(feature = "general")]
    /// `EyePupilDiameterMMRight`.
    FoxyfaceEyeRightPupilDiameterMm = 5091,
    #[cfg(feature = "general")]
    /// `EyeXLeft`.
    FoxyfaceEyeLeftX = 5092,
    #[cfg(feature = "general")]
    /// `EyeYLeft`.
    FoxyfaceEyeLeftY = 5093,
    #[cfg(feature = "general")]
    /// `EyeOpennessLeft`.
    FoxyfaceEyeLeftOpenness = 5094,
    #[cfg(feature = "general")]
    /// `EyePupilDiameterMMLeft`.
    FoxyfaceEyeLeftPupilDiameterMm = 5095,
    #[cfg(feature = "general")]
    /// `HeadX`.
    FoxyfaceHeadX = 5096,
    #[cfg(feature = "general")]
    /// `HeadY`.
    FoxyfaceHeadY = 5097,
    #[cfg(feature = "general")]
    /// `HeadZ`.
    FoxyfaceHeadZ = 5098,
    #[cfg(feature = "general")]
    /// `HeadPitch`.
    FoxyfaceHeadPitch = 5099,
    #[cfg(feature = "general")]
    /// `HeadYaw`.
    FoxyfaceHeadYaw = 5100,
    #[cfg(feature = "general")]
    /// `HeadRoll`.
    FoxyfaceHeadRoll = 5101,
    #[cfg(feature = "general")]
    /// `EyeBlinkLeft`.
    LivelinkEyeBlinkLeft = 6000,
    #[cfg(feature = "general")]
    /// `EyeLookDownLeft`.
    LivelinkEyeLookDownLeft = 6001,
    #[cfg(feature = "general")]
    /// `EyeLookInLeft`.
    LivelinkEyeLookInLeft = 6002,
    #[cfg(feature = "general")]
    /// `EyeLookOutLeft`.
    LivelinkEyeLookOutLeft = 6003,
    #[cfg(feature = "general")]
    /// `EyeLookUpLeft`.
    LivelinkEyeLookUpLeft = 6004,
    #[cfg(feature = "general")]
    /// `EyeSquintLeft`.
    LivelinkEyeSquintLeft = 6005,
    #[cfg(feature = "general")]
    /// `EyeWideLeft`.
    LivelinkEyeWideLeft = 6006,
    #[cfg(feature = "general")]
    /// `EyeBlinkRight`.
    LivelinkEyeBlinkRight = 6007,
    #[cfg(feature = "general")]
    /// `EyeLookDownRight`.
    LivelinkEyeLookDownRight = 6008,
    #[cfg(feature = "general")]
    /// `EyeLookInRight`.
    LivelinkEyeLookInRight = 6009,
    #[cfg(feature = "general")]
    /// `EyeLookOutRight`.
    LivelinkEyeLookOutRight = 6010,
    #[cfg(feature = "general")]
    /// `EyeLookUpRight`.
    LivelinkEyeLookUpRight = 6011,
    #[cfg(feature = "general")]
    /// `EyeSquintRight`.
    LivelinkEyeSquintRight = 6012,
    #[cfg(feature = "general")]
    /// `EyeWideRight`.
    LivelinkEyeWideRight = 6013,
    #[cfg(feature = "general")]
    /// `JawForward`.
    LivelinkJawForward = 6014,
    #[cfg(feature = "general")]
    /// `JawLeft`.
    LivelinkJawLeft = 6015,
    #[cfg(feature = "general")]
    /// `JawRight`.
    LivelinkJawRight = 6016,
    #[cfg(feature = "general")]
    /// `JawOpen`.
    LivelinkJawOpen = 6017,
    #[cfg(feature = "general")]
    /// `MouthClose`.
    LivelinkMouthClose = 6018,
    #[cfg(feature = "general")]
    /// `MouthFunnel`.
    LivelinkMouthFunnel = 6019,
    #[cfg(feature = "general")]
    /// `MouthPucker`.
    LivelinkMouthPucker = 6020,
    #[cfg(feature = "general")]
    /// `MouthLeft`.
    LivelinkMouthLeft = 6021,
    #[cfg(feature = "general")]
    /// `MouthRight`.
    LivelinkMouthRight = 6022,
    #[cfg(feature = "general")]
    /// `MouthSmileLeft`.
    LivelinkMouthSmileLeft = 6023,
    #[cfg(feature = "general")]
    /// `MouthSmileRight`.
    LivelinkMouthSmileRight = 6024,
    #[cfg(feature = "general")]
    /// `MouthFrownLeft`.
    LivelinkMouthFrownLeft = 6025,
    #[cfg(feature = "general")]
    /// `MouthFrownRight`.
    LivelinkMouthFrownRight = 6026,
    #[cfg(feature = "general")]
    /// `MouthDimpleLeft`.
    LivelinkMouthDimpleLeft = 6027,
    #[cfg(feature = "general")]
    /// `MouthDimpleRight`.
    LivelinkMouthDimpleRight = 6028,
    #[cfg(feature = "general")]
    /// `MouthStretchLeft`.
    LivelinkMouthStretchLeft = 6029,
    #[cfg(feature = "general")]
    /// `MouthStretchRight`.
    LivelinkMouthStretchRight = 6030,
    #[cfg(feature = "general")]
    /// `MouthRollLower`.
    LivelinkMouthRollLower = 6031,
    #[cfg(feature = "general")]
    /// `MouthRollUpper`.
    LivelinkMouthRollUpper = 6032,
    #[cfg(feature = "general")]
    /// `MouthShrugLower`.
    LivelinkMouthShrugLower = 6033,
    #[cfg(feature = "general")]
    /// `MouthShrugUpper`.
    LivelinkMouthShrugUpper = 6034,
    #[cfg(feature = "general")]
    /// `MouthPressLeft`.
    LivelinkMouthPressLeft = 6035,
    #[cfg(feature = "general")]
    /// `MouthPressRight`.
    LivelinkMouthPressRight = 6036,
    #[cfg(feature = "general")]
    /// `MouthLowerDownLeft`.
    LivelinkMouthLowerDownLeft = 6037,
    #[cfg(feature = "general")]
    /// `MouthLowerDownRight`.
    LivelinkMouthLowerDownRight = 6038,
    #[cfg(feature = "general")]
    /// `MouthUpperUpLeft`.
    LivelinkMouthUpperUpLeft = 6039,
    #[cfg(feature = "general")]
    /// `MouthUpperUpRight`.
    LivelinkMouthUpperUpRight = 6040,
    #[cfg(feature = "general")]
    /// `BrowDownLeft`.
    LivelinkBrowDownLeft = 6041,
    #[cfg(feature = "general")]
    /// `BrowDownRight`.
    LivelinkBrowDownRight = 6042,
    #[cfg(feature = "general")]
    /// `BrowInnerUp`.
    LivelinkBrowInnerUp = 6043,
    #[cfg(feature = "general")]
    /// `BrowOuterUpLeft`.
    LivelinkBrowOuterUpLeft = 6044,
    #[cfg(feature = "general")]
    /// `BrowOuterUpRight`.
    LivelinkBrowOuterUpRight = 6045,
    #[cfg(feature = "general")]
    /// `CheekPuff`.
    LivelinkCheekPuff = 6046,
    #[cfg(feature = "general")]
    /// `CheekSquintLeft`.
    LivelinkCheekSquintLeft = 6047,
    #[cfg(feature = "general")]
    /// `CheekSquintRight`.
    LivelinkCheekSquintRight = 6048,
    #[cfg(feature = "general")]
    /// `NoseSneerLeft`.
    LivelinkNoseSneerLeft = 6049,
    #[cfg(feature = "general")]
    /// `NoseSneerRight`.
    LivelinkNoseSneerRight = 6050,
    #[cfg(feature = "general")]
    /// `TongueOut`.
    LivelinkTongueOut = 6051,
    #[cfg(feature = "general")]
    /// `HeadYaw`.
    LivelinkHeadYaw = 6052,
    #[cfg(feature = "general")]
    /// `HeadPitch`.
    LivelinkHeadPitch = 6053,
    #[cfg(feature = "general")]
    /// `HeadRoll`.
    LivelinkHeadRoll = 6054,
    #[cfg(feature = "general")]
    /// `LeftEyeYaw`.
    LivelinkLeftEyeYaw = 6055,
    #[cfg(feature = "general")]
    /// `LeftEyePitch`.
    LivelinkLeftEyePitch = 6056,
    #[cfg(feature = "general")]
    /// `LeftEyeRoll`.
    LivelinkLeftEyeRoll = 6057,
    #[cfg(feature = "general")]
    /// `RightEyeYaw`.
    LivelinkRightEyeYaw = 6058,
    #[cfg(feature = "general")]
    /// `RightEyePitch`.
    LivelinkRightEyePitch = 6059,
    #[cfg(feature = "general")]
    /// `RightEyeRoll`.
    LivelinkRightEyeRoll = 6060,
    #[cfg(feature = "general")]
    /// `/LeftEyeX`.
    BabbleV1EyeLeftX = 7000,
    #[cfg(feature = "general")]
    /// `/LeftEyeY`.
    BabbleV1EyeLeftY = 7001,
    #[cfg(feature = "general")]
    /// `/LeftEyeLid`.
    BabbleV1EyeLeftLid = 7002,
    #[cfg(feature = "general")]
    /// `/LeftEyeWiden`.
    BabbleV1EyeLeftWiden = 7003,
    #[cfg(feature = "general")]
    /// `/LeftEyeBrow`.
    BabbleV1EyeLeftSquint = 7004,
    #[cfg(feature = "general")]
    /// `/LeftEyeLower`.
    BabbleV1EyeLeftLower = 7005,
    #[cfg(feature = "general")]
    /// `/RightEyeX`.
    BabbleV1EyeRightX = 7006,
    #[cfg(feature = "general")]
    /// `/RightEyeY`.
    BabbleV1EyeRightY = 7007,
    #[cfg(feature = "general")]
    /// `/RightEyeLid`.
    BabbleV1EyeRightLid = 7008,
    #[cfg(feature = "general")]
    /// `/RightEyeWiden`.
    BabbleV1EyeRightWiden = 7009,
    #[cfg(feature = "general")]
    /// `/RightEyeBrow`.
    BabbleV1EyeRightSquint = 7010,
    #[cfg(feature = "general")]
    /// `/RightEyeLower`.
    BabbleV1EyeRightLower = 7011,
    #[cfg(feature = "general")]
    /// `/cheekPuffLeft`.
    BabbleV2CheekPuffLeft = 7100,
    #[cfg(feature = "general")]
    /// `/cheekPuffRight`.
    BabbleV2CheekPuffRight = 7101,
    #[cfg(feature = "general")]
    /// `/cheekSuckLeft`.
    BabbleV2CheekSuckLeft = 7102,
    #[cfg(feature = "general")]
    /// `/cheekSuckRight`.
    BabbleV2CheekSuckRight = 7103,
    #[cfg(feature = "general")]
    /// `/jawOpen`.
    BabbleV2JawOpen = 7104,
    #[cfg(feature = "general")]
    /// `/jawForward`.
    BabbleV2JawForward = 7105,
    #[cfg(feature = "general")]
    /// `/jawLeft`.
    BabbleV2JawLeft = 7106,
    #[cfg(feature = "general")]
    /// `/jawRight`.
    BabbleV2JawRight = 7107,
    #[cfg(feature = "general")]
    /// `/noseSneerLeft`.
    BabbleV2NoseSneerLeft = 7108,
    #[cfg(feature = "general")]
    /// `/noseSneerRight`.
    BabbleV2NoseSneerRight = 7109,
    #[cfg(feature = "general")]
    /// `/mouthFunnel`.
    BabbleV2MouthFunnel = 7110,
    #[cfg(feature = "general")]
    /// `/mouthPucker`.
    BabbleV2MouthPucker = 7111,
    #[cfg(feature = "general")]
    /// `/mouthLeft`.
    BabbleV2MouthLeft = 7112,
    #[cfg(feature = "general")]
    /// `/mouthRight`.
    BabbleV2MouthRight = 7113,
    #[cfg(feature = "general")]
    /// `/mouthRollUpper`.
    BabbleV2MouthRollUpper = 7114,
    #[cfg(feature = "general")]
    /// `/mouthRollLower`.
    BabbleV2MouthRollLower = 7115,
    #[cfg(feature = "general")]
    /// `/mouthShrugUpper`.
    BabbleV2MouthShrugUpper = 7116,
    #[cfg(feature = "general")]
    /// `/mouthShrugLower`.
    BabbleV2MouthShrugLower = 7117,
    #[cfg(feature = "general")]
    /// `/mouthClose`.
    BabbleV2MouthClose = 7118,
    #[cfg(feature = "general")]
    /// `/mouthSmileLeft`.
    BabbleV2MouthSmileLeft = 7119,
    #[cfg(feature = "general")]
    /// `/mouthSmileRight`.
    BabbleV2MouthSmileRight = 7120,
    #[cfg(feature = "general")]
    /// `/mouthFrownLeft`.
    BabbleV2MouthFrownLeft = 7121,
    #[cfg(feature = "general")]
    /// `/mouthFrownRight`.
    BabbleV2MouthFrownRight = 7122,
    #[cfg(feature = "general")]
    /// `/mouthDimpleLeft`.
    BabbleV2MouthDimpleLeft = 7123,
    #[cfg(feature = "general")]
    /// `/mouthDimpleRight`.
    BabbleV2MouthDimpleRight = 7124,
    #[cfg(feature = "general")]
    /// `/mouthUpperUpLeft`.
    BabbleV2MouthUpperUpLeft = 7125,
    #[cfg(feature = "general")]
    /// `/mouthUpperUpRight`.
    BabbleV2MouthUpperUpRight = 7126,
    #[cfg(feature = "general")]
    /// `/mouthLowerDownLeft`.
    BabbleV2MouthLowerDownLeft = 7127,
    #[cfg(feature = "general")]
    /// `/mouthLowerDownRight`.
    BabbleV2MouthLowerDownRight = 7128,
    #[cfg(feature = "general")]
    /// `/mouthPressLeft`.
    BabbleV2MouthPressLeft = 7129,
    #[cfg(feature = "general")]
    /// `/mouthPressRight`.
    BabbleV2MouthPressRight = 7130,
    #[cfg(feature = "general")]
    /// `/mouthStretchLeft`.
    BabbleV2MouthStretchLeft = 7131,
    #[cfg(feature = "general")]
    /// `/mouthStretchRight`.
    BabbleV2MouthStretchRight = 7132,
    #[cfg(feature = "general")]
    /// `/tongueOut`.
    BabbleV2TongueOut = 7133,
    #[cfg(feature = "general")]
    /// `/tongueUp`.
    BabbleV2TongueUp = 7134,
    #[cfg(feature = "general")]
    /// `/tongueDown`.
    BabbleV2TongueDown = 7135,
    #[cfg(feature = "general")]
    /// `/tongueLeft`.
    BabbleV2TongueLeft = 7136,
    #[cfg(feature = "general")]
    /// `/tongueRight`.
    BabbleV2TongueRight = 7137,
    #[cfg(feature = "general")]
    /// `/tongueRoll`.
    BabbleV2TongueRoll = 7138,
    #[cfg(feature = "general")]
    /// `/tongueBendDown`.
    BabbleV2TongueBendDown = 7139,
    #[cfg(feature = "general")]
    /// `/tongueCurlUp`.
    BabbleV2TongueCurlUp = 7140,
    #[cfg(feature = "general")]
    /// `/tongueSquish`.
    BabbleV2TongueSquish = 7141,
    #[cfg(feature = "general")]
    /// `/tongueFlat`.
    BabbleV2TongueFlat = 7142,
    #[cfg(feature = "general")]
    /// `/tongueTwistLeft`.
    BabbleV2TongueTwistLeft = 7143,
    #[cfg(feature = "general")]
    /// `/tongueTwistRight`.
    BabbleV2TongueTwistRight = 7144,
    #[cfg(feature = "general")]
    /// `/leftEyeX`.
    BabbleV2EyeLeftX = 7145,
    #[cfg(feature = "general")]
    /// `/leftEyeY`.
    BabbleV2EyeLeftY = 7146,
    #[cfg(feature = "general")]
    /// `/leftEyeLid`.
    BabbleV2EyeLeftLid = 7147,
    #[cfg(feature = "general")]
    /// `/leftEyeWiden`.
    BabbleV2EyeLeftWiden = 7148,
    #[cfg(feature = "general")]
    /// `/leftEyeSquint`.
    BabbleV2EyeLeftSquint = 7149,
    #[cfg(feature = "general")]
    /// `/leftEyeBrow`.
    BabbleV2EyeLeftBrow = 7150,
    #[cfg(feature = "general")]
    /// `/rightEyeX`.
    BabbleV2EyeRightX = 7151,
    #[cfg(feature = "general")]
    /// `/rightEyeY`.
    BabbleV2EyeRightY = 7152,
    #[cfg(feature = "general")]
    /// `/rightEyeLid`.
    BabbleV2EyeRightLid = 7153,
    #[cfg(feature = "general")]
    /// `/rightEyeWiden`.
    BabbleV2EyeRightWiden = 7154,
    #[cfg(feature = "general")]
    /// `/rightEyeSquint`.
    BabbleV2EyeRightSquint = 7155,
    #[cfg(feature = "general")]
    /// `/rightEyeBrow`.
    BabbleV2EyeRightBrow = 7156,
    #[cfg(feature = "general")]
    /// `/combinedEyeWiden`.
    BabbleV2CombinedEyeWiden = 7157,
    #[cfg(feature = "general")]
    /// `/combinedEyeSquint`.
    BabbleV2CombinedEyeSquint = 7158,
    #[cfg(feature = "general")]
    /// `/combinedEyeBrow`.
    BabbleV2CombinedEyeBrow = 7159,
}

impl Output {
    /// Ordered by number.
    #[rustfmt::skip]
    const ALL: &[Output] = &[
        #[cfg(feature = "vrcft")]
        Output::VrcV2EyeSquintRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2EyeSquintLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2EyeWideRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2EyeWideLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2BrowPinchRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2BrowPinchLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2BrowLowererRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2BrowLowererLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2BrowInnerUpRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2BrowInnerUpLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2BrowOuterUpRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2BrowOuterUpLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2NasalDilationRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2NasalDilationLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2NasalConstrictRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2NasalConstrictLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2CheekSquintRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2CheekSquintLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2CheekPuffRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2CheekPuffLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2CheekSuckRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2CheekSuckLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2JawOpen,
        #[cfg(feature = "vrcft")]
        Output::VrcV2JawRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2JawLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2JawForward,
        #[cfg(feature = "vrcft")]
        Output::VrcV2JawBackward,
        #[cfg(feature = "vrcft")]
        Output::VrcV2JawClench,
        #[cfg(feature = "vrcft")]
        Output::VrcV2JawMandibleRaise,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthClosed,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipSuckUpperRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipSuckUpperLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipSuckLowerRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipSuckLowerLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipSuckCornerRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipSuckCornerLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipFunnelUpperRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipFunnelUpperLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipFunnelLowerRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipFunnelLowerLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipPuckerUpperRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipPuckerUpperLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipPuckerLowerRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipPuckerLowerLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthUpperUpRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthUpperUpLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthUpperDeepenRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthUpperDeepenLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2NoseSneerRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2NoseSneerLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthLowerDownRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthLowerDownLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthUpperRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthUpperLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthLowerRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthLowerLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthCornerPullRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthCornerPullLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthCornerSlantRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthCornerSlantLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthFrownRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthFrownLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthStretchRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthStretchLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthDimpleRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthDimpleLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthRaiserUpper,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthRaiserLower,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthPressRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthPressLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthTightenerRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthTightenerLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2TongueOut,
        #[cfg(feature = "vrcft")]
        Output::VrcV2TongueUp,
        #[cfg(feature = "vrcft")]
        Output::VrcV2TongueDown,
        #[cfg(feature = "vrcft")]
        Output::VrcV2TongueRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2TongueLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2TongueRoll,
        #[cfg(feature = "vrcft")]
        Output::VrcV2TongueBendDown,
        #[cfg(feature = "vrcft")]
        Output::VrcV2TongueCurlUp,
        #[cfg(feature = "vrcft")]
        Output::VrcV2TongueSquish,
        #[cfg(feature = "vrcft")]
        Output::VrcV2TongueFlat,
        #[cfg(feature = "vrcft")]
        Output::VrcV2TongueTwistRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2TongueTwistLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2SoftPalateClose,
        #[cfg(feature = "vrcft")]
        Output::VrcV2ThroatSwallow,
        #[cfg(feature = "vrcft")]
        Output::VrcV2NeckFlexRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2NeckFlexLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2BrowUpLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2BrowUpRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2BrowDownLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2BrowDownRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthSmileLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthSmileRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthSadLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthSadRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2EyeX,
        #[cfg(feature = "vrcft")]
        Output::VrcV2EyeY,
        #[cfg(feature = "vrcft")]
        Output::VrcV2EyeLeftX,
        #[cfg(feature = "vrcft")]
        Output::VrcV2EyeLeftY,
        #[cfg(feature = "vrcft")]
        Output::VrcV2EyeRightX,
        #[cfg(feature = "vrcft")]
        Output::VrcV2EyeRightY,
        #[cfg(feature = "vrcft")]
        Output::VrcV2EyeOpenLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2EyeOpenRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2EyeOpen,
        #[cfg(feature = "vrcft")]
        Output::VrcV2EyeClosedLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2EyeClosedRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2EyeClosed,
        #[cfg(feature = "vrcft")]
        Output::VrcV2EyeWide,
        #[cfg(feature = "vrcft")]
        Output::VrcV2EyeLidLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2EyeLidRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2EyeLid,
        #[cfg(feature = "vrcft")]
        Output::VrcV2EyeSquint,
        #[cfg(feature = "vrcft")]
        Output::VrcV2EyesSquint,
        #[cfg(feature = "vrcft")]
        Output::VrcV2PupilDiameterLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2PupilDiameterRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2PupilDiameter,
        #[cfg(feature = "vrcft")]
        Output::VrcV2BrowUp,
        #[cfg(feature = "vrcft")]
        Output::VrcV2BrowDown,
        #[cfg(feature = "vrcft")]
        Output::VrcV2BrowInnerUp,
        #[cfg(feature = "vrcft")]
        Output::VrcV2BrowOuterUp,
        #[cfg(feature = "vrcft")]
        Output::VrcV2BrowExpressionLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2BrowExpressionRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2BrowExpression,
        #[cfg(feature = "vrcft")]
        Output::VrcV2JawX,
        #[cfg(feature = "vrcft")]
        Output::VrcV2JawZ,
        #[cfg(feature = "vrcft")]
        Output::VrcV2CheekSquint,
        #[cfg(feature = "vrcft")]
        Output::VrcV2CheekPuffSuckLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2CheekPuffSuckRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2CheekPuffSuck,
        #[cfg(feature = "vrcft")]
        Output::VrcV2CheekSuck,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipSuckUpper,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipSuckLower,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipSuck,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipFunnelUpper,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipFunnelLower,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipFunnel,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipPuckerUpper,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipPuckerLower,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipPuckerLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipPuckerRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipPucker,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipSuckFunnelUpper,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipSuckFunnelUpperLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipSuckFunnelUpperRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipSuckFunnelLower,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipSuckFunnelLowerLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2LipSuckFunnelLowerRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthUpperX,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthLowerX,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthX,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthUpperUp,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthLowerDown,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthOpen,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthStretch,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthTightener,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthPress,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthDimple,
        #[cfg(feature = "vrcft")]
        Output::VrcV2NoseSneer,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthTightenerStretch,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthTightenerStretchLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthTightenerStretchRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthCornerYLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthCornerYRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2MouthCornerY,
        #[cfg(feature = "vrcft")]
        Output::VrcV2SmileFrownLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2SmileFrownRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2SmileFrown,
        #[cfg(feature = "vrcft")]
        Output::VrcV2SmileSadLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcV2SmileSadRight,
        #[cfg(feature = "vrcft")]
        Output::VrcV2SmileSad,
        #[cfg(feature = "vrcft")]
        Output::VrcV2TongueX,
        #[cfg(feature = "vrcft")]
        Output::VrcV2TongueY,
        #[cfg(feature = "vrcft")]
        Output::VrcV2TongueArchY,
        #[cfg(feature = "vrcft")]
        Output::VrcV2TongueShape,
        #[cfg(feature = "vrcft")]
        Output::VrcV2HeadYaw,
        #[cfg(feature = "vrcft")]
        Output::VrcV2HeadPitch,
        #[cfg(feature = "vrcft")]
        Output::VrcV2HeadRoll,
        #[cfg(feature = "vrcft")]
        Output::VrcV2HeadPosX,
        #[cfg(feature = "vrcft")]
        Output::VrcV2HeadPosY,
        #[cfg(feature = "vrcft")]
        Output::VrcV2HeadPosZ,
        #[cfg(feature = "vrcft")]
        Output::VrcV2PupilDilation,
        #[cfg(feature = "vrcft")]
        Output::VrcJawOpen,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthApeShape,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthUpperOverturn,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthLowerOverturn,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthPout,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthSmileLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthSmileRight,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthSadLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthSadRight,
        #[cfg(feature = "vrcft")]
        Output::VrcCheekSuck,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthUpperUpLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthUpperUpRight,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthLowerDownLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthLowerDownRight,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthUpperInside,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthLowerInside,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthLowerOverlay,
        #[cfg(feature = "vrcft")]
        Output::VrcTongueLongStep1,
        #[cfg(feature = "vrcft")]
        Output::VrcTongueLongStep2,
        #[cfg(feature = "vrcft")]
        Output::VrcJawX,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthUpper,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthLower,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthX,
        #[cfg(feature = "vrcft")]
        Output::VrcSmileSadLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcSmileSadRight,
        #[cfg(feature = "vrcft")]
        Output::VrcSmileSad,
        #[cfg(feature = "vrcft")]
        Output::VrcTongueX,
        #[cfg(feature = "vrcft")]
        Output::VrcTongueY,
        #[cfg(feature = "vrcft")]
        Output::VrcTongueSteps,
        #[cfg(feature = "vrcft")]
        Output::VrcPuffSuckLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcPuffSuckRight,
        #[cfg(feature = "vrcft")]
        Output::VrcPuffSuck,
        #[cfg(feature = "vrcft")]
        Output::VrcJawOpenApe,
        #[cfg(feature = "vrcft")]
        Output::VrcJawOpenPuff,
        #[cfg(feature = "vrcft")]
        Output::VrcJawOpenPuffLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcJawOpenPuffRight,
        #[cfg(feature = "vrcft")]
        Output::VrcJawOpenSuck,
        #[cfg(feature = "vrcft")]
        Output::VrcJawOpenForward,
        #[cfg(feature = "vrcft")]
        Output::VrcJawOpenOverlay,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthUpperUpLeftUpperInside,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthUpperUpLeftPuffLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthUpperUpLeftApe,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthUpperUpLeftPout,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthUpperUpLeftOverlay,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthUpperUpLeftSuck,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthUpperUpRightUpperInside,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthUpperUpRightPuffRight,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthUpperUpRightApe,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthUpperUpRightPout,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthUpperUpRightOverlay,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthUpperUpRightSuck,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthUpperUpUpperInside,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthUpperUpInside,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthUpperUpPuff,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthUpperUpPuffLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthUpperUpPuffRight,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthUpperUpApe,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthUpperUpPout,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthUpperUpOverlay,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthUpperUpSuck,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthLowerDownLeftLowerInside,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthLowerDownLeftPuffLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthLowerDownLeftApe,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthLowerDownLeftPout,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthLowerDownLeftOverlay,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthLowerDownLeftSuck,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthLowerDownRightLowerInside,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthLowerDownRightPuffRight,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthLowerDownRightApe,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthLowerDownRightPout,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthLowerDownRightOverlay,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthLowerDownRightSuck,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthLowerDownLowerInside,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthLowerDownInside,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthLowerDownPuff,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthLowerDownPuffLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthLowerDownPuffRight,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthLowerDownApe,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthLowerDownPout,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthLowerDownOverlay,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthLowerDownSuck,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthUpperInsideOverturn,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthLowerInsideOverturn,
        #[cfg(feature = "vrcft")]
        Output::VrcSmileLeftUpperOverturn,
        #[cfg(feature = "vrcft")]
        Output::VrcSmileLeftLowerOverturn,
        #[cfg(feature = "vrcft")]
        Output::VrcSmileLeftOverturn,
        #[cfg(feature = "vrcft")]
        Output::VrcSmileLeftApe,
        #[cfg(feature = "vrcft")]
        Output::VrcSmileLeftOverlay,
        #[cfg(feature = "vrcft")]
        Output::VrcSmileLeftPout,
        #[cfg(feature = "vrcft")]
        Output::VrcSmileRightUpperOverturn,
        #[cfg(feature = "vrcft")]
        Output::VrcSmileRightLowerOverturn,
        #[cfg(feature = "vrcft")]
        Output::VrcSmileRightOverturn,
        #[cfg(feature = "vrcft")]
        Output::VrcSmileRightApe,
        #[cfg(feature = "vrcft")]
        Output::VrcSmileRightOverlay,
        #[cfg(feature = "vrcft")]
        Output::VrcSmileRightPout,
        #[cfg(feature = "vrcft")]
        Output::VrcSmileUpperOverturn,
        #[cfg(feature = "vrcft")]
        Output::VrcSmileLowerOverturn,
        #[cfg(feature = "vrcft")]
        Output::VrcSmileOverturn,
        #[cfg(feature = "vrcft")]
        Output::VrcSmileApe,
        #[cfg(feature = "vrcft")]
        Output::VrcSmileOverlay,
        #[cfg(feature = "vrcft")]
        Output::VrcSmilePout,
        #[cfg(feature = "vrcft")]
        Output::VrcPuffLeftUpperOverturn,
        #[cfg(feature = "vrcft")]
        Output::VrcPuffLeftLowerOverturn,
        #[cfg(feature = "vrcft")]
        Output::VrcPuffLeftOverturn,
        #[cfg(feature = "vrcft")]
        Output::VrcPuffRightUpperOverturn,
        #[cfg(feature = "vrcft")]
        Output::VrcPuffRightLowerOverturn,
        #[cfg(feature = "vrcft")]
        Output::VrcPuffRightOverturn,
        #[cfg(feature = "vrcft")]
        Output::VrcPuffUpperOverturn,
        #[cfg(feature = "vrcft")]
        Output::VrcPuffLowerOverturn,
        #[cfg(feature = "vrcft")]
        Output::VrcPuffOverturn,
        #[cfg(feature = "vrcft")]
        Output::VrcEyesX,
        #[cfg(feature = "vrcft")]
        Output::VrcEyesY,
        #[cfg(feature = "vrcft")]
        Output::VrcEyeWiden,
        #[cfg(feature = "vrcft")]
        Output::VrcEyesSqueeze,
        #[cfg(feature = "vrcft")]
        Output::VrcCombinedEyeLid,
        #[cfg(feature = "vrcft")]
        Output::VrcLeftEyeLidExpanded,
        #[cfg(feature = "vrcft")]
        Output::VrcRightEyeLidExpanded,
        #[cfg(feature = "vrcft")]
        Output::VrcEyeLidExpanded,
        #[cfg(feature = "vrcft")]
        Output::VrcLeftEyeLidExpandedSqueeze,
        #[cfg(feature = "vrcft")]
        Output::VrcRightEyeLidExpandedSqueeze,
        #[cfg(feature = "vrcft")]
        Output::VrcEyeLidExpandedSqueeze,
        #[cfg(feature = "vrcft")]
        Output::VrcBrowsInnerUp,
        #[cfg(feature = "vrcft")]
        Output::VrcBrowsOuterUp,
        #[cfg(feature = "vrcft")]
        Output::VrcBrowDownLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcBrowDownRight,
        #[cfg(feature = "vrcft")]
        Output::VrcBrowsDown,
        #[cfg(feature = "vrcft")]
        Output::VrcEyesSquint,
        #[cfg(feature = "vrcft")]
        Output::VrcCheeksSquint,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthDimple,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthPress,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthStretch,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthTightener,
        #[cfg(feature = "vrcft")]
        Output::VrcNoseSneer,
        #[cfg(feature = "vrcft")]
        Output::VrcEyesPupilDiameter,
        #[cfg(feature = "vrcft")]
        Output::VrcLeftEyeX,
        #[cfg(feature = "vrcft")]
        Output::VrcLeftEyeY,
        #[cfg(feature = "vrcft")]
        Output::VrcRightEyeX,
        #[cfg(feature = "vrcft")]
        Output::VrcRightEyeY,
        #[cfg(feature = "vrcft")]
        Output::VrcLeftEyeWiden,
        #[cfg(feature = "vrcft")]
        Output::VrcRightEyeWiden,
        #[cfg(feature = "vrcft")]
        Output::VrcLeftEyeSqueeze,
        #[cfg(feature = "vrcft")]
        Output::VrcRightEyeSqueeze,
        #[cfg(feature = "vrcft")]
        Output::VrcLeftEyeLid,
        #[cfg(feature = "vrcft")]
        Output::VrcRightEyeLid,
        #[cfg(feature = "vrcft")]
        Output::VrcCombinedEyeLidExpanded,
        #[cfg(feature = "vrcft")]
        Output::VrcCombinedEyeLidExpandedSqueeze,
        #[cfg(feature = "vrcft")]
        Output::VrcLeftEyeWidenToggle,
        #[cfg(feature = "vrcft")]
        Output::VrcRightEyeWidenToggle,
        #[cfg(feature = "vrcft")]
        Output::VrcEyesWidenToggle,
        #[cfg(feature = "vrcft")]
        Output::VrcLeftEyeSqueezeToggle,
        #[cfg(feature = "vrcft")]
        Output::VrcRightEyeSqueezeToggle,
        #[cfg(feature = "vrcft")]
        Output::VrcEyesSqueezeToggle,
        #[cfg(feature = "vrcft")]
        Output::VrcJawRight,
        #[cfg(feature = "vrcft")]
        Output::VrcJawLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcJawForward,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthUpperRight,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthUpperLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthLowerRight,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthLowerLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcCheekPuffRight,
        #[cfg(feature = "vrcft")]
        Output::VrcCheekPuffLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcTongueUp,
        #[cfg(feature = "vrcft")]
        Output::VrcTongueDown,
        #[cfg(feature = "vrcft")]
        Output::VrcTongueLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcTongueRight,
        #[cfg(feature = "vrcft")]
        Output::VrcTongueRoll,
        #[cfg(feature = "vrcft")]
        Output::VrcBrowInnerUpLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcBrowInnerUpRight,
        #[cfg(feature = "vrcft")]
        Output::VrcBrowOuterUpLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcBrowOuterUpRight,
        #[cfg(feature = "vrcft")]
        Output::VrcEyeSquintLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcEyeSquintRight,
        #[cfg(feature = "vrcft")]
        Output::VrcCheekSquintLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcCheekSquintRight,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthDimpleLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthDimpleRight,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthPressLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthPressRight,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthStretchLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthStretchRight,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthTightenerLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthTightenerRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNoseSneerLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNoseSneerRight,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthRaiserLower,
        #[cfg(feature = "vrcft")]
        Output::VrcMouthRaiserUpper,
        #[cfg(feature = "vrcft")]
        Output::VrcEyesDilation,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceEyeLookOutRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceEyeLookInRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceEyeLookUpRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceEyeLookDownRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceEyeLookOutLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceEyeLookInLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceEyeLookUpLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceEyeLookDownLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceEyeClosedRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceEyeClosedLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceEyeDilationRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceEyeDilationLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceEyeConstrictRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceEyeConstrictLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceEyeSquintRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceEyeSquintLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceEyeWideRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceEyeWideLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceBrowPinchRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceBrowPinchLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceBrowLowererRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceBrowLowererLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceBrowInnerUpRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceBrowInnerUpLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceBrowOuterUpRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceBrowOuterUpLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceNasalDilationRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceNasalDilationLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceNasalConstrictRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceNasalConstrictLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceCheekSquintRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceCheekSquintLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceCheekPuffRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceCheekPuffLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceCheekSuckRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceCheekSuckLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceJawOpen,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceJawRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceJawLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceJawForward,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceJawBackward,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceJawClench,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceJawMandibleRaise,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceMouthClosed,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceLipSuckUpperRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceLipSuckUpperLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceLipSuckLowerRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceLipSuckLowerLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceLipSuckCornerRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceLipSuckCornerLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceLipFunnelUpperRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceLipFunnelUpperLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceLipFunnelLowerRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceLipFunnelLowerLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceLipPuckerUpperRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceLipPuckerUpperLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceLipPuckerLowerRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceLipPuckerLowerLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceMouthUpperUpRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceMouthUpperUpLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceMouthUpperDeepenRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceMouthUpperDeepenLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceNoseSneerRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceNoseSneerLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceMouthLowerDownRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceMouthLowerDownLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceMouthUpperRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceMouthUpperLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceMouthLowerRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceMouthLowerLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceMouthCornerPullRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceMouthCornerPullLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceMouthCornerSlantRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceMouthCornerSlantLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceMouthFrownRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceMouthFrownLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceMouthStretchRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceMouthStretchLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceMouthDimpleRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceMouthDimpleLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceMouthRaiserUpper,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceMouthRaiserLower,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceMouthPressRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceMouthPressLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceMouthTightenerRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceMouthTightenerLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceTongueOut,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceTongueUp,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceTongueDown,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceTongueRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceTongueLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceTongueRoll,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceTongueBendDown,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceTongueCurlUp,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceTongueSquish,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceTongueFlat,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceTongueTwistRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceTongueTwistLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceSoftPalateClose,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceThroatSwallow,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceNeckFlexRight,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeFaceNeckFlexLeft,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeEyesClosedAmount,
        #[cfg(feature = "vrcft")]
        Output::VrcNativeLeftRightPitchYaw,
        #[cfg(feature = "general")]
        Output::IfacialmocapBrowDownLeft,
        #[cfg(feature = "general")]
        Output::IfacialmocapBrowDownRight,
        #[cfg(feature = "general")]
        Output::IfacialmocapBrowInnerUp,
        #[cfg(feature = "general")]
        Output::IfacialmocapBrowOuterUpLeft,
        #[cfg(feature = "general")]
        Output::IfacialmocapBrowOuterUpRight,
        #[cfg(feature = "general")]
        Output::IfacialmocapCheekPuff,
        #[cfg(feature = "general")]
        Output::IfacialmocapCheekSquintLeft,
        #[cfg(feature = "general")]
        Output::IfacialmocapCheekSquintRight,
        #[cfg(feature = "general")]
        Output::IfacialmocapEyeBlinkLeft,
        #[cfg(feature = "general")]
        Output::IfacialmocapEyeBlinkRight,
        #[cfg(feature = "general")]
        Output::IfacialmocapEyeLookDownLeft,
        #[cfg(feature = "general")]
        Output::IfacialmocapEyeLookDownRight,
        #[cfg(feature = "general")]
        Output::IfacialmocapEyeLookInLeft,
        #[cfg(feature = "general")]
        Output::IfacialmocapEyeLookInRight,
        #[cfg(feature = "general")]
        Output::IfacialmocapEyeLookOutLeft,
        #[cfg(feature = "general")]
        Output::IfacialmocapEyeLookOutRight,
        #[cfg(feature = "general")]
        Output::IfacialmocapEyeLookUpLeft,
        #[cfg(feature = "general")]
        Output::IfacialmocapEyeLookUpRight,
        #[cfg(feature = "general")]
        Output::IfacialmocapEyeSquintLeft,
        #[cfg(feature = "general")]
        Output::IfacialmocapEyeSquintRight,
        #[cfg(feature = "general")]
        Output::IfacialmocapEyeWideLeft,
        #[cfg(feature = "general")]
        Output::IfacialmocapEyeWideRight,
        #[cfg(feature = "general")]
        Output::IfacialmocapJawForward,
        #[cfg(feature = "general")]
        Output::IfacialmocapJawLeft,
        #[cfg(feature = "general")]
        Output::IfacialmocapJawOpen,
        #[cfg(feature = "general")]
        Output::IfacialmocapJawRight,
        #[cfg(feature = "general")]
        Output::IfacialmocapMouthClose,
        #[cfg(feature = "general")]
        Output::IfacialmocapMouthDimpleLeft,
        #[cfg(feature = "general")]
        Output::IfacialmocapMouthDimpleRight,
        #[cfg(feature = "general")]
        Output::IfacialmocapMouthFrownLeft,
        #[cfg(feature = "general")]
        Output::IfacialmocapMouthFrownRight,
        #[cfg(feature = "general")]
        Output::IfacialmocapMouthFunnel,
        #[cfg(feature = "general")]
        Output::IfacialmocapMouthLeft,
        #[cfg(feature = "general")]
        Output::IfacialmocapMouthLowerDownLeft,
        #[cfg(feature = "general")]
        Output::IfacialmocapMouthLowerDownRight,
        #[cfg(feature = "general")]
        Output::IfacialmocapMouthPressLeft,
        #[cfg(feature = "general")]
        Output::IfacialmocapMouthPressRight,
        #[cfg(feature = "general")]
        Output::IfacialmocapMouthPucker,
        #[cfg(feature = "general")]
        Output::IfacialmocapMouthRight,
        #[cfg(feature = "general")]
        Output::IfacialmocapMouthRollLower,
        #[cfg(feature = "general")]
        Output::IfacialmocapMouthRollUpper,
        #[cfg(feature = "general")]
        Output::IfacialmocapMouthShrugLower,
        #[cfg(feature = "general")]
        Output::IfacialmocapMouthShrugUpper,
        #[cfg(feature = "general")]
        Output::IfacialmocapMouthSmileLeft,
        #[cfg(feature = "general")]
        Output::IfacialmocapMouthSmileRight,
        #[cfg(feature = "general")]
        Output::IfacialmocapMouthStretchLeft,
        #[cfg(feature = "general")]
        Output::IfacialmocapMouthStretchRight,
        #[cfg(feature = "general")]
        Output::IfacialmocapMouthUpperUpLeft,
        #[cfg(feature = "general")]
        Output::IfacialmocapMouthUpperUpRight,
        #[cfg(feature = "general")]
        Output::IfacialmocapNoseSneerLeft,
        #[cfg(feature = "general")]
        Output::IfacialmocapNoseSneerRight,
        #[cfg(feature = "general")]
        Output::IfacialmocapTongueOut,
        #[cfg(feature = "general")]
        Output::IfacialmocapHeadRotation,
        #[cfg(feature = "general")]
        Output::IfacialmocapHeadPositionX,
        #[cfg(feature = "general")]
        Output::IfacialmocapHeadPositionY,
        #[cfg(feature = "general")]
        Output::IfacialmocapHeadPositionZ,
        #[cfg(feature = "general")]
        Output::IfacialmocapRightEyeRotation,
        #[cfg(feature = "general")]
        Output::IfacialmocapLeftEyeRotation,
        #[cfg(feature = "general")]
        Output::MeowfaceBrowDownLeft,
        #[cfg(feature = "general")]
        Output::MeowfaceBrowDownRight,
        #[cfg(feature = "general")]
        Output::MeowfaceBrowInnerUp,
        #[cfg(feature = "general")]
        Output::MeowfaceBrowInnerUpLeft,
        #[cfg(feature = "general")]
        Output::MeowfaceBrowInnerUpRight,
        #[cfg(feature = "general")]
        Output::MeowfaceBrowOuterUpLeft,
        #[cfg(feature = "general")]
        Output::MeowfaceBrowOuterUpRight,
        #[cfg(feature = "general")]
        Output::MeowfaceCheekPuff,
        #[cfg(feature = "general")]
        Output::MeowfaceEyeBlinkLeft,
        #[cfg(feature = "general")]
        Output::MeowfaceEyeBlinkRight,
        #[cfg(feature = "general")]
        Output::MeowfaceEyeLookDownLeft,
        #[cfg(feature = "general")]
        Output::MeowfaceEyeLookDownRight,
        #[cfg(feature = "general")]
        Output::MeowfaceEyeLookInLeft,
        #[cfg(feature = "general")]
        Output::MeowfaceEyeLookInRight,
        #[cfg(feature = "general")]
        Output::MeowfaceEyeLookOutLeft,
        #[cfg(feature = "general")]
        Output::MeowfaceEyeLookOutRight,
        #[cfg(feature = "general")]
        Output::MeowfaceEyeLookUpLeft,
        #[cfg(feature = "general")]
        Output::MeowfaceEyeLookUpRight,
        #[cfg(feature = "general")]
        Output::MeowfaceEyeSquintLeft,
        #[cfg(feature = "general")]
        Output::MeowfaceEyeSquintRight,
        #[cfg(feature = "general")]
        Output::MeowfaceEyeWideLeft,
        #[cfg(feature = "general")]
        Output::MeowfaceEyeWideRight,
        #[cfg(feature = "general")]
        Output::MeowfaceHeadDown,
        #[cfg(feature = "general")]
        Output::MeowfaceHeadLeft,
        #[cfg(feature = "general")]
        Output::MeowfaceHeadRight,
        #[cfg(feature = "general")]
        Output::MeowfaceHeadRollLeft,
        #[cfg(feature = "general")]
        Output::MeowfaceHeadRollRight,
        #[cfg(feature = "general")]
        Output::MeowfaceHeadUp,
        #[cfg(feature = "general")]
        Output::MeowfaceJawLeft,
        #[cfg(feature = "general")]
        Output::MeowfaceJawOpen,
        #[cfg(feature = "general")]
        Output::MeowfaceJawRight,
        #[cfg(feature = "general")]
        Output::MeowfaceMouthFrownLeft,
        #[cfg(feature = "general")]
        Output::MeowfaceMouthFrownRight,
        #[cfg(feature = "general")]
        Output::MeowfaceMouthFunnel,
        #[cfg(feature = "general")]
        Output::MeowfaceMouthLeft,
        #[cfg(feature = "general")]
        Output::MeowfaceMouthLowerDownLeft,
        #[cfg(feature = "general")]
        Output::MeowfaceMouthLowerDownRight,
        #[cfg(feature = "general")]
        Output::MeowfaceMouthPucker,
        #[cfg(feature = "general")]
        Output::MeowfaceMouthRight,
        #[cfg(feature = "general")]
        Output::MeowfaceMouthRollLower,
        #[cfg(feature = "general")]
        Output::MeowfaceMouthRollUpper,
        #[cfg(feature = "general")]
        Output::MeowfaceMouthShrugUpper,
        #[cfg(feature = "general")]
        Output::MeowfaceMouthSmileLeft,
        #[cfg(feature = "general")]
        Output::MeowfaceMouthSmileRight,
        #[cfg(feature = "general")]
        Output::MeowfaceMouthUpperUpLeft,
        #[cfg(feature = "general")]
        Output::MeowfaceMouthUpperUpRight,
        #[cfg(feature = "general")]
        Output::MeowfaceNoseSneerLeft,
        #[cfg(feature = "general")]
        Output::MeowfaceNoseSneerRight,
        #[cfg(feature = "general")]
        Output::MeowfaceTongueOut,
        #[cfg(feature = "general")]
        Output::MeowfacePositionX,
        #[cfg(feature = "general")]
        Output::MeowfacePositionY,
        #[cfg(feature = "general")]
        Output::MeowfacePositionZ,
        #[cfg(feature = "general")]
        Output::MeowfaceHeadRotation,
        #[cfg(feature = "general")]
        Output::MeowfaceVNyanPosX,
        #[cfg(feature = "general")]
        Output::MeowfaceVNyanPosY,
        #[cfg(feature = "general")]
        Output::MeowfaceVNyanPosZ,
        #[cfg(feature = "general")]
        Output::MeowfaceEyeRotationLeft,
        #[cfg(feature = "general")]
        Output::MeowfaceEyeRotationRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceEyeSquintRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceEyeSquintLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceEyeWideRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceEyeWideLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceBrowPinchRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceBrowPinchLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceBrowLowererRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceBrowLowererLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceBrowInnerUpRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceBrowInnerUpLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceBrowOuterUpRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceBrowOuterUpLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceNasalDilationRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceNasalDilationLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceNasalConstrictRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceNasalConstrictLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceCheekSquintRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceCheekSquintLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceCheekPuffRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceCheekPuffLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceCheekSuckRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceCheekSuckLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceJawOpen,
        #[cfg(feature = "general")]
        Output::FoxyfaceJawRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceJawLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceJawForward,
        #[cfg(feature = "general")]
        Output::FoxyfaceJawBackward,
        #[cfg(feature = "general")]
        Output::FoxyfaceJawClench,
        #[cfg(feature = "general")]
        Output::FoxyfaceJawMandibleRaise,
        #[cfg(feature = "general")]
        Output::FoxyfaceMouthClosed,
        #[cfg(feature = "general")]
        Output::FoxyfaceLipSuckUpperRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceLipSuckUpperLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceLipSuckLowerRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceLipSuckLowerLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceLipSuckCornerRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceLipSuckCornerLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceLipFunnelUpperRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceLipFunnelUpperLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceLipFunnelLowerRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceLipFunnelLowerLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceLipPuckerUpperRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceLipPuckerUpperLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceLipPuckerLowerRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceLipPuckerLowerLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceMouthUpperUpRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceMouthUpperUpLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceMouthUpperDeepenRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceMouthUpperDeepenLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceNoseSneerRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceNoseSneerLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceMouthLowerDownRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceMouthLowerDownLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceMouthUpperRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceMouthUpperLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceMouthLowerRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceMouthLowerLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceMouthCornerPullRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceMouthCornerPullLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceMouthCornerSlantRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceMouthCornerSlantLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceMouthFrownRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceMouthFrownLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceMouthStretchRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceMouthStretchLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceMouthDimpleRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceMouthDimpleLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceMouthRaiserUpper,
        #[cfg(feature = "general")]
        Output::FoxyfaceMouthRaiserLower,
        #[cfg(feature = "general")]
        Output::FoxyfaceMouthPressRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceMouthPressLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceMouthTightenerRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceMouthTightenerLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceTongueOut,
        #[cfg(feature = "general")]
        Output::FoxyfaceTongueUp,
        #[cfg(feature = "general")]
        Output::FoxyfaceTongueDown,
        #[cfg(feature = "general")]
        Output::FoxyfaceTongueRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceTongueLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceTongueRoll,
        #[cfg(feature = "general")]
        Output::FoxyfaceTongueBendDown,
        #[cfg(feature = "general")]
        Output::FoxyfaceTongueCurlUp,
        #[cfg(feature = "general")]
        Output::FoxyfaceTongueSquish,
        #[cfg(feature = "general")]
        Output::FoxyfaceTongueFlat,
        #[cfg(feature = "general")]
        Output::FoxyfaceTongueTwistRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceTongueTwistLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceSoftPalateClose,
        #[cfg(feature = "general")]
        Output::FoxyfaceThroatSwallow,
        #[cfg(feature = "general")]
        Output::FoxyfaceNeckFlexRight,
        #[cfg(feature = "general")]
        Output::FoxyfaceNeckFlexLeft,
        #[cfg(feature = "general")]
        Output::FoxyfaceEyeRightX,
        #[cfg(feature = "general")]
        Output::FoxyfaceEyeRightY,
        #[cfg(feature = "general")]
        Output::FoxyfaceEyeRightOpenness,
        #[cfg(feature = "general")]
        Output::FoxyfaceEyeRightPupilDiameterMm,
        #[cfg(feature = "general")]
        Output::FoxyfaceEyeLeftX,
        #[cfg(feature = "general")]
        Output::FoxyfaceEyeLeftY,
        #[cfg(feature = "general")]
        Output::FoxyfaceEyeLeftOpenness,
        #[cfg(feature = "general")]
        Output::FoxyfaceEyeLeftPupilDiameterMm,
        #[cfg(feature = "general")]
        Output::FoxyfaceHeadX,
        #[cfg(feature = "general")]
        Output::FoxyfaceHeadY,
        #[cfg(feature = "general")]
        Output::FoxyfaceHeadZ,
        #[cfg(feature = "general")]
        Output::FoxyfaceHeadPitch,
        #[cfg(feature = "general")]
        Output::FoxyfaceHeadYaw,
        #[cfg(feature = "general")]
        Output::FoxyfaceHeadRoll,
        #[cfg(feature = "general")]
        Output::LivelinkEyeBlinkLeft,
        #[cfg(feature = "general")]
        Output::LivelinkEyeLookDownLeft,
        #[cfg(feature = "general")]
        Output::LivelinkEyeLookInLeft,
        #[cfg(feature = "general")]
        Output::LivelinkEyeLookOutLeft,
        #[cfg(feature = "general")]
        Output::LivelinkEyeLookUpLeft,
        #[cfg(feature = "general")]
        Output::LivelinkEyeSquintLeft,
        #[cfg(feature = "general")]
        Output::LivelinkEyeWideLeft,
        #[cfg(feature = "general")]
        Output::LivelinkEyeBlinkRight,
        #[cfg(feature = "general")]
        Output::LivelinkEyeLookDownRight,
        #[cfg(feature = "general")]
        Output::LivelinkEyeLookInRight,
        #[cfg(feature = "general")]
        Output::LivelinkEyeLookOutRight,
        #[cfg(feature = "general")]
        Output::LivelinkEyeLookUpRight,
        #[cfg(feature = "general")]
        Output::LivelinkEyeSquintRight,
        #[cfg(feature = "general")]
        Output::LivelinkEyeWideRight,
        #[cfg(feature = "general")]
        Output::LivelinkJawForward,
        #[cfg(feature = "general")]
        Output::LivelinkJawLeft,
        #[cfg(feature = "general")]
        Output::LivelinkJawRight,
        #[cfg(feature = "general")]
        Output::LivelinkJawOpen,
        #[cfg(feature = "general")]
        Output::LivelinkMouthClose,
        #[cfg(feature = "general")]
        Output::LivelinkMouthFunnel,
        #[cfg(feature = "general")]
        Output::LivelinkMouthPucker,
        #[cfg(feature = "general")]
        Output::LivelinkMouthLeft,
        #[cfg(feature = "general")]
        Output::LivelinkMouthRight,
        #[cfg(feature = "general")]
        Output::LivelinkMouthSmileLeft,
        #[cfg(feature = "general")]
        Output::LivelinkMouthSmileRight,
        #[cfg(feature = "general")]
        Output::LivelinkMouthFrownLeft,
        #[cfg(feature = "general")]
        Output::LivelinkMouthFrownRight,
        #[cfg(feature = "general")]
        Output::LivelinkMouthDimpleLeft,
        #[cfg(feature = "general")]
        Output::LivelinkMouthDimpleRight,
        #[cfg(feature = "general")]
        Output::LivelinkMouthStretchLeft,
        #[cfg(feature = "general")]
        Output::LivelinkMouthStretchRight,
        #[cfg(feature = "general")]
        Output::LivelinkMouthRollLower,
        #[cfg(feature = "general")]
        Output::LivelinkMouthRollUpper,
        #[cfg(feature = "general")]
        Output::LivelinkMouthShrugLower,
        #[cfg(feature = "general")]
        Output::LivelinkMouthShrugUpper,
        #[cfg(feature = "general")]
        Output::LivelinkMouthPressLeft,
        #[cfg(feature = "general")]
        Output::LivelinkMouthPressRight,
        #[cfg(feature = "general")]
        Output::LivelinkMouthLowerDownLeft,
        #[cfg(feature = "general")]
        Output::LivelinkMouthLowerDownRight,
        #[cfg(feature = "general")]
        Output::LivelinkMouthUpperUpLeft,
        #[cfg(feature = "general")]
        Output::LivelinkMouthUpperUpRight,
        #[cfg(feature = "general")]
        Output::LivelinkBrowDownLeft,
        #[cfg(feature = "general")]
        Output::LivelinkBrowDownRight,
        #[cfg(feature = "general")]
        Output::LivelinkBrowInnerUp,
        #[cfg(feature = "general")]
        Output::LivelinkBrowOuterUpLeft,
        #[cfg(feature = "general")]
        Output::LivelinkBrowOuterUpRight,
        #[cfg(feature = "general")]
        Output::LivelinkCheekPuff,
        #[cfg(feature = "general")]
        Output::LivelinkCheekSquintLeft,
        #[cfg(feature = "general")]
        Output::LivelinkCheekSquintRight,
        #[cfg(feature = "general")]
        Output::LivelinkNoseSneerLeft,
        #[cfg(feature = "general")]
        Output::LivelinkNoseSneerRight,
        #[cfg(feature = "general")]
        Output::LivelinkTongueOut,
        #[cfg(feature = "general")]
        Output::LivelinkHeadYaw,
        #[cfg(feature = "general")]
        Output::LivelinkHeadPitch,
        #[cfg(feature = "general")]
        Output::LivelinkHeadRoll,
        #[cfg(feature = "general")]
        Output::LivelinkLeftEyeYaw,
        #[cfg(feature = "general")]
        Output::LivelinkLeftEyePitch,
        #[cfg(feature = "general")]
        Output::LivelinkLeftEyeRoll,
        #[cfg(feature = "general")]
        Output::LivelinkRightEyeYaw,
        #[cfg(feature = "general")]
        Output::LivelinkRightEyePitch,
        #[cfg(feature = "general")]
        Output::LivelinkRightEyeRoll,
        #[cfg(feature = "general")]
        Output::BabbleV1EyeLeftX,
        #[cfg(feature = "general")]
        Output::BabbleV1EyeLeftY,
        #[cfg(feature = "general")]
        Output::BabbleV1EyeLeftLid,
        #[cfg(feature = "general")]
        Output::BabbleV1EyeLeftWiden,
        #[cfg(feature = "general")]
        Output::BabbleV1EyeLeftSquint,
        #[cfg(feature = "general")]
        Output::BabbleV1EyeLeftLower,
        #[cfg(feature = "general")]
        Output::BabbleV1EyeRightX,
        #[cfg(feature = "general")]
        Output::BabbleV1EyeRightY,
        #[cfg(feature = "general")]
        Output::BabbleV1EyeRightLid,
        #[cfg(feature = "general")]
        Output::BabbleV1EyeRightWiden,
        #[cfg(feature = "general")]
        Output::BabbleV1EyeRightSquint,
        #[cfg(feature = "general")]
        Output::BabbleV1EyeRightLower,
        #[cfg(feature = "general")]
        Output::BabbleV2CheekPuffLeft,
        #[cfg(feature = "general")]
        Output::BabbleV2CheekPuffRight,
        #[cfg(feature = "general")]
        Output::BabbleV2CheekSuckLeft,
        #[cfg(feature = "general")]
        Output::BabbleV2CheekSuckRight,
        #[cfg(feature = "general")]
        Output::BabbleV2JawOpen,
        #[cfg(feature = "general")]
        Output::BabbleV2JawForward,
        #[cfg(feature = "general")]
        Output::BabbleV2JawLeft,
        #[cfg(feature = "general")]
        Output::BabbleV2JawRight,
        #[cfg(feature = "general")]
        Output::BabbleV2NoseSneerLeft,
        #[cfg(feature = "general")]
        Output::BabbleV2NoseSneerRight,
        #[cfg(feature = "general")]
        Output::BabbleV2MouthFunnel,
        #[cfg(feature = "general")]
        Output::BabbleV2MouthPucker,
        #[cfg(feature = "general")]
        Output::BabbleV2MouthLeft,
        #[cfg(feature = "general")]
        Output::BabbleV2MouthRight,
        #[cfg(feature = "general")]
        Output::BabbleV2MouthRollUpper,
        #[cfg(feature = "general")]
        Output::BabbleV2MouthRollLower,
        #[cfg(feature = "general")]
        Output::BabbleV2MouthShrugUpper,
        #[cfg(feature = "general")]
        Output::BabbleV2MouthShrugLower,
        #[cfg(feature = "general")]
        Output::BabbleV2MouthClose,
        #[cfg(feature = "general")]
        Output::BabbleV2MouthSmileLeft,
        #[cfg(feature = "general")]
        Output::BabbleV2MouthSmileRight,
        #[cfg(feature = "general")]
        Output::BabbleV2MouthFrownLeft,
        #[cfg(feature = "general")]
        Output::BabbleV2MouthFrownRight,
        #[cfg(feature = "general")]
        Output::BabbleV2MouthDimpleLeft,
        #[cfg(feature = "general")]
        Output::BabbleV2MouthDimpleRight,
        #[cfg(feature = "general")]
        Output::BabbleV2MouthUpperUpLeft,
        #[cfg(feature = "general")]
        Output::BabbleV2MouthUpperUpRight,
        #[cfg(feature = "general")]
        Output::BabbleV2MouthLowerDownLeft,
        #[cfg(feature = "general")]
        Output::BabbleV2MouthLowerDownRight,
        #[cfg(feature = "general")]
        Output::BabbleV2MouthPressLeft,
        #[cfg(feature = "general")]
        Output::BabbleV2MouthPressRight,
        #[cfg(feature = "general")]
        Output::BabbleV2MouthStretchLeft,
        #[cfg(feature = "general")]
        Output::BabbleV2MouthStretchRight,
        #[cfg(feature = "general")]
        Output::BabbleV2TongueOut,
        #[cfg(feature = "general")]
        Output::BabbleV2TongueUp,
        #[cfg(feature = "general")]
        Output::BabbleV2TongueDown,
        #[cfg(feature = "general")]
        Output::BabbleV2TongueLeft,
        #[cfg(feature = "general")]
        Output::BabbleV2TongueRight,
        #[cfg(feature = "general")]
        Output::BabbleV2TongueRoll,
        #[cfg(feature = "general")]
        Output::BabbleV2TongueBendDown,
        #[cfg(feature = "general")]
        Output::BabbleV2TongueCurlUp,
        #[cfg(feature = "general")]
        Output::BabbleV2TongueSquish,
        #[cfg(feature = "general")]
        Output::BabbleV2TongueFlat,
        #[cfg(feature = "general")]
        Output::BabbleV2TongueTwistLeft,
        #[cfg(feature = "general")]
        Output::BabbleV2TongueTwistRight,
        #[cfg(feature = "general")]
        Output::BabbleV2EyeLeftX,
        #[cfg(feature = "general")]
        Output::BabbleV2EyeLeftY,
        #[cfg(feature = "general")]
        Output::BabbleV2EyeLeftLid,
        #[cfg(feature = "general")]
        Output::BabbleV2EyeLeftWiden,
        #[cfg(feature = "general")]
        Output::BabbleV2EyeLeftSquint,
        #[cfg(feature = "general")]
        Output::BabbleV2EyeLeftBrow,
        #[cfg(feature = "general")]
        Output::BabbleV2EyeRightX,
        #[cfg(feature = "general")]
        Output::BabbleV2EyeRightY,
        #[cfg(feature = "general")]
        Output::BabbleV2EyeRightLid,
        #[cfg(feature = "general")]
        Output::BabbleV2EyeRightWiden,
        #[cfg(feature = "general")]
        Output::BabbleV2EyeRightSquint,
        #[cfg(feature = "general")]
        Output::BabbleV2EyeRightBrow,
        #[cfg(feature = "general")]
        Output::BabbleV2CombinedEyeWiden,
        #[cfg(feature = "general")]
        Output::BabbleV2CombinedEyeSquint,
        #[cfg(feature = "general")]
        Output::BabbleV2CombinedEyeBrow,
    ];

    /// BoltFFI does not generate the conversion from a number.
    pub(crate) fn from_number(number: i32) -> Option<Self> {
        let index = Self::ALL.binary_search_by_key(&number, |v| *v as i32).ok()?;
        Self::ALL.get(index).copied()
    }
}
