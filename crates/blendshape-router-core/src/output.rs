use crate::Parameter;

/// Stable number of one value that a protocol can send, for example `v2/JawOpen`.
///
/// Every protocol crate has its own enum that converts into this type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OutputId(i32);

impl OutputId {
    /// From the stable number.
    pub const fn new(number: i32) -> Self {
        Self(number)
    }
    /// The stable number.
    pub const fn number(self) -> i32 {
        self.0
    }
}

/// Description of an output.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct OutputInfo {
    /// The output.
    pub output: OutputId,
    /// Name in the protocol, for example `v2/JawOpen`.
    pub name: String,
    /// Smallest value.
    pub minimum: f32,
    /// Largest value.
    pub maximum: f32,
    /// Value of a neutral face. The upper half is above it, the lower half is below it.
    pub neutral: f32,
    /// Shapes that move the value up. Empty: there is no upper half.
    pub upper: Vec<Parameter>,
    /// Shapes that move the value down. Empty: there is no lower half.
    pub lower: Vec<Parameter>,
}
