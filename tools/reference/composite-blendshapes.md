# Composite blendshapes: corrected formulas

The formulas of the avatar parameters, written independently of `crates/blendshape-router-vrcft/formulas/vrchat.toml`. `tools/reference/formulas.py`
reads this file and calculates the right values for the tests, so keep the form of the headings and tables.

Every avatar parameter computed here stays inside `[-1, 1]`, the range a VRChat OSC float parameter accepts.

## Rules

1. **Expression shapes are used as they are.** A tracking module always sets them in `[0, 1]`, so do not clamp them.
2. **Eye and head values are not expression shapes.** Clamp them once to the range in "Inputs", before the formulas.
3. **The limits written in the formulas are required.** A formula without one cannot leave its range. `min(1, ...)` around a sum must stay on
   the sum: do not move it to the outside of the formula.
4. The right-hand side contains **inputs only**, never another composite. In a Formula cell `JawOpen` or `MouthUpperUpLeft`
   is always the input, even where a legacy parameter has the same name.

## Notation

- Names are avatar parameter names. `v2/...` and the names without a prefix (legacy) are separate sets: the same word can have a different formula in each.
- `Left` / `Right` are the tracked person's own sides.
- `max`, `min` and `pow(base, exponent)` are the usual functions; `select(c, a, b)` is `a` if `c` is true, otherwise `b`.
- **Range** is the exact output range for inputs in the ranges below.

## Inputs

| Input | Range | Clamp | Meaning |
|---|---|---|---|
| expression shapes (list below) | `[0, 1]` | no, guaranteed | weight |
| `EyeClosedLeft`, `EyeClosedRight` | `[0, 1]` | yes | 0 = open, 1 = closed |
| `GazeLeftX`, `GazeLeftY`, `GazeRightX`, `GazeRightY` | `[-1, 1]` | yes | +x = right, +y = up |
| `PupilDiameterLeft`, `PupilDiameterRight` | `[0, 1]` | yes | pupil diameter in centimetres, 0 = no data |
| `HeadYaw`, `HeadPitch`, `HeadRoll` | `[-1, 1]` | yes | rotation, 1 = 90 degrees; + = right, down, tilt to the left |
| `HeadPosX`, `HeadPosY`, `HeadPosZ` | `[-1, 1]` | yes | offset from the starting point, 1 = 0.5 m |

Expression shapes (88). Each is also a parameter of its own, `v2/<name>`, equal to the input:

```
EyeSquintRight, EyeSquintLeft, EyeWideRight, EyeWideLeft, BrowPinchRight, BrowPinchLeft, BrowLowererRight,
BrowLowererLeft, BrowInnerUpRight, BrowInnerUpLeft, BrowOuterUpRight, BrowOuterUpLeft, NasalDilationRight,
NasalDilationLeft, NasalConstrictRight, NasalConstrictLeft, CheekSquintRight, CheekSquintLeft, CheekPuffRight,
CheekPuffLeft, CheekSuckRight, CheekSuckLeft, JawOpen, JawRight, JawLeft, JawForward, JawBackward, JawClench,
JawMandibleRaise, MouthClosed, LipSuckUpperRight, LipSuckUpperLeft, LipSuckLowerRight, LipSuckLowerLeft,
LipSuckCornerRight, LipSuckCornerLeft, LipFunnelUpperRight, LipFunnelUpperLeft, LipFunnelLowerRight,
LipFunnelLowerLeft, LipPuckerUpperRight, LipPuckerUpperLeft, LipPuckerLowerRight, LipPuckerLowerLeft,
MouthUpperUpRight, MouthUpperUpLeft, MouthUpperDeepenRight, MouthUpperDeepenLeft, NoseSneerRight,
NoseSneerLeft, MouthLowerDownRight, MouthLowerDownLeft, MouthUpperRight, MouthUpperLeft, MouthLowerRight,
MouthLowerLeft, MouthCornerPullRight, MouthCornerPullLeft, MouthCornerSlantRight, MouthCornerSlantLeft,
MouthFrownRight, MouthFrownLeft, MouthStretchRight, MouthStretchLeft, MouthDimpleRight, MouthDimpleLeft,
MouthRaiserUpper, MouthRaiserLower, MouthPressRight, MouthPressLeft, MouthTightenerRight, MouthTightenerLeft,
TongueOut, TongueUp, TongueDown, TongueRight, TongueLeft, TongueRoll, TongueBendDown, TongueCurlUp,
TongueSquish, TongueFlat, TongueTwistRight, TongueTwistLeft, SoftPalateClose, ThroatSwallow, NeckFlexRight,
NeckFlexLeft
```

## v2 parameters

### Simplified shapes

| Parameter | Formula | Range |
|---|---|---|
| `v2/BrowUpLeft` | `0.6 * BrowOuterUpLeft + 0.4 * BrowInnerUpLeft` | [0, 1] |
| `v2/BrowUpRight` | `0.6 * BrowOuterUpRight + 0.4 * BrowInnerUpRight` | [0, 1] |
| `v2/BrowDownLeft` | `(3 * BrowLowererLeft + BrowPinchLeft) / 4` | [0, 1] |
| `v2/BrowDownRight` | `(3 * BrowLowererRight + BrowPinchRight) / 4` | [0, 1] |
| `v2/MouthSmileLeft` | `MouthCornerPullLeft` | [0, 1] |
| `v2/MouthSmileRight` | `MouthCornerPullRight` | [0, 1] |
| `v2/MouthSadLeft` | `MouthFrownLeft` | [0, 1] |
| `v2/MouthSadRight` | `MouthFrownRight` | [0, 1] |

### Eyes

| Parameter | Formula | Range |
|---|---|---|
| `v2/EyeX` | `(GazeLeftX + GazeRightX) / 2` | [-1, 1] |
| `v2/EyeY` | `(GazeLeftY + GazeRightY) / 2` | [-1, 1] |
| `v2/EyeLeftX` | `GazeLeftX` | [-1, 1] |
| `v2/EyeLeftY` | `GazeLeftY` | [-1, 1] |
| `v2/EyeRightX` | `GazeRightX` | [-1, 1] |
| `v2/EyeRightY` | `GazeRightY` | [-1, 1] |
| `v2/EyeOpenLeft` | `1 - EyeClosedLeft` | [0, 1] |
| `v2/EyeOpenRight` | `1 - EyeClosedRight` | [0, 1] |
| `v2/EyeOpen` | `1 - (EyeClosedLeft + EyeClosedRight) / 2` | [0, 1] |
| `v2/EyeClosedLeft` | `EyeClosedLeft` | [0, 1] |
| `v2/EyeClosedRight` | `EyeClosedRight` | [0, 1] |
| `v2/EyeClosed` | `(EyeClosedLeft + EyeClosedRight) / 2` | [0, 1] |
| `v2/EyeWide` | `(EyeWideLeft + EyeWideRight) / 2` | [0, 1] |
| `v2/EyeLidLeft` | `(3 - 3 * EyeClosedLeft + EyeWideLeft) / 4` | [0, 1] |
| `v2/EyeLidRight` | `(3 - 3 * EyeClosedRight + EyeWideRight) / 4` | [0, 1] |
| `v2/EyeLid` | `(6 - 3 * (EyeClosedLeft + EyeClosedRight) + EyeWideLeft + EyeWideRight) / 8` | [0, 1] |
| `v2/EyeSquint` | `(EyeSquintLeft + EyeSquintRight) / 2` | [0, 1] |
| `v2/EyesSquint` | `(EyeSquintLeft + EyeSquintRight) / 2` | [0, 1] |

### Pupils

`v2/PupilDiameter*` are fractions of 1 cm, so they are equal to the input: 0.5 = 5 mm.

| Parameter | Formula | Range |
|---|---|---|
| `v2/PupilDiameterLeft` | `PupilDiameterLeft` | [0, 1] |
| `v2/PupilDiameterRight` | `PupilDiameterRight` | [0, 1] |
| `v2/PupilDiameter` | `(PupilDiameterLeft + PupilDiameterRight) / 2` | [0, 1] |

`v2/PupilDilation` is the diameter normalized by the smallest and largest diameter seen so far, range [0, 1]. It is 0.5 until there
is something to compare. A diameter of 0 (no data, closed eye) does not change the result or the limits.

```
state: lo = +infinity, hi = -infinity, d = none

if PupilDiameterLeft > 0 and PupilDiameterRight > 0: d = (PupilDiameterLeft + PupilDiameterRight) / 2
else if PupilDiameterLeft > 0:                       d = PupilDiameterLeft
else if PupilDiameterRight > 0:                      d = PupilDiameterRight

if d != none:
    lo = min(lo, d)
    hi = max(hi, d)

PupilDilation = (d - lo) / (hi - lo) if hi > lo else 0.5
```

### Brows

`v2/BrowExpression*`: -1 = angry, +1 = worried.

| Parameter | Formula | Range |
|---|---|---|
| `v2/BrowUp` | `0.3 * (BrowOuterUpLeft + BrowOuterUpRight) + 0.2 * (BrowInnerUpLeft + BrowInnerUpRight)` | [0, 1] |
| `v2/BrowDown` | `(3 * (BrowLowererLeft + BrowLowererRight) + BrowPinchLeft + BrowPinchRight) / 8` | [0, 1] |
| `v2/BrowInnerUp` | `(BrowInnerUpLeft + BrowInnerUpRight) / 2` | [0, 1] |
| `v2/BrowOuterUp` | `(BrowOuterUpLeft + BrowOuterUpRight) / 2` | [0, 1] |
| `v2/BrowExpressionLeft` | `(2 * (BrowInnerUpLeft + BrowOuterUpLeft) - 3 * BrowLowererLeft - BrowPinchLeft) / 4` | [-1, 1] |
| `v2/BrowExpressionRight` | `(2 * (BrowInnerUpRight + BrowOuterUpRight) - 3 * BrowLowererRight - BrowPinchRight) / 4` | [-1, 1] |
| `v2/BrowExpression` | `(2 * (BrowInnerUpLeft + BrowInnerUpRight + BrowOuterUpLeft + BrowOuterUpRight) - 3 * (BrowLowererLeft + BrowLowererRight) - BrowPinchLeft - BrowPinchRight) / 8` | [-1, 1] |

### Jaw and cheeks

| Parameter | Formula | Range |
|---|---|---|
| `v2/JawX` | `JawRight - JawLeft` | [-1, 1] |
| `v2/JawZ` | `JawForward - JawBackward` | [-1, 1] |
| `v2/CheekSquint` | `(CheekSquintLeft + CheekSquintRight) / 2` | [0, 1] |
| `v2/CheekPuffSuckLeft` | `CheekPuffLeft - CheekSuckLeft` | [-1, 1] |
| `v2/CheekPuffSuckRight` | `CheekPuffRight - CheekSuckRight` | [-1, 1] |
| `v2/CheekPuffSuck` | `(CheekPuffLeft + CheekPuffRight - CheekSuckLeft - CheekSuckRight) / 2` | [-1, 1] |
| `v2/CheekSuck` | `(CheekSuckLeft + CheekSuckRight) / 2` | [0, 1] |

### Lips

| Parameter | Formula | Range |
|---|---|---|
| `v2/LipSuckUpper` | `(LipSuckUpperLeft + LipSuckUpperRight) / 2` | [0, 1] |
| `v2/LipSuckLower` | `(LipSuckLowerLeft + LipSuckLowerRight) / 2` | [0, 1] |
| `v2/LipSuck` | `(LipSuckUpperLeft + LipSuckUpperRight + LipSuckLowerLeft + LipSuckLowerRight) / 4` | [0, 1] |
| `v2/LipFunnelUpper` | `(LipFunnelUpperLeft + LipFunnelUpperRight) / 2` | [0, 1] |
| `v2/LipFunnelLower` | `(LipFunnelLowerLeft + LipFunnelLowerRight) / 2` | [0, 1] |
| `v2/LipFunnel` | `(LipFunnelUpperLeft + LipFunnelUpperRight + LipFunnelLowerLeft + LipFunnelLowerRight) / 4` | [0, 1] |
| `v2/LipPuckerUpper` | `(LipPuckerUpperLeft + LipPuckerUpperRight) / 2` | [0, 1] |
| `v2/LipPuckerLower` | `(LipPuckerLowerLeft + LipPuckerLowerRight) / 2` | [0, 1] |
| `v2/LipPuckerLeft` | `(LipPuckerUpperLeft + LipPuckerLowerLeft) / 2` | [0, 1] |
| `v2/LipPuckerRight` | `(LipPuckerUpperRight + LipPuckerLowerRight) / 2` | [0, 1] |
| `v2/LipPucker` | `(LipPuckerUpperLeft + LipPuckerUpperRight + LipPuckerLowerLeft + LipPuckerLowerRight) / 4` | [0, 1] |
| `v2/LipSuckFunnelUpper` | `(LipSuckUpperLeft + LipSuckUpperRight - LipFunnelUpperLeft - LipFunnelUpperRight) / 2` | [-1, 1] |
| `v2/LipSuckFunnelUpperLeft` | `LipSuckUpperLeft - LipFunnelUpperLeft` | [-1, 1] |
| `v2/LipSuckFunnelUpperRight` | `LipSuckUpperRight - LipFunnelUpperRight` | [-1, 1] |
| `v2/LipSuckFunnelLower` | `(LipSuckLowerLeft + LipSuckLowerRight - LipFunnelLowerLeft - LipFunnelLowerRight) / 2` | [-1, 1] |
| `v2/LipSuckFunnelLowerLeft` | `LipSuckLowerLeft - LipFunnelLowerLeft` | [-1, 1] |
| `v2/LipSuckFunnelLowerRight` | `LipSuckLowerRight - LipFunnelLowerRight` | [-1, 1] |

### Mouth and nose

| Parameter | Formula | Range |
|---|---|---|
| `v2/MouthUpperX` | `MouthUpperRight - MouthUpperLeft` | [-1, 1] |
| `v2/MouthLowerX` | `MouthLowerRight - MouthLowerLeft` | [-1, 1] |
| `v2/MouthX` | `(MouthUpperRight + MouthLowerRight - MouthUpperLeft - MouthLowerLeft) / 2` | [-1, 1] |
| `v2/MouthUpperUp` | `(MouthUpperUpLeft + MouthUpperUpRight) / 2` | [0, 1] |
| `v2/MouthLowerDown` | `(MouthLowerDownLeft + MouthLowerDownRight) / 2` | [0, 1] |
| `v2/MouthOpen` | `(MouthUpperUpLeft + MouthUpperUpRight + MouthLowerDownLeft + MouthLowerDownRight) / 4` | [0, 1] |
| `v2/MouthStretch` | `(MouthStretchLeft + MouthStretchRight) / 2` | [0, 1] |
| `v2/MouthTightener` | `(MouthTightenerLeft + MouthTightenerRight) / 2` | [0, 1] |
| `v2/MouthPress` | `(MouthPressLeft + MouthPressRight) / 2` | [0, 1] |
| `v2/MouthDimple` | `(MouthDimpleLeft + MouthDimpleRight) / 2` | [0, 1] |
| `v2/NoseSneer` | `(NoseSneerLeft + NoseSneerRight) / 2` | [0, 1] |
| `v2/MouthTightenerStretch` | `(MouthTightenerLeft + MouthTightenerRight - MouthStretchLeft - MouthStretchRight) / 2` | [-1, 1] |
| `v2/MouthTightenerStretchLeft` | `MouthTightenerLeft - MouthStretchLeft` | [-1, 1] |
| `v2/MouthTightenerStretchRight` | `MouthTightenerRight - MouthStretchRight` | [-1, 1] |

### Lip corners

| Parameter | Formula | Range |
|---|---|---|
| `v2/MouthCornerYLeft` | `MouthCornerSlantLeft - MouthFrownLeft` | [-1, 1] |
| `v2/MouthCornerYRight` | `MouthCornerSlantRight - MouthFrownRight` | [-1, 1] |
| `v2/MouthCornerY` | `(MouthCornerSlantLeft + MouthCornerSlantRight - MouthFrownLeft - MouthFrownRight) / 2` | [-1, 1] |
| `v2/SmileFrownLeft` | `MouthCornerPullLeft - MouthFrownLeft` | [-1, 1] |
| `v2/SmileFrownRight` | `MouthCornerPullRight - MouthFrownRight` | [-1, 1] |
| `v2/SmileFrown` | `(MouthCornerPullLeft + MouthCornerPullRight - MouthFrownLeft - MouthFrownRight) / 2` | [-1, 1] |
| `v2/SmileSadLeft` | `MouthCornerPullLeft - MouthFrownLeft` | [-1, 1] |
| `v2/SmileSadRight` | `MouthCornerPullRight - MouthFrownRight` | [-1, 1] |
| `v2/SmileSad` | `(MouthCornerPullLeft + MouthCornerPullRight - MouthFrownLeft - MouthFrownRight) / 2` | [-1, 1] |

### Tongue

| Parameter | Formula | Range |
|---|---|---|
| `v2/TongueX` | `TongueRight - TongueLeft` | [-1, 1] |
| `v2/TongueY` | `TongueUp - TongueDown` | [-1, 1] |
| `v2/TongueArchY` | `TongueCurlUp - TongueBendDown` | [-1, 1] |
| `v2/TongueShape` | `TongueFlat - TongueSquish` | [-1, 1] |

### Head

Equal to an input:

| Parameter | Input |
|---|---|
| `v2/Head/Yaw` | `HeadYaw` |
| `v2/Head/Pitch` | `HeadPitch` |
| `v2/Head/Roll` | `HeadRoll` |
| `v2/Head/PosX` | `HeadPosX` |
| `v2/Head/PosY` | `HeadPosY` |
| `v2/Head/PosZ` | `HeadPosZ` |

## Legacy lip parameters

### Basic shapes

| Parameter | Formula | Range |
|---|---|---|
| `JawOpen` | `max(0, JawOpen - MouthClosed)` | [0, 1] |
| `MouthApeShape` | `MouthClosed` | [0, 1] |
| `MouthUpperOverturn` | `(LipFunnelUpperLeft + LipFunnelUpperRight) / 2` | [0, 1] |
| `MouthLowerOverturn` | `(LipFunnelLowerLeft + LipFunnelLowerRight) / 2` | [0, 1] |
| `MouthPout` | `(LipPuckerUpperLeft + LipPuckerUpperRight + LipPuckerLowerLeft + LipPuckerLowerRight) / 4` | [0, 1] |
| `MouthSmileLeft` | `max((4 * MouthCornerPullLeft + MouthCornerSlantLeft) / 5, MouthDimpleLeft)` | [0, 1] |
| `MouthSmileRight` | `max((4 * MouthCornerPullRight + MouthCornerSlantRight) / 5, MouthDimpleRight)` | [0, 1] |
| `MouthSadLeft` | `max(0, max((MouthFrownLeft + MouthFrownRight) / 2, MouthStretchLeft) - max((4 * MouthCornerPullLeft + MouthCornerSlantLeft) / 5, MouthDimpleLeft))` | [0, 1] |
| `MouthSadRight` | `max(0, max((MouthFrownLeft + MouthFrownRight) / 2, MouthStretchRight) - max((4 * MouthCornerPullRight + MouthCornerSlantRight) / 5, MouthDimpleRight))` | [0, 1] |
| `CheekSuck` | `(CheekSuckLeft + CheekSuckRight) / 2` | [0, 1] |
| `MouthUpperUpLeft` | `min(1, MouthUpperUpLeft + (1 - LipPuckerUpperLeft) * LipFunnelUpperLeft)` | [0, 1] |
| `MouthUpperUpRight` | `min(1, MouthUpperUpRight + (1 - LipPuckerUpperRight) * LipFunnelUpperRight)` | [0, 1] |
| `MouthLowerDownLeft` | `min(1, MouthLowerDownLeft + (1 - LipPuckerLowerLeft) * LipFunnelLowerLeft)` | [0, 1] |
| `MouthLowerDownRight` | `min(1, MouthLowerDownRight + (1 - LipPuckerLowerRight) * LipFunnelLowerRight)` | [0, 1] |
| `MouthUpperInside` | `(LipSuckUpperLeft + LipSuckUpperRight) / 2` | [0, 1] |
| `MouthLowerInside` | `(LipSuckLowerLeft + LipSuckLowerRight) / 2` | [0, 1] |
| `MouthLowerOverlay` | `MouthRaiserLower` | [0, 1] |
| `TongueLongStep1` | `min(1, 2 * TongueOut)` | [0, 1] |
| `TongueLongStep2` | `max(0, 2 * TongueOut - 1)` | [0, 1] |

Equal to the input of the same name: `JawRight`, `JawLeft`, `JawForward`, `MouthUpperRight`, `MouthUpperLeft`, `MouthLowerRight`, `MouthLowerLeft`, `CheekPuffRight`, `CheekPuffLeft`, `TongueUp`, `TongueDown`, `TongueLeft`, `TongueRight`, `TongueRoll`.

### Directions, smile, tongue, cheeks

| Parameter | Formula | Range |
|---|---|---|
| `JawX` | `JawRight - JawLeft` | [-1, 1] |
| `MouthUpper` | `MouthUpperRight - MouthUpperLeft` | [-1, 1] |
| `MouthLower` | `MouthLowerRight - MouthLowerLeft` | [-1, 1] |
| `MouthX` | `max(MouthUpperRight, MouthLowerRight) - max(MouthUpperLeft, MouthLowerLeft)` | [-1, 1] |
| `SmileSadLeft` | `2 * max((4 * MouthCornerPullLeft + MouthCornerSlantLeft) / 5, MouthDimpleLeft) - max((4 * MouthCornerPullLeft + MouthCornerSlantLeft) / 5, MouthDimpleLeft, (MouthFrownLeft + MouthFrownRight) / 2, MouthStretchLeft)` | [-1, 1] |
| `SmileSadRight` | `2 * max((4 * MouthCornerPullRight + MouthCornerSlantRight) / 5, MouthDimpleRight) - max((4 * MouthCornerPullRight + MouthCornerSlantRight) / 5, MouthDimpleRight, (MouthFrownLeft + MouthFrownRight) / 2, MouthStretchRight)` | [-1, 1] |
| `SmileSad` | `max((4 * MouthCornerPullLeft + MouthCornerSlantLeft) / 5, MouthDimpleLeft) + max((4 * MouthCornerPullRight + MouthCornerSlantRight) / 5, MouthDimpleRight) - (max((4 * MouthCornerPullLeft + MouthCornerSlantLeft) / 5, MouthDimpleLeft, (MouthFrownLeft + MouthFrownRight) / 2, MouthStretchLeft) + max((4 * MouthCornerPullRight + MouthCornerSlantRight) / 5, MouthDimpleRight, (MouthFrownLeft + MouthFrownRight) / 2, MouthStretchRight)) / 2` | [-1, 1] |
| `TongueX` | `TongueRight - TongueLeft` | [-1, 1] |
| `TongueY` | `TongueUp - TongueDown` | [-1, 1] |
| `TongueSteps` | `2 * TongueOut - 1` | [-1, 1] |
| `PuffSuckLeft` | `CheekPuffLeft - (CheekSuckLeft + CheekSuckRight) / 2` | [-1, 1] |
| `PuffSuckRight` | `CheekPuffRight - (CheekSuckLeft + CheekSuckRight) / 2` | [-1, 1] |
| `PuffSuck` | `max(CheekPuffLeft, CheekPuffRight) - (CheekSuckLeft + CheekSuckRight) / 2` | [-1, 1] |

### JawOpen

| Parameter | Formula | Range |
|---|---|---|
| `JawOpenApe` | `max(0, JawOpen - MouthClosed) - MouthClosed` | [-1, 1] |
| `JawOpenPuff` | `max(0, JawOpen - MouthClosed) - (CheekPuffLeft + CheekPuffRight) / 2` | [-1, 1] |
| `JawOpenPuffLeft` | `max(0, JawOpen - MouthClosed) - CheekPuffLeft` | [-1, 1] |
| `JawOpenPuffRight` | `max(0, JawOpen - MouthClosed) - CheekPuffRight` | [-1, 1] |
| `JawOpenSuck` | `max(0, JawOpen - MouthClosed) - (CheekSuckLeft + CheekSuckRight) / 2` | [-1, 1] |
| `JawOpenForward` | `max(0, JawOpen - MouthClosed) - JawForward` | [-1, 1] |
| `JawOpenOverlay` | `max(0, JawOpen - MouthClosed) - MouthRaiserLower` | [-1, 1] |

### MouthUpperUp

| Parameter | Formula | Range |
|---|---|---|
| `MouthUpperUpLeftUpperInside` | `min(1, MouthUpperUpLeft + (1 - LipPuckerUpperLeft) * LipFunnelUpperLeft) - (LipSuckUpperLeft + LipSuckUpperRight) / 2` | [-1, 1] |
| `MouthUpperUpLeftPuffLeft` | `min(1, MouthUpperUpLeft + (1 - LipPuckerUpperLeft) * LipFunnelUpperLeft) - CheekPuffLeft` | [-1, 1] |
| `MouthUpperUpLeftApe` | `min(1, MouthUpperUpLeft + (1 - LipPuckerUpperLeft) * LipFunnelUpperLeft) - MouthClosed` | [-1, 1] |
| `MouthUpperUpLeftPout` | `min(1, MouthUpperUpLeft + (1 - LipPuckerUpperLeft) * LipFunnelUpperLeft) - (LipPuckerUpperLeft + LipPuckerUpperRight + LipPuckerLowerLeft + LipPuckerLowerRight) / 4` | [-1, 1] |
| `MouthUpperUpLeftOverlay` | `min(1, MouthUpperUpLeft + (1 - LipPuckerUpperLeft) * LipFunnelUpperLeft) - MouthRaiserLower` | [-1, 1] |
| `MouthUpperUpLeftSuck` | `min(1, MouthUpperUpLeft + (1 - LipPuckerUpperLeft) * LipFunnelUpperLeft) - (CheekSuckLeft + CheekSuckRight) / 2` | [-1, 1] |
| `MouthUpperUpRightUpperInside` | `min(1, MouthUpperUpRight + (1 - LipPuckerUpperRight) * LipFunnelUpperRight) - (LipSuckUpperLeft + LipSuckUpperRight) / 2` | [-1, 1] |
| `MouthUpperUpRightPuffRight` | `min(1, MouthUpperUpRight + (1 - LipPuckerUpperRight) * LipFunnelUpperRight) - CheekPuffRight` | [-1, 1] |
| `MouthUpperUpRightApe` | `min(1, MouthUpperUpRight + (1 - LipPuckerUpperRight) * LipFunnelUpperRight) - MouthClosed` | [-1, 1] |
| `MouthUpperUpRightPout` | `min(1, MouthUpperUpRight + (1 - LipPuckerUpperRight) * LipFunnelUpperRight) - (LipPuckerUpperLeft + LipPuckerUpperRight + LipPuckerLowerLeft + LipPuckerLowerRight) / 4` | [-1, 1] |
| `MouthUpperUpRightOverlay` | `min(1, MouthUpperUpRight + (1 - LipPuckerUpperRight) * LipFunnelUpperRight) - MouthRaiserLower` | [-1, 1] |
| `MouthUpperUpRightSuck` | `min(1, MouthUpperUpRight + (1 - LipPuckerUpperRight) * LipFunnelUpperRight) - (CheekSuckLeft + CheekSuckRight) / 2` | [-1, 1] |
| `MouthUpperUpUpperInside` | `(min(1, MouthUpperUpLeft + (1 - LipPuckerUpperLeft) * LipFunnelUpperLeft) + min(1, MouthUpperUpRight + (1 - LipPuckerUpperRight) * LipFunnelUpperRight) - LipSuckUpperLeft - LipSuckUpperRight) / 2` | [-1, 1] |
| `MouthUpperUpInside` | `min(1, max(MouthUpperUpLeft + (1 - LipPuckerUpperLeft) * LipFunnelUpperLeft, MouthUpperUpRight + (1 - LipPuckerUpperRight) * LipFunnelUpperRight)) - max(LipSuckUpperLeft + LipSuckUpperRight, LipSuckLowerLeft + LipSuckLowerRight) / 2` | [-1, 1] |
| `MouthUpperUpPuff` | `(min(1, MouthUpperUpLeft + (1 - LipPuckerUpperLeft) * LipFunnelUpperLeft) + min(1, MouthUpperUpRight + (1 - LipPuckerUpperRight) * LipFunnelUpperRight) - CheekPuffLeft - CheekPuffRight) / 2` | [-1, 1] |
| `MouthUpperUpPuffLeft` | `(min(1, MouthUpperUpLeft + (1 - LipPuckerUpperLeft) * LipFunnelUpperLeft) + min(1, MouthUpperUpRight + (1 - LipPuckerUpperRight) * LipFunnelUpperRight)) / 2 - CheekPuffLeft` | [-1, 1] |
| `MouthUpperUpPuffRight` | `(min(1, MouthUpperUpLeft + (1 - LipPuckerUpperLeft) * LipFunnelUpperLeft) + min(1, MouthUpperUpRight + (1 - LipPuckerUpperRight) * LipFunnelUpperRight)) / 2 - CheekPuffRight` | [-1, 1] |
| `MouthUpperUpApe` | `(min(1, MouthUpperUpLeft + (1 - LipPuckerUpperLeft) * LipFunnelUpperLeft) + min(1, MouthUpperUpRight + (1 - LipPuckerUpperRight) * LipFunnelUpperRight)) / 2 - MouthClosed` | [-1, 1] |
| `MouthUpperUpPout` | `(min(1, MouthUpperUpLeft + (1 - LipPuckerUpperLeft) * LipFunnelUpperLeft) + min(1, MouthUpperUpRight + (1 - LipPuckerUpperRight) * LipFunnelUpperRight)) / 2 - (LipPuckerUpperLeft + LipPuckerUpperRight + LipPuckerLowerLeft + LipPuckerLowerRight) / 4` | [-1, 1] |
| `MouthUpperUpOverlay` | `(min(1, MouthUpperUpLeft + (1 - LipPuckerUpperLeft) * LipFunnelUpperLeft) + min(1, MouthUpperUpRight + (1 - LipPuckerUpperRight) * LipFunnelUpperRight)) / 2 - MouthRaiserLower` | [-1, 1] |
| `MouthUpperUpSuck` | `(min(1, MouthUpperUpLeft + (1 - LipPuckerUpperLeft) * LipFunnelUpperLeft) + min(1, MouthUpperUpRight + (1 - LipPuckerUpperRight) * LipFunnelUpperRight) - CheekSuckLeft - CheekSuckRight) / 2` | [-1, 1] |

### MouthLowerDown

| Parameter | Formula | Range |
|---|---|---|
| `MouthLowerDownLeftLowerInside` | `min(1, MouthLowerDownLeft + (1 - LipPuckerLowerLeft) * LipFunnelLowerLeft) - (LipSuckLowerLeft + LipSuckLowerRight) / 2` | [-1, 1] |
| `MouthLowerDownLeftPuffLeft` | `min(1, MouthLowerDownLeft + (1 - LipPuckerLowerLeft) * LipFunnelLowerLeft) - CheekPuffLeft` | [-1, 1] |
| `MouthLowerDownLeftApe` | `min(1, MouthLowerDownLeft + (1 - LipPuckerLowerLeft) * LipFunnelLowerLeft) - MouthClosed` | [-1, 1] |
| `MouthLowerDownLeftPout` | `min(1, MouthLowerDownLeft + (1 - LipPuckerLowerLeft) * LipFunnelLowerLeft) - (LipPuckerUpperLeft + LipPuckerUpperRight + LipPuckerLowerLeft + LipPuckerLowerRight) / 4` | [-1, 1] |
| `MouthLowerDownLeftOverlay` | `min(1, MouthLowerDownLeft + (1 - LipPuckerLowerLeft) * LipFunnelLowerLeft) - MouthRaiserLower` | [-1, 1] |
| `MouthLowerDownLeftSuck` | `min(1, MouthLowerDownLeft + (1 - LipPuckerLowerLeft) * LipFunnelLowerLeft) - (CheekSuckLeft + CheekSuckRight) / 2` | [-1, 1] |
| `MouthLowerDownRightLowerInside` | `min(1, MouthLowerDownRight + (1 - LipPuckerLowerRight) * LipFunnelLowerRight) - (LipSuckLowerLeft + LipSuckLowerRight) / 2` | [-1, 1] |
| `MouthLowerDownRightPuffRight` | `min(1, MouthLowerDownRight + (1 - LipPuckerLowerRight) * LipFunnelLowerRight) - CheekPuffRight` | [-1, 1] |
| `MouthLowerDownRightApe` | `min(1, MouthLowerDownRight + (1 - LipPuckerLowerRight) * LipFunnelLowerRight) - MouthClosed` | [-1, 1] |
| `MouthLowerDownRightPout` | `min(1, MouthLowerDownRight + (1 - LipPuckerLowerRight) * LipFunnelLowerRight) - (LipPuckerUpperLeft + LipPuckerUpperRight + LipPuckerLowerLeft + LipPuckerLowerRight) / 4` | [-1, 1] |
| `MouthLowerDownRightOverlay` | `min(1, MouthLowerDownRight + (1 - LipPuckerLowerRight) * LipFunnelLowerRight) - MouthRaiserLower` | [-1, 1] |
| `MouthLowerDownRightSuck` | `min(1, MouthLowerDownRight + (1 - LipPuckerLowerRight) * LipFunnelLowerRight) - (CheekSuckLeft + CheekSuckRight) / 2` | [-1, 1] |
| `MouthLowerDownLowerInside` | `(min(1, MouthLowerDownLeft + (1 - LipPuckerLowerLeft) * LipFunnelLowerLeft) + min(1, MouthLowerDownRight + (1 - LipPuckerLowerRight) * LipFunnelLowerRight) - LipSuckLowerLeft - LipSuckLowerRight) / 2` | [-1, 1] |
| `MouthLowerDownInside` | `min(1, max(MouthLowerDownLeft + (1 - LipPuckerLowerLeft) * LipFunnelLowerLeft, MouthLowerDownRight + (1 - LipPuckerLowerRight) * LipFunnelLowerRight)) - max(LipSuckUpperLeft + LipSuckUpperRight, LipSuckLowerLeft + LipSuckLowerRight) / 2` | [-1, 1] |
| `MouthLowerDownPuff` | `(min(1, MouthLowerDownLeft + (1 - LipPuckerLowerLeft) * LipFunnelLowerLeft) + min(1, MouthLowerDownRight + (1 - LipPuckerLowerRight) * LipFunnelLowerRight) - CheekPuffLeft - CheekPuffRight) / 2` | [-1, 1] |
| `MouthLowerDownPuffLeft` | `(min(1, MouthLowerDownLeft + (1 - LipPuckerLowerLeft) * LipFunnelLowerLeft) + min(1, MouthLowerDownRight + (1 - LipPuckerLowerRight) * LipFunnelLowerRight)) / 2 - CheekPuffLeft` | [-1, 1] |
| `MouthLowerDownPuffRight` | `(min(1, MouthLowerDownLeft + (1 - LipPuckerLowerLeft) * LipFunnelLowerLeft) + min(1, MouthLowerDownRight + (1 - LipPuckerLowerRight) * LipFunnelLowerRight)) / 2 - CheekPuffRight` | [-1, 1] |
| `MouthLowerDownApe` | `(min(1, MouthLowerDownLeft + (1 - LipPuckerLowerLeft) * LipFunnelLowerLeft) + min(1, MouthLowerDownRight + (1 - LipPuckerLowerRight) * LipFunnelLowerRight)) / 2 - MouthClosed` | [-1, 1] |
| `MouthLowerDownPout` | `(min(1, MouthLowerDownLeft + (1 - LipPuckerLowerLeft) * LipFunnelLowerLeft) + min(1, MouthLowerDownRight + (1 - LipPuckerLowerRight) * LipFunnelLowerRight)) / 2 - (LipPuckerUpperLeft + LipPuckerUpperRight + LipPuckerLowerLeft + LipPuckerLowerRight) / 4` | [-1, 1] |
| `MouthLowerDownOverlay` | `(min(1, MouthLowerDownLeft + (1 - LipPuckerLowerLeft) * LipFunnelLowerLeft) + min(1, MouthLowerDownRight + (1 - LipPuckerLowerRight) * LipFunnelLowerRight)) / 2 - MouthRaiserLower` | [-1, 1] |
| `MouthLowerDownSuck` | `(min(1, MouthLowerDownLeft + (1 - LipPuckerLowerLeft) * LipFunnelLowerLeft) + min(1, MouthLowerDownRight + (1 - LipPuckerLowerRight) * LipFunnelLowerRight) - CheekSuckLeft - CheekSuckRight) / 2` | [-1, 1] |

### Inside / Overturn

| Parameter | Formula | Range |
|---|---|---|
| `MouthUpperInsideOverturn` | `(LipSuckUpperLeft + LipSuckUpperRight - LipFunnelUpperLeft - LipFunnelUpperRight) / 2` | [-1, 1] |
| `MouthLowerInsideOverturn` | `(LipSuckLowerLeft + LipSuckLowerRight - LipFunnelLowerLeft - LipFunnelLowerRight) / 2` | [-1, 1] |

### Smile

| Parameter | Formula | Range |
|---|---|---|
| `SmileLeftUpperOverturn` | `max((4 * MouthCornerPullLeft + MouthCornerSlantLeft) / 5, MouthDimpleLeft) - (LipFunnelUpperLeft + LipFunnelUpperRight) / 2` | [-1, 1] |
| `SmileLeftLowerOverturn` | `max((4 * MouthCornerPullLeft + MouthCornerSlantLeft) / 5, MouthDimpleLeft) - (LipFunnelLowerLeft + LipFunnelLowerRight) / 2` | [-1, 1] |
| `SmileLeftOverturn` | `max((4 * MouthCornerPullLeft + MouthCornerSlantLeft) / 5, MouthDimpleLeft) - (LipFunnelUpperLeft + LipFunnelUpperRight + LipFunnelLowerLeft + LipFunnelLowerRight) / 4` | [-1, 1] |
| `SmileLeftApe` | `max((4 * MouthCornerPullLeft + MouthCornerSlantLeft) / 5, MouthDimpleLeft) - MouthClosed` | [-1, 1] |
| `SmileLeftOverlay` | `max((4 * MouthCornerPullLeft + MouthCornerSlantLeft) / 5, MouthDimpleLeft) - MouthRaiserLower` | [-1, 1] |
| `SmileLeftPout` | `max((4 * MouthCornerPullLeft + MouthCornerSlantLeft) / 5, MouthDimpleLeft) - (LipPuckerUpperLeft + LipPuckerUpperRight + LipPuckerLowerLeft + LipPuckerLowerRight) / 4` | [-1, 1] |
| `SmileRightUpperOverturn` | `max((4 * MouthCornerPullRight + MouthCornerSlantRight) / 5, MouthDimpleRight) - (LipFunnelUpperLeft + LipFunnelUpperRight) / 2` | [-1, 1] |
| `SmileRightLowerOverturn` | `max((4 * MouthCornerPullRight + MouthCornerSlantRight) / 5, MouthDimpleRight) - (LipFunnelLowerLeft + LipFunnelLowerRight) / 2` | [-1, 1] |
| `SmileRightOverturn` | `max((4 * MouthCornerPullRight + MouthCornerSlantRight) / 5, MouthDimpleRight) - (LipFunnelUpperLeft + LipFunnelUpperRight + LipFunnelLowerLeft + LipFunnelLowerRight) / 4` | [-1, 1] |
| `SmileRightApe` | `max((4 * MouthCornerPullRight + MouthCornerSlantRight) / 5, MouthDimpleRight) - MouthClosed` | [-1, 1] |
| `SmileRightOverlay` | `max((4 * MouthCornerPullRight + MouthCornerSlantRight) / 5, MouthDimpleRight) - MouthRaiserLower` | [-1, 1] |
| `SmileRightPout` | `max((4 * MouthCornerPullRight + MouthCornerSlantRight) / 5, MouthDimpleRight) - (LipPuckerUpperLeft + LipPuckerUpperRight + LipPuckerLowerLeft + LipPuckerLowerRight) / 4` | [-1, 1] |
| `SmileUpperOverturn` | `(max((4 * MouthCornerPullLeft + MouthCornerSlantLeft) / 5, MouthDimpleLeft) + max((4 * MouthCornerPullRight + MouthCornerSlantRight) / 5, MouthDimpleRight) - LipFunnelUpperLeft - LipFunnelUpperRight) / 2` | [-1, 1] |
| `SmileLowerOverturn` | `(max((4 * MouthCornerPullLeft + MouthCornerSlantLeft) / 5, MouthDimpleLeft) + max((4 * MouthCornerPullRight + MouthCornerSlantRight) / 5, MouthDimpleRight) - LipFunnelLowerLeft - LipFunnelLowerRight) / 2` | [-1, 1] |
| `SmileOverturn` | `(max((4 * MouthCornerPullLeft + MouthCornerSlantLeft) / 5, MouthDimpleLeft) + max((4 * MouthCornerPullRight + MouthCornerSlantRight) / 5, MouthDimpleRight)) / 2 - (LipFunnelUpperLeft + LipFunnelUpperRight + LipFunnelLowerLeft + LipFunnelLowerRight) / 4` | [-1, 1] |
| `SmileApe` | `(max((4 * MouthCornerPullLeft + MouthCornerSlantLeft) / 5, MouthDimpleLeft) + max((4 * MouthCornerPullRight + MouthCornerSlantRight) / 5, MouthDimpleRight)) / 2 - MouthClosed` | [-1, 1] |
| `SmileOverlay` | `(max((4 * MouthCornerPullLeft + MouthCornerSlantLeft) / 5, MouthDimpleLeft) + max((4 * MouthCornerPullRight + MouthCornerSlantRight) / 5, MouthDimpleRight)) / 2 - MouthRaiserLower` | [-1, 1] |
| `SmilePout` | `(max((4 * MouthCornerPullLeft + MouthCornerSlantLeft) / 5, MouthDimpleLeft) + max((4 * MouthCornerPullRight + MouthCornerSlantRight) / 5, MouthDimpleRight)) / 2 - (LipPuckerUpperLeft + LipPuckerUpperRight + LipPuckerLowerLeft + LipPuckerLowerRight) / 4` | [-1, 1] |

### Puff

| Parameter | Formula | Range |
|---|---|---|
| `PuffLeftUpperOverturn` | `CheekPuffLeft - (LipFunnelUpperLeft + LipFunnelUpperRight) / 2` | [-1, 1] |
| `PuffLeftLowerOverturn` | `CheekPuffLeft - (LipFunnelLowerLeft + LipFunnelLowerRight) / 2` | [-1, 1] |
| `PuffLeftOverturn` | `CheekPuffLeft - max(LipFunnelUpperLeft + LipFunnelUpperRight, LipFunnelLowerLeft + LipFunnelLowerRight) / 2` | [-1, 1] |
| `PuffRightUpperOverturn` | `CheekPuffRight - (LipFunnelUpperLeft + LipFunnelUpperRight) / 2` | [-1, 1] |
| `PuffRightLowerOverturn` | `CheekPuffRight - (LipFunnelLowerLeft + LipFunnelLowerRight) / 2` | [-1, 1] |
| `PuffRightOverturn` | `CheekPuffRight - max(LipFunnelUpperLeft + LipFunnelUpperRight, LipFunnelLowerLeft + LipFunnelLowerRight) / 2` | [-1, 1] |
| `PuffUpperOverturn` | `(CheekPuffLeft + CheekPuffRight - LipFunnelUpperLeft - LipFunnelUpperRight) / 2` | [-1, 1] |
| `PuffLowerOverturn` | `(CheekPuffLeft + CheekPuffRight - LipFunnelLowerLeft - LipFunnelLowerRight) / 2` | [-1, 1] |
| `PuffOverturn` | `max(CheekPuffLeft, CheekPuffRight) - max(LipFunnelUpperLeft + LipFunnelUpperRight, LipFunnelLowerLeft + LipFunnelLowerRight) / 2` | [-1, 1] |

## Legacy eye, brow and face parameters

### Float values

`EyesDilation` equals `v2/PupilDilation`. `EyesPupilDiameter` is a fraction of 1 cm, like `v2/PupilDiameter`.

| Parameter | Formula | Range |
|---|---|---|
| `EyesX` | `(GazeLeftX + GazeRightX) / 2` | [-1, 1] |
| `EyesY` | `(GazeLeftY + GazeRightY) / 2` | [-1, 1] |
| `EyeWiden` | `(EyeWideLeft + EyeWideRight) / 2` | [0, 1] |
| `EyesSqueeze` | `(EyeSquintLeft + EyeSquintRight) / 2` | [0, 1] |
| `CombinedEyeLid` | `1 - (EyeClosedLeft + EyeClosedRight) / 2` | [0, 1] |
| `LeftEyeLidExpanded` | `(4 - 4 * EyeClosedLeft + EyeWideLeft) / 5` | [0, 1] |
| `RightEyeLidExpanded` | `(4 - 4 * EyeClosedRight + EyeWideRight) / 5` | [0, 1] |
| `EyeLidExpanded` | `(8 - 4 * (EyeClosedLeft + EyeClosedRight) + EyeWideLeft + EyeWideRight) / 10` | [0, 1] |
| `LeftEyeLidExpandedSqueeze` | `(4 - 4 * EyeClosedLeft + EyeWideLeft) / 5 - (1 - pow(1 - EyeClosedLeft, 0.15)) * EyeSquintLeft` | [-1, 1] |
| `RightEyeLidExpandedSqueeze` | `(4 - 4 * EyeClosedRight + EyeWideRight) / 5 - (1 - pow(1 - EyeClosedRight, 0.15)) * EyeSquintRight` | [-1, 1] |
| `EyeLidExpandedSqueeze` | `(8 - 4 * (EyeClosedLeft + EyeClosedRight) + EyeWideLeft + EyeWideRight) / 10 - ((1 - pow(1 - EyeClosedLeft, 0.15)) * EyeSquintLeft + (1 - pow(1 - EyeClosedRight, 0.15)) * EyeSquintRight) / 2` | [-1, 1] |
| `BrowsInnerUp` | `max(BrowInnerUpLeft, BrowInnerUpRight)` | [0, 1] |
| `BrowsOuterUp` | `max(BrowOuterUpLeft, BrowOuterUpRight)` | [0, 1] |
| `BrowDownLeft` | `(BrowLowererLeft + BrowPinchLeft) / 2` | [0, 1] |
| `BrowDownRight` | `(BrowLowererRight + BrowPinchRight) / 2` | [0, 1] |
| `BrowsDown` | `max(BrowLowererLeft + BrowPinchLeft, BrowLowererRight + BrowPinchRight) / 2` | [0, 1] |
| `EyesSquint` | `(EyeSquintLeft + EyeSquintRight) / 2` | [0, 1] |
| `CheeksSquint` | `(CheekSquintLeft + CheekSquintRight) / 2` | [0, 1] |
| `MouthDimple` | `(MouthDimpleLeft + MouthDimpleRight) / 2` | [0, 1] |
| `MouthPress` | `(MouthPressLeft + MouthPressRight) / 2` | [0, 1] |
| `MouthStretch` | `(MouthStretchLeft + MouthStretchRight) / 2` | [0, 1] |
| `MouthTightener` | `(MouthTightenerLeft + MouthTightenerRight) / 2` | [0, 1] |
| `NoseSneer` | `(NoseSneerLeft + NoseSneerRight) / 2` | [0, 1] |
| `EyesPupilDiameter` | `(PupilDiameterLeft + PupilDiameterRight) / 2` | [0, 1] |

Equal to an input with another name:

| Parameter | Input |
|---|---|
| `LeftEyeX` | `GazeLeftX` |
| `LeftEyeY` | `GazeLeftY` |
| `RightEyeX` | `GazeRightX` |
| `RightEyeY` | `GazeRightY` |
| `LeftEyeWiden` | `EyeWideLeft` |
| `RightEyeWiden` | `EyeWideRight` |
| `LeftEyeSqueeze` | `EyeSquintLeft` |
| `RightEyeSqueeze` | `EyeSquintRight` |
| `LeftEyeLid` | `1 - EyeClosedLeft` |
| `RightEyeLid` | `1 - EyeClosedRight` |

Equal to the input of the same name, `Left` and `Right` each: `BrowInnerUp`, `BrowOuterUp`, `EyeSquint`, `CheekSquint`, `MouthDimple`, `MouthPress`, `MouthStretch`, `MouthTightener`, `NoseSneer`; also `MouthRaiserLower`, `MouthRaiserUpper`.

### Binary eyelid values

The binary parameters `<name>1`, `<name>2`, `<name>4`, ... of these names encode the value below, not the float value above.

| Parameter | Formula | Range |
|---|---|---|
| `LeftEyeLidExpanded` | `select(EyeWideLeft > 4 * EyeClosedLeft, EyeWideLeft, 1 - EyeClosedLeft)` | [0, 1] |
| `RightEyeLidExpanded` | `select(EyeWideRight > 4 * EyeClosedRight, EyeWideRight, 1 - EyeClosedRight)` | [0, 1] |
| `CombinedEyeLidExpanded` | `select(EyeWideLeft + EyeWideRight > 0, EyeWideLeft + EyeWideRight, 2 - EyeClosedLeft - EyeClosedRight) / 2` | [0, 1] |
| `LeftEyeLidExpandedSqueeze` | `select(EyeWideLeft - 4 * EyeClosedLeft > 5 * (1 - pow(1 - EyeClosedLeft, 0.15)) * EyeSquintLeft, EyeWideLeft, select(4 - 4 * EyeClosedLeft + EyeWideLeft >= 5 * (1 - pow(1 - EyeClosedLeft, 0.15)) * EyeSquintLeft, 1 - EyeClosedLeft, (1 - pow(1 - EyeClosedLeft, 0.15)) * EyeSquintLeft))` | [0, 1] |
| `RightEyeLidExpandedSqueeze` | `select(EyeWideRight - 4 * EyeClosedRight > 5 * (1 - pow(1 - EyeClosedRight, 0.15)) * EyeSquintRight, EyeWideRight, select(4 - 4 * EyeClosedRight + EyeWideRight >= 5 * (1 - pow(1 - EyeClosedRight, 0.15)) * EyeSquintRight, 1 - EyeClosedRight, (1 - pow(1 - EyeClosedRight, 0.15)) * EyeSquintRight))` | [0, 1] |
| `CombinedEyeLidExpandedSqueeze` | `select(EyeWideLeft + EyeWideRight - 4 * (EyeClosedLeft + EyeClosedRight) > 5 * ((1 - pow(1 - EyeClosedLeft, 0.15)) * EyeSquintLeft + (1 - pow(1 - EyeClosedRight, 0.15)) * EyeSquintRight), EyeWideLeft + EyeWideRight, select(8 - 4 * (EyeClosedLeft + EyeClosedRight) + EyeWideLeft + EyeWideRight >= 5 * ((1 - pow(1 - EyeClosedLeft, 0.15)) * EyeSquintLeft + (1 - pow(1 - EyeClosedRight, 0.15)) * EyeSquintRight), 2 - EyeClosedLeft - EyeClosedRight, ((1 - pow(1 - EyeClosedLeft, 0.15)) * EyeSquintLeft + (1 - pow(1 - EyeClosedRight, 0.15)) * EyeSquintRight))) / 2` | [0, 1] |

### Bool toggles

| Parameter | Formula |
|---|---|
| `LeftEyeWidenToggle` | `EyeWideLeft > 4 * EyeClosedLeft` |
| `RightEyeWidenToggle` | `EyeWideRight > 4 * EyeClosedRight` |
| `EyesWidenToggle` | `EyeWideLeft + EyeWideRight > 4 * (EyeClosedLeft + EyeClosedRight)` |
| `LeftEyeSqueezeToggle` | `4 - 4 * EyeClosedLeft + EyeWideLeft < 5 * (1 - pow(1 - EyeClosedLeft, 0.15)) * EyeSquintLeft` |
| `RightEyeSqueezeToggle` | `4 - 4 * EyeClosedRight + EyeWideRight < 5 * (1 - pow(1 - EyeClosedRight, 0.15)) * EyeSquintRight` |
| `EyesSqueezeToggle` | `8 - 4 * (EyeClosedLeft + EyeClosedRight) + EyeWideLeft + EyeWideRight < 5 * ((1 - pow(1 - EyeClosedLeft, 0.15)) * EyeSquintLeft + (1 - pow(1 - EyeClosedRight, 0.15)) * EyeSquintRight)` |
