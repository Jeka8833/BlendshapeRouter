"""Turns the shape matrices of the project unified_expressions_example into the compact files of blendshape-router-core.

Needed only when the model changes. The result is in the repository. Needs numpy.
Usage: python tools/convert_matrices.py <folder with face_custom.npz and tongue_vrcft.npz>

The solver needs only the products of the columns of R = SVt, so the file has the matrix K = R^T * R:
|R*x| = sqrt(x^T * K * x). For the variables C the solver needs C^T*K*C and C^T*K, these are sums of elements of K.

Format 1, little endian: "BRMX", u32 format, u32 count, count * u16 numbers of `Parameter`,
then the upper triangle of K by rows, count * (count + 1) / 2 * f64.
"""
import pathlib
import re
import struct
import sys
from fractions import Fraction

import numpy as np

FORMAT = 1
source = pathlib.Path(sys.argv[1])
core = pathlib.Path(__file__).parent.parent / "crates/blendshape-router-core"
numbers = {n: int(i) for n, i in re.findall(r"^    ([A-Z]\w+) = (\d+),", (core / "src/parameter.rs").read_text("utf-8"), re.M)}

for name in ("face_custom", "tongue_vrcft"):
    data = np.load(source / f"{name}.npz", allow_pickle=False)
    matrix, shapes = data["SVt"], [str(n) for n in data["names"]]
    count = len(shapes)
    assert matrix.shape == (count, count) and matrix.dtype == np.float64 and np.isfinite(matrix).all()
    assert len(set(shapes)) == count and all(s in numbers for s in shapes), "unknown or repeated shape"
    # Exact products, rounded once: better than a product in f64.
    columns = [[Fraction(float(v)) for v in matrix[:, k]] for k in range(count)]
    upper = [float(sum(a * b for a, b in zip(columns[i], columns[j]))) for i in range(count) for j in range(i, count)]
    result = b"BRMX" + struct.pack(f"<II{count}H{len(upper)}d", FORMAT, count, *(numbers[s] for s in shapes), *upper)
    (core / f"data/{name}.bin").write_bytes(result)
    print(name, count, "shapes,", len(result), "bytes")
