//! Ready steps of a chain, except the One Euro filters.
use crate::chain::{Step, invalid};
use crate::rotation::Rotation;
use crate::{Quaternion, Result, Timestamp};
use std::f64::consts::PI;

/// Activation by three points: `minimum` gives -1, `neutral` gives 0, `maximum` gives 1. The lines
/// between them are straight, and outside of them the result stays -1 or 1.
///
/// The lower side works only for parameters with a sign, for example `HeadPositionX`. For the others
/// everything below `neutral` gives 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Calibration {
    minimum: f64,
    neutral: f64,
    maximum: f64,
}

impl Calibration {
    /// Requires `minimum <= neutral < maximum`. If the first two are equal, there is no lower side.
    pub fn new(minimum: f64, neutral: f64, maximum: f64) -> Result<Self> {
        if !(minimum.is_finite() && maximum.is_finite() && minimum <= neutral && neutral < maximum)
        {
            return invalid("calibration needs minimum <= neutral < maximum");
        }
        Ok(Self { minimum, neutral, maximum })
    }
    /// The same without the lower side.
    pub(crate) fn upper(self) -> Self {
        Self { minimum: self.neutral, ..self }
    }
}

impl Step<f64> for Calibration {
    fn apply(&mut self, value: f64, _time: Timestamp) -> f64 {
        let distance = value - self.neutral;
        if distance >= 0.0 {
            (distance / (self.maximum - self.neutral)).min(1.0)
        } else if self.minimum < self.neutral {
            (distance / (self.neutral - self.minimum)).max(-1.0)
        } else {
            0.0
        }
    }
}

/// Monotonic curve through points. It can be a dead zone, a gain, a power or an S-curve.
#[derive(Clone, Debug, PartialEq)]
pub struct Curve {
    points: Vec<(f64, f64)>,
}

impl Curve {
    /// At least two points `(input, output)`. Inputs grow, outputs never go back. Between the points
    /// the line is straight, outside of them the output of the last point stays.
    pub fn new(points: &[(f64, f64)]) -> Result<Self> {
        let finite = points.iter().all(|p| p.0.is_finite() && p.1.is_finite());
        let grows = points.windows(2).all(|w| w[0].0 < w[1].0);
        let up = points.windows(2).all(|w| w[0].1 <= w[1].1);
        let down = points.windows(2).all(|w| w[0].1 >= w[1].1);
        if points.len() < 2 || !finite || !grows || !(up || down) {
            return invalid(
                "a curve needs two or more points with growing inputs and monotonic outputs",
            );
        }
        Ok(Self { points: points.to_vec() })
    }
}

impl Step<f64> for Curve {
    fn apply(&mut self, value: f64, _time: Timestamp) -> f64 {
        // `new` guarantees two points.
        let next = self.points.partition_point(|p| p.0 <= value);
        if next == 0 {
            return self.points[0].1;
        }
        let (a, Some(b)) = (self.points[next - 1], self.points.get(next)) else {
            return self.points[next - 1].1;
        };
        a.1 + (value - a.0) / (b.0 - a.0) * (b.1 - a.1)
    }
}

/// Removes small trembling and keeps fast movement, for example a blink.
///
/// The strength does not depend on the time between frames: it was tuned for 60 frames per second.
/// With more frames per second it smooths a shorter time. For the best result give it to all shapes of
/// the face. The eyelids can stay without it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoiseFilter {
    threshold: f64,
    last: Option<f64>,
}

impl NoiseFilter {
    /// `threshold` is 1.5 to 2 times the noise level.
    pub fn new(threshold: f64) -> Result<Self> {
        if !(threshold.is_finite() && threshold > 0.0) {
            return invalid("the threshold must be above 0");
        }
        Ok(Self { threshold, last: None })
    }
}

impl Step<f64> for NoiseFilter {
    fn apply(&mut self, value: f64, _time: Timestamp) -> f64 {
        let last = self.last.unwrap_or(value);
        let square = (value - last).powi(2);
        let part = (square / (square + self.threshold.powi(2))).max(0.1);
        *self.last.insert(last + (value - last) * part)
    }
    fn reset(&mut self) {
        self.last = None;
    }
}

/// Activation for rotations: a neutral rotation and a gain of the angle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RotationCalibration {
    neutral: Rotation,
    gain: f64,
}

impl RotationCalibration {
    /// `neutral` becomes "no rotation", the remaining angle is multiplied by `gain`, up to 180
    /// degrees.
    pub fn new(neutral: Quaternion, gain: f64) -> Result<Self> {
        match Rotation::new(neutral) {
            Some(neutral) if gain.is_finite() => Ok(Self { neutral, gain }),
            _ => invalid("the neutral rotation or the gain is not valid"),
        }
    }
}

impl Step<Quaternion> for RotationCalibration {
    fn apply(&mut self, value: Quaternion, _time: Timestamp) -> Quaternion {
        let Some(rotation) = Rotation::new(value) else { return value };
        let turn = self.neutral.inverse().then_inner(rotation).to_vector();
        let angle = turn.iter().map(|v| v * v).sum::<f64>().sqrt();
        // More than half a turn would come out on the other side.
        let gain =
            if angle * self.gain.abs() > PI { PI / angle * self.gain.signum() } else { self.gain };
        Rotation::from_vector(turn.map(|v| v * gain)).into()
    }
}
