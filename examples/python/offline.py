"""Calculation without network, for programs that send OSC themselves."""
from blendshape_router import (
    AvatarParameter, ConnectionConfig, OscType, Output, Parameter, VrchatCalculator, now_ns, output_info,
    unified_expressions,
)

calculator = VrchatCalculator()
calculator.set_avatar(
    [AvatarParameter("/avatar/parameters/FT/v2/JawOpen", OscType.FLOAT32),
     AvatarParameter("/tracking/face/v1", OscType.BLOB)],  # the face tracking of VRChat itself: 102 bytes
    ConnectionConfig.defaults())
shapes = calculator.add_source(unified_expressions())
eyes = calculator.add_source([Parameter.EYE_CLOSED_LEFT, Parameter.EYE_CLOSED_RIGHT])
parameters = calculator.parameters()

weights = [0.0] * 88
weights[unified_expressions().index(Parameter.JAW_OPEN)] = 0.5
captured = now_ns()
calculator.calculate_at(eyes, captured, [0.0, 0.0])
frame = calculator.calculate_at(shapes, captured, weights)
assert frame.time_ns == captured and len(frame.values) == len(parameters)
assert abs(frame.values[0] - 0.5) < 0.05, frame.values

face = bytearray(102)
for parameter, value in zip(parameters, frame.values):
    if parameter.value_type == OscType.BLOB:
        face[parameter.output - Output.VRC_NATIVE_FACE_EYE_LOOK_OUT_RIGHT] = round(value * 255)
assert [i for i, byte in enumerate(face) if byte] == [36] and 120 < face[36] < 136, face  # 36 is JawOpen

info = output_info(Output.VRC_V2_CHEEK_PUFF_SUCK_RIGHT)
assert info.name == "v2/CheekPuffSuckRight" and (info.minimum, info.neutral, info.maximum) == (-1.0, 0.0, 1.0)
assert info.upper == [Parameter.CHEEK_PUFF_RIGHT] and info.lower == [Parameter.CHEEK_SUCK_RIGHT]
print("python offline ok", parameters[0].address, frame.values[0])
