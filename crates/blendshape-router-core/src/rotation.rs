//! Rotations inside the library: `f64`, always normalized.
use crate::Quaternion;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// An axis of rotation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(missing_docs, reason = "clear")]
pub enum Axis {
    X = 0,
    Y = 1,
    Z = 2,
}

/// Order of three different axes for Euler angles, with the meaning of SciPy: small letters
/// (`zxy`) are extrinsic, the axes do not move; capital letters (`YXZ`) are intrinsic.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EulerOrder {
    /// The axes in the written order.
    pub axes: [Axis; 3],
    /// Capital letters.
    pub intrinsic: bool,
}

/// A normalized quaternion: x, y, z, w.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Rotation(pub(crate) [f64; 4]);

impl Rotation {
    pub(crate) const IDENTITY: Self = Self([0.0, 0.0, 0.0, 1.0]);

    /// `None` if it cannot be normalized.
    pub(crate) fn new(q: Quaternion) -> Option<Self> {
        Self::normalized([q.x, q.y, q.z, q.w].map(f64::from))
    }

    fn normalized(q: [f64; 4]) -> Option<Self> {
        let length = q.iter().map(|v| v * v).sum::<f64>().sqrt();
        (length.is_finite() && length > 1e-6).then(|| Self(q.map(|v| v / length)))
    }

    pub(crate) fn inverse(self) -> Self {
        let [x, y, z, w] = self.0;
        Self([-x, -y, -z, w])
    }

    /// `self * inner`: first `inner`, then `self`. In other words, `inner` is around the axes that are
    /// already turned by `self`.
    pub(crate) fn then_inner(self, inner: Self) -> Self {
        let ([x, y, z, w], [a, b, c, d]) = (self.0, inner.0);
        let product = [
            w * a + x * d + y * c - z * b,
            w * b - x * c + y * d + z * a,
            w * c + x * b - y * a + z * d,
            w * d - x * a - y * b - z * c,
        ];
        // Normalized again, so rounding errors do not grow in a filter.
        Self::normalized(product).unwrap_or(Self::IDENTITY)
    }

    /// The axis multiplied by the angle in radians, from 0 to 180 degrees.
    pub(crate) fn to_vector(self) -> [f64; 3] {
        let [x, y, z, w] = self.0;
        let sine = (x * x + y * y + z * z).sqrt();
        // `q` and `-q` are the same rotation, the one with the shorter turn is taken.
        let scale = if sine < 1e-12 { 2.0 } else { 2.0 * sine.atan2(w.abs()) / sine };
        [x, y, z].map(|v| v * scale * if w < 0.0 { -1.0 } else { 1.0 })
    }

    /// The opposite of `to_vector`.
    pub(crate) fn from_vector(vector: [f64; 3]) -> Self {
        let angle = vector.iter().map(|v| v * v).sum::<f64>().sqrt();
        let scale = if angle < 1e-12 { 0.5 } else { (angle / 2.0).sin() / angle };
        let [x, y, z] = vector.map(|v| v * scale);
        Self::normalized([x, y, z, (angle / 2.0).cos()]).unwrap_or(Self::IDENTITY)
    }

    /// Shortest turn of the axis Z in the direction (x/2, y/2, ...). `x` and `y` are from -1 to 1.
    pub(crate) fn from_gaze([x, y]: [f64; 2]) -> Self {
        let (dx, dy) = (x / 2.0, y / 2.0);
        let dz = (1.0 - dx * dx - dy * dy).sqrt();
        // The shortest turn of (0, 0, 1) to d is (cross, 1 + dot), normalized.
        Self::normalized([-dy, dx, 0.0, 1.0 + dz]).unwrap_or(Self::IDENTITY)
    }

    /// Where the eye looks: X and Y of the turned vector (0, 0, 2), from -1 to 1.
    pub(crate) fn gaze(self) -> [f64; 2] {
        let [x, y, z, w] = self.0;
        [4.0 * (x * z + w * y), 4.0 * (y * z - w * x)].map(|v| v.clamp(-1.0, 1.0))
    }

    /// One of the three Euler angles in radians, the same as `Rotation.as_euler` of SciPy.
    pub(crate) fn angle(self, order: EulerOrder, axis: Axis) -> f64 {
        const GIMBAL_LOCK: f64 = 1e-7;
        let mut axes = order.axes.map(|a| a as usize);
        if order.intrinsic {
            axes.reverse();
        }
        let ([i, j, k], q, axis) = (axes, self.0, axis as usize);
        let sign = if (i + 1) % 3 == j { 1.0 } else { -1.0 };
        let (a, b) = (q[3] - q[j], q[i] + q[k] * sign);
        let (c, d) = (q[j] + q[3], q[k] * sign - q[i]);
        let middle = 2.0 * c.hypot(d).atan2(a.hypot(b));
        if axis == j {
            return wrap(middle - FRAC_PI_2);
        }
        let (half_sum, half_difference) = (b.atan2(a), d.atan2(c));
        let lock = middle <= GIMBAL_LOCK || (middle - PI).abs() <= GIMBAL_LOCK;
        let angle = if !lock {
            if axis == i { half_sum - half_difference } else { half_sum + half_difference }
        } else if axis != order.axes[0] as usize {
            0.0
        } else if middle <= GIMBAL_LOCK {
            2.0 * half_sum
        } else if order.intrinsic {
            2.0 * half_difference
        } else {
            -2.0 * half_difference
        };
        wrap(if axis == k { angle * sign } else { angle })
    }
}

impl From<Rotation> for Quaternion {
    fn from(rotation: Rotation) -> Self {
        let [x, y, z, w] = rotation.0.map(|v| v as f32);
        Self::new(x, y, z, w)
    }
}

fn wrap(angle: f64) -> f64 {
    if angle < -PI {
        angle + TAU
    } else if angle > PI {
        angle - TAU
    } else {
        angle
    }
}
