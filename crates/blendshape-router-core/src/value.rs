use crate::rotation::Rotation;
use crate::{Error, ErrorCode, Result};

/// Rotation. Order of the components: x, y, z, w.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quaternion {
    /// X component.
    pub x: f32,
    /// Y component.
    pub y: f32,
    /// Z component.
    pub z: f32,
    /// W component, the scalar part.
    pub w: f32,
}

impl Quaternion {
    /// No rotation.
    pub const IDENTITY: Self = Self { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
    /// Creates a rotation. It is normalized when it is used.
    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }
}

/// Turns a gaze (`x` right, `y` up, both -1 to 1) into an eye rotation. Exact inverse of the way
/// the library reads the gaze from a rotation.
pub fn gaze_to_quaternion(x: f32, y: f32) -> Result<Quaternion> {
    if !(-1.0..=1.0).contains(&x) || !(-1.0..=1.0).contains(&y) {
        return Err(Error::new(ErrorCode::InvalidArgument, "gaze must be from -1 to 1"));
    }
    Ok(Rotation::from_gaze([x, y].map(f64::from)).into())
}
