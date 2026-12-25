"""Writes the right values for the test crates/blendshape-router-ffi/tests/formulas.rs, without our Rust code and our TOML files.

Needed only when a formula or an output changes. The result, crates/blendshape-router-ffi/tests/data/formulas.bin, is in the repository.
VRChat: the formulas of `tools/reference/composite-blendshapes.md`, calculated by Python.
The other protocols: the graphs of the old Python version of this library, with the corrections that are written below. The old version is a
private project of the owner and is not in this repository. Without it the script cannot run: ask the owner. Its package is also called
`blendshape_router`, but it is not the Python package of this library.

Usage, with the Python of the old project (-B: write nothing there):
  <old project>/.venv/Scripts/python.exe -B tools/reference/formulas.py <old project>/src
"""
import math
import pathlib
import re
import struct
import sys
import warnings

import numpy as np
from scipy.spatial.transform import Rotation

if len(sys.argv) != 2 or not (pathlib.Path(sys.argv[1]) / "blendshape_router/graph").is_dir():
    sys.exit(__doc__)
sys.path.insert(0, sys.argv[1])
from blendshape_router.graph.creator.EndpointStorage import EndpointStorage
from blendshape_router.graph.functions.ConstantFunction import ConstantFunction
from blendshape_router.graph.util.FunctionEval import FunctionEval
from blendshape_router.plugin.endpoints.babble.graph.BabbleV1Graph import BabbleV1Graph
from blendshape_router.plugin.endpoints.babble.graph.BabbleV1Parameter import BabbleV1Parameter
from blendshape_router.plugin.endpoints.babble.graph.BabbleV2Graph import BabbleV2Graph
from blendshape_router.plugin.endpoints.babble.graph.BabbleV2Parameter import BabbleV2Parameter
from blendshape_router.plugin.endpoints.foxyface.graph.FoxyFaceGraph import FoxyFaceGraph
from blendshape_router.plugin.endpoints.foxyface.graph.FoxyFaceParameter import FoxyFaceParameter
from blendshape_router.plugin.endpoints.ifacialmocap.graph.IFacialMocapGraph import IFacialMocapGraph
from blendshape_router.plugin.endpoints.ifacialmocap.graph.IFacialMocapParameter import IFacialMocapParameter
from blendshape_router.plugin.endpoints.livelinkface.graph.LiveLinkGraph import LiveLinkGraph
from blendshape_router.plugin.endpoints.livelinkface.graph.LiveLinkParameter import LiveLinkParameter
from blendshape_router.plugin.endpoints.meowface.graph.MeowFaceGraph import MeowFaceGraph
from blendshape_router.plugin.endpoints.meowface.graph.MeowFaceParameter import MeowFaceParameter
from blendshape_router.plugin.endpoints.vrchat.graph.VrcftGraph import VrcftGraph
from blendshape_router.preset.BaseParameter import BaseParameter

warnings.filterwarnings("ignore", message="Gimbal lock")
root = pathlib.Path(__file__).parents[2]
FRAMES, NUMBERS = 48, 103
names = re.findall(r"^    ([A-Z]\w+) = \d+,", (root / "crates/blendshape-router-core/src/parameter.rs").read_text("utf-8"), re.M)
assert len(names) == 106 and names[NUMBERS:] == ["HeadRotation", "EyeRotationRight", "EyeRotationLeft"]

# ---- Inputs. A rotation of zeros means "not given".
random = np.random.default_rng(20261223)
low = np.array([-1.0 if n.startswith("HeadPosition") else 0.0 for n in names[:NUMBERS]])
special = [Rotation.from_euler(a, d, degrees=True).as_quat() for a in "xyz" for d in (90, -90, 180, 15)]
frames = []
for i in range(FRAMES):
    kind = i % 4
    weights = random.random(NUMBERS)
    if i < 2:
        weights = np.full(NUMBERS, float(i))
    elif kind == 0:
        weights = np.round(weights)
    elif kind == 1:
        weights *= random.random(NUMBERS) < 0.3
    rotations = [special[(i // 4 + k * 5) % len(special)] if kind == 0 else Rotation.random(rng=random).as_quat() * random.uniform(0.5, 2) for k in range(3)]
    if kind == 1:  # small turns, so that the gaze is not at the limit
        rotations = [Rotation.from_rotvec(random.uniform(-0.4, 0.4, 3)).as_quat() for _ in range(3)]
    if kind == 3:
        rotations[1 + i // 4 % 2] = np.zeros(4)
        if i % 8 == 3:
            rotations = [np.zeros(4)] * 3
    frames.append(np.concatenate([np.where(low < 0, 2 * weights - 1, weights), *rotations]).astype(np.float32))

# ---- What every frame means.
clip = lambda v, a=-1.0, b=1.0: min(max(float(v), a), b)
limits, dilation = [math.inf, -math.inf], 0.5


def complete(frame):
    """Values by name, rotations as Rotation. The meaning of the input is in `agents/parameters.md`."""
    global dilation
    v = {n: float(x) for n, x in zip(names, frame[:NUMBERS])}
    turn = {n: frame[NUMBERS + 4 * k:][:4].astype(float) for k, n in enumerate(names[NUMBERS:])}
    for side, right, left in (("Left", "EyeLookInLeft", "EyeLookOutLeft"), ("Right", "EyeLookOutRight", "EyeLookInRight")):
        up, down, name = f"EyeLookUp{side}", f"EyeLookDown{side}", f"EyeRotation{side}"
        if turn[name].any():
            v[name] = Rotation.from_quat(turn[name])
            x, y = (clip(c) for c in v[name].apply([0.0, 0.0, 2.0])[:2])
            v.update({right: max(0.0, x), left: max(0.0, -x), up: max(0.0, y), down: max(0.0, -y)})
        else:
            x, y = v[right] - v[left], v[up] - v[down]
            direction = np.array([x / 2, y / 2, math.sqrt(1 - (x * x + y * y) / 4)])
            axis = np.cross([0, 0, 1], direction)
            length = np.linalg.norm(axis)
            v[name] = Rotation.from_rotvec(axis / length * math.atan2(length, direction[2]) if length else axis)
        v[f"Gaze{side}X"], v[f"Gaze{side}Y"] = x, y
    v["HeadRotation"] = Rotation.from_quat(turn["HeadRotation"]) if turn["HeadRotation"].any() else Rotation.identity()
    v["HeadRoll"], v["HeadPitch"], v["HeadYaw"] = (clip(a / (math.pi / 2)) for a in v["HeadRotation"].as_euler("zxy"))  # 1 is 90 degrees
    known = [d for d in (v["PupilDiameterLeft"], v["PupilDiameterRight"]) if d > 0]
    if known:
        d = sum(known) / len(known)
        limits[:] = min(limits[0], d), max(limits[1], d)
        dilation = (d - limits[0]) / (limits[1] - limits[0]) if limits[1] > limits[0] else 0.5
    v["PupilDilation"] = dilation
    v.update({f"HeadPos{a}": v[f"HeadPosition{a}"] for a in "XYZ"})
    return v


values = [complete(f) for f in frames]
rows = []  # protocol, name, component (255 = binary form), values
add = lambda protocol, name, component, result: rows.append((protocol, name, component, [float(r) for r in result]))

# ---- VRChat, from the document.
md = (root / "tools/reference/composite-blendshapes.md").read_text("utf-8")
functions = {"min": min, "max": max, "pow": pow, "select": lambda c, a, b: a if c else b, "__builtins__": {}}
calculate = lambda formula: [eval(formula, functions, v) for v in values]
main, rest = md.split("## v2 parameters")[1].split("### Binary eyelid values")
binary, toggles = rest.split("### Bool toggles")
table = lambda text: re.findall(r"^\| `([^`]+)` \| `([^`]+)` \|", text, re.M)
shapes = re.search(r"shapes \(88\).*?```\n(.*?)```", md, re.S)[1].replace("\n", " ").split(",")
formulas = [(f"v2/{s.strip()}", s.strip()) for s in shapes] + table(main) + table(toggles)
formulas += [("v2/PupilDilation", "PupilDilation"), ("EyesDilation", "PupilDilation")]
formulas += [(n, n) for n in re.findall(r"`([^`]+)`", re.search(r"input of the same name: (.*?)\.\n", main)[1])]
both, single = re.search(r"`Left` and `Right` each: (.*?); also (.*?)\.\n", main).groups()
formulas += [(n + s,) * 2 for n in re.findall(r"`([^`]+)`", both) for s in ("Left", "Right")]
formulas += [(n, n) for n in re.findall(r"`([^`]+)`", single)]
formulas += [("/tracking/eye/EyesClosedAmount", "(EyeClosedLeft + EyeClosedRight) / 2")]
# The native face tracking: a key has the name of its shape. VRChat does not say how wide a pupil is: 1 is the largest or the smallest one that was seen.
for line in (root / "crates/blendshape-router-vrcft/tests/data/vrchat-face-v1.txt").read_text("utf-8").splitlines()[1:]:
    key = line.split()[1]
    pupil = "max(0, 2 * PupilDilation - 1)" if "EyeDilation" in key else "max(0, 1 - 2 * PupilDilation)"
    formulas.append((f"/tracking/face/v1/{key}", pupil if key.startswith(("EyeDilation", "EyeConstrict")) else key))
for name, formula in formulas:
    add("vrchat", name, 0, calculate(formula))
for name, formula in table(binary):
    add("vrchat", name, 255, calculate(formula))
# The real angles of the eyes in the order of VRChat: pitch, yaw. SciPy gives z, x, y.
for k, (side, index) in enumerate((s, i) for s in ("Left", "Right") for i in (1, 2)):
    add("vrchat", "/tracking/eye/LeftRightPitchYaw", k, [v[f"EyeRotation{side}"].as_euler("zxy", degrees=True)[index] for v in values])

# ---- The other protocols, from the old graphs.
storage = EndpointStorage()
graph = {}
for creator in (VrcftGraph, IFacialMocapGraph, MeowFaceGraph, FoxyFaceGraph, LiveLinkGraph, BabbleV1Graph, BabbleV2Graph):
    graph |= creator().create_graph(storage)
rename = {f"PupilDiameterCentimeters{s}": f"PupilDiameter{s}" for s in ("Left", "Right")}


def base_values(v):
    """The old code has the same units, only the names of the pupils are longer."""
    given = lambda p: v[rename.get(p.name, p.name)]
    return graph | {p: ConstantFunction(given(p)) for p in BaseParameter}


old_frames = [base_values(v) for v in values]
old_values = lambda node: [FunctionEval.eval_node(f, node) for f in old_frames]


# The order of the angles in the packets, and their places in the answer of SciPy.
ORDER = {"ifacialmocap": ("xyz", (0, 1, 2)), "meowface": ("zyx", (2, 1, 0))}


def meowface_app(name):
    """What the MeowFace app sends, not the old code: it had up and left of the head exchanged, and In and Out of the eyes.
    From the module https://github.com/Jeka8833/MeowFaceVRCFTInterface, which also has the function `toEuler` of the app."""
    looks = {"eyeLookInLeft": "EyeLookOutLeft", "eyeLookOutLeft": "EyeLookInLeft", "eyeLookInRight": "EyeLookOutRight", "eyeLookOutRight": "EyeLookInRight"}
    if name in looks:
        return [v[looks[name]] for v in values]
    result = []
    for v in values:
        i, j, k, r = v["HeadRotation"].as_quat()
        # `asin` of the app is not exact near 90 degrees.
        y = math.atan2(2 * (r * j - k * i), math.hypot(1 - 2 * (j * j + k * k), 2 * (r * k + i * j)))
        euler = {"x": math.atan2(2 * (r * i + j * k), 1 - 2 * (i * i + j * j)), "y": y, "z": math.atan2(2 * (r * k + i * j), 1 - 2 * (j * j + k * k))}
        if name == "Rotation":
            result.append([math.degrees(a) for a in euler.values()])
            continue
        axis, sign = {"headLeft": "y+", "headRight": "y-", "headUp": "x-", "headDown": "x+", "headRollLeft": "z-", "headRollRight": "z+"}[name]
        result.append(min(1.0, max(0.0, euler[axis] * (1 if sign == "+" else -1)) / 1.5707963267948966))
    return result


for protocol, nodes in (("ifacialmocap", IFacialMocapParameter), ("meowface", MeowFaceParameter), ("foxyface", FoxyFaceParameter),
                        ("livelink", LiveLinkParameter), ("babble", BabbleV1Parameter), ("babble", BabbleV2Parameter)):
    for node in nodes:
        name = getattr(node, "address", node.name)
        if protocol == "meowface" and (name.startswith(("head", "eyeLookIn", "eyeLookOut")) or name == "Rotation"):
            result = meowface_app(name)
            for k, part in enumerate(zip(*result) if name == "Rotation" else [result]):
                add(protocol, name, k, part)
            continue
        if protocol == "ifacialmocap" and node.is_rotation():
            # The old code sent our axes. ARKit has X to the own left: the same rotation with a mirrored X. The position is in metres, 1 is 0.5 m.
            source = {"headrotation": "HeadRotation", "rightEye": "EyeRotationRight", "leftEye": "EyeRotationLeft"}[name]
            mirror = lambda r: Rotation.from_quat(r.as_quat() * [1, -1, -1, 1])
            angles = [mirror(v[source]).as_euler("zxy", degrees=True) for v in values]
            for k, index in enumerate((1, 2, 0)):
                add(protocol, name, k, [a[index] for a in angles])
            continue
        if protocol == "ifacialmocap" and name.startswith("headPosition"):
            add(protocol, name, 0, [v[f"HeadPosition{name[-1]}"] * (-0.5 if name[-1] == "X" else 0.5) for v in values])
            continue
        result = old_values(node)
        if node.is_rotation():
            order, indices = ORDER[protocol]
            for k, index in enumerate(indices):
                add(protocol, name, k, [r.as_euler(order, degrees=True)[index] for r in result])
            continue
        if "MouthSmile" in node.name:  # only MouthCornerPull: with MouthCornerSlant of the old code a usual smile was 0.5
            side = "Left" if node.name.endswith(("Left", "_L")) else "Right"
            result = [v[f"MouthCornerPull{side}"] for v in values]
        if "PupilDiameterMm" in node.name:  # millimetres, the old code limited them to 1
            side = "Left" if "Left" in node.name else "Right"
            result = [10 * v[f"PupilDiameter{side}"] for v in values]
        if protocol == "livelink" and node.name in ("HeadYaw", "HeadRoll"):  # like HeadPitch, against our axes: tried in Unreal Engine
            axis = {"HeadYaw": 0, "HeadRoll": 2}[node.name]
            result = [-v["HeadRotation"].as_euler("YXZ")[axis] for v in values]
        if protocol == "foxyface" and node.name in ("HeadYaw", "HeadPitch", "HeadRoll"):  # the old code sent radians, 1 is 90 degrees
            result = [v[node.name] for v in values]
        add(protocol, name, 0, result)

# ---- The format is described in crates/blendshape-router-ffi/tests/formulas.rs, `Reader`.
text = lambda s: struct.pack("<B", len(s)) + s.encode()
out = b"BRRF" + struct.pack("<II", FRAMES, len(rows)) + b"".join(f.astype("<f4").tobytes() for f in frames)
out += b"".join(text(p) + text(n) + bytes([c]) for p, n, c, _ in rows)
out += np.array([r for *_, r in rows], "<f8").tobytes()
target = root / "crates/blendshape-router-ffi/tests/data/formulas.bin"
target.write_bytes(out)
print(len(rows), "rows,", len(out), "bytes")
