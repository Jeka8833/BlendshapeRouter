# The input: parameters

One enum `Parameter` with 106 values. The numbers are fixed for ever.

## Shapes, 0 to 1

`unified_expressions()` returns these 88 in this order. It is the order of `UnifiedExpressions` in VRCFaceTracking, so its array can be given as it is.

```text
EyeSquintRight, EyeSquintLeft, EyeWideRight, EyeWideLeft, BrowPinchRight, BrowPinchLeft, BrowLowererRight, BrowLowererLeft,
BrowInnerUpRight, BrowInnerUpLeft, BrowOuterUpRight, BrowOuterUpLeft, NasalDilationRight, NasalDilationLeft, NasalConstrictRight, NasalConstrictLeft,
CheekSquintRight, CheekSquintLeft, CheekPuffRight, CheekPuffLeft, CheekSuckRight, CheekSuckLeft,
JawOpen, JawRight, JawLeft, JawForward, JawBackward, JawClench, JawMandibleRaise, MouthClosed,
LipSuckUpperRight, LipSuckUpperLeft, LipSuckLowerRight, LipSuckLowerLeft, LipSuckCornerRight, LipSuckCornerLeft,
LipFunnelUpperRight, LipFunnelUpperLeft, LipFunnelLowerRight, LipFunnelLowerLeft, LipPuckerUpperRight, LipPuckerUpperLeft, LipPuckerLowerRight, LipPuckerLowerLeft,
MouthUpperUpRight, MouthUpperUpLeft, MouthUpperDeepenRight, MouthUpperDeepenLeft, NoseSneerRight, NoseSneerLeft, MouthLowerDownRight, MouthLowerDownLeft,
MouthUpperRight, MouthUpperLeft, MouthLowerRight, MouthLowerLeft, MouthCornerPullRight, MouthCornerPullLeft, MouthCornerSlantRight, MouthCornerSlantLeft,
MouthFrownRight, MouthFrownLeft, MouthStretchRight, MouthStretchLeft, MouthDimpleRight, MouthDimpleLeft, MouthRaiserUpper, MouthRaiserLower,
MouthPressRight, MouthPressLeft, MouthTightenerRight, MouthTightenerLeft,
TongueOut, TongueUp, TongueDown, TongueRight, TongueLeft, TongueRoll, TongueBendDown, TongueCurlUp, TongueSquish, TongueFlat, TongueTwistRight, TongueTwistLeft,
SoftPalateClose, ThroatSwallow, NeckFlexRight, NeckFlexLeft
```

`Right` and `Left` are the person's own sides. `JawRight` moves the jaw to the own right.

## The other parameters

| Parameter | Places | Meaning |
|---|---|---|
| `EyeClosedRight`, `EyeClosedLeft` | 1 | 0 = open, 1 = closed. `EyeWide*` is separate and opens the eye more than usual |
| `EyeRotationRight`, `EyeRotationLeft` | 4 | The look, a quaternion. The usual way to give a gaze: `gaze_to_quaternion(x, y)` with x to the own right, y up, both -1 to 1, where 1 is 30 degrees |
| `EyeLookUp*`, `EyeLookDown*`, `EyeLookIn*`, `EyeLookOut*` | 1 | The look as eight shapes, 0 to 1. Only for trackers without a rotation. `In` is towards the nose |
| `PupilDiameterRight`, `PupilDiameterLeft` | 1 | **Centimetres**, 0 to 1. 4 mm is 0.4. 0 = no data, it does not go through the chain |
| `HeadRotation` | 4 | Quaternion |
| `HeadPositionX`, `HeadPositionY`, `HeadPositionZ` | 1 | -1 to 1. X to the own right, Y up, Z forward. Protocols with metres get 1 as 0.5 m |

An eye rotation gives `EyeLook*`, and without a rotation `EyeLook*` give the rotation. So give only one of them. VRChat, Live Link Face and the others get what they need from both.

**Axes of the rotations**: X to the own right, Y up, Z forward (out of the face). For a rotation around one axis by the angle `a` the quaternion is `sin(a/2)` on this axis and `w = cos(a/2)`:

| Positive angle around | The person |
|---|---|
| X | looks down |
| Y | turns to the own right |
| Z | tilts the head to the own left shoulder |

A quaternion does not have to be normalized, but four zeros are not a rotation: `submit` gives `InvalidArgument` and nothing of the frame is applied. If a tracker sends zeros for "no data", call
`clear([...])` and leave the rotation out: give it its own source, then the other parameters go on.

## From other systems

**VRCFaceTracking**: the 88 shapes as they are; `EyeClosed = 1 - Openness`; `PupilDiameter = PupilDiameter_MM / 10`.

**ARKit, MediaPipe, iPhone apps** (52 shapes). Give the value of the ARKit shape to every parameter in the row. The library then calculates exactly the same value for Live Link Face and iFacialMocap.

| ARKit | Parameters |
|---|---|
| `eyeBlinkLeft`, `eyeSquintLeft`, `eyeWideLeft` | `EyeClosedLeft`, `EyeSquintLeft`, `EyeWideLeft` |
| `eyeLookUpLeft`, `eyeLookDownLeft`, `eyeLookInLeft`, `eyeLookOutLeft` | the same names |
| `browDownLeft` | `BrowLowererLeft`, `BrowPinchLeft` |
| `browInnerUp` | `BrowInnerUpLeft`, `BrowInnerUpRight` |
| `browOuterUpLeft` | `BrowOuterUpLeft` |
| `cheekPuff` | `CheekPuffLeft`, `CheekPuffRight` |
| `cheekSquintLeft`, `noseSneerLeft` | the same names |
| `jawOpen`, `jawForward`, `jawLeft`, `jawRight` | the same names |
| `mouthClose` | `MouthClosed` |
| `mouthFunnel` | all four `LipFunnel*` |
| `mouthPucker` | all four `LipPucker*` |
| `mouthLeft` | `MouthUpperLeft`, `MouthLowerLeft` |
| `mouthRight` | `MouthUpperRight`, `MouthLowerRight` |
| `mouthSmileLeft` | `MouthCornerPullLeft` |
| `mouthFrownLeft`, `mouthDimpleLeft`, `mouthStretchLeft`, `mouthPressLeft` | the same names |
| `mouthRollUpper` | `LipSuckUpperLeft`, `LipSuckUpperRight` |
| `mouthRollLower` | `LipSuckLowerLeft`, `LipSuckLowerRight` |
| `mouthShrugUpper`, `mouthShrugLower` | `MouthRaiserUpper`, `MouthRaiserLower` |
| `mouthUpperUpLeft`, `mouthLowerDownLeft` | the same names |
| `tongueOut` | `TongueOut` |

The same for `Right`. Check the side with one closed eye: some trackers call the sides as in a mirror. `agents/python.md` has this table as code.
