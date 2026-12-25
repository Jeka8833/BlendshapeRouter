//! Translates the formulas of a protocol into Rust. Used only in build scripts, nothing of it
//! gets into a ready program.
//!
//! ```no_run
//! // build.rs
//! blendshape_router_build::compile("formulas/my_protocol.toml");
//! ```
//! ```ignore
//! // src/lib.rs: the enum from the file, here `MyOutput`
//! include!(concat!(env!("OUT_DIR"), "/my_protocol.rs"));
//! let setup = Setup::new(protocol, address, delivery).with_formulas(MyOutput::formulas());
//! ```
//!
//! # The file
//!
//! ```toml
//! format = 1                      # version of this format
//! enum = "MyOutput"               # name of the Rust enum
//! prefix = "My"                   # beginning of the names in the common enum of C#, Java and Python
//! about = "Outputs of my program."
//!
//! [helpers]                       # optional, parts that are used several times
//! Smile = "(MouthCornerPullLeft + MouthCornerPullRight) / 2"
//!
//! [outputs]
//! MouthOpen = { number = 10000, name = "mouth_open", formula = "max(0, JawOpen - MouthClosed)" }
//! MouthX = { number = 10001, formula = "MouthUpperRight - MouthUpperLeft", range = [-1, 1] }
//! SmileValue = { number = 10002, formula = "Smile" }
//! Head = { number = 10003, formula = ["angle(HeadRotation, YXZ, Y)", "angle(HeadRotation, YXZ, X)"], range = ["-pi", "pi"] }
//! ```
//!
//! - `number`: stable and public. Never change it or use it again. Own protocols start at 10000.
//! - `name`: name in the protocol. Without it the name in the enum.
//! - `formula`: one, or a list if the output sends several numbers. `binary`: another one for the binary form of
//!   VRChat.
//! - `range`: smallest and largest value, `[0, 1]` if it is absent. The build checks it.
//!
//! # What a formula can use
//!
//! - Numbers, `pi`, `+ - * /`, brackets, `min(a, b, ...)`, `max(a, b, ...)`, `pow(base, exponent)`.
//! - `select(a > b, x, y)`: `x` if the comparison is true, otherwise `y`. A comparison alone gives 1 or 0.
//! - Helpers of the same file. Other outputs cannot be used: the solver changes them.
//! - All numbers of `Parameter`.
//! - `GazeLeftX`, `GazeLeftY`, `GazeRightX`, `GazeRightY`: -1 to 1, + is right and up, 30 degrees is 1.
//! - `HeadYaw`, `HeadPitch`, `HeadRoll`: `zxy` angles, 90 degrees are 1, limited to -1 to 1.
//! - `PupilDilation`: the diameter between the smallest and the largest one seen so far, 0.5 at the start.
//! - `angle(rotation, order, axis)`: Euler angle in radians as in SciPy, `zxy` is extrinsic, `YXZ` intrinsic.
//!   Rotations: `HeadRotation`, `EyeRotationLeft`, `EyeRotationRight`.
//!
//! The eyes are completed before the formulas: a rotation gives the gaze and `EyeLook*`, and without a rotation
//! `EyeLook*` give the gaze and the rotation.
//!
//! # What the build finds out
//!
//! Linear formulas are stored as a constant and factors, only they can take part in the solver. A shape is in the
//! upper half of an output if it can raise the value above the neutral one, and in the lower half if it can bring
//! it below.

mod expression;
mod protocol;
#[cfg(test)]
mod tests;

#[doc(hidden)]
pub use protocol::{Output, Protocol};

use expression::{Expression, variable_in_rust};
use std::fmt::Write;
use std::path::{Path, PathBuf};

/// Checks the TOML file and writes `<name>.rs` into `OUT_DIR`. A mistake in the file stops the build
/// with a message that has the file, the line and the reason.
///
/// Call it from a build script.
pub fn compile(path: impl AsRef<Path>) {
    let path = path.as_ref();
    println!("cargo::rerun-if-changed={}", path.display());
    if let Err(error) = translate(path) {
        println!("cargo::error={}:{error}", path.display());
    }
}

fn translate(path: &Path) -> Result<(), String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!(" {e}"))?;
    let code = generate(&Protocol::read(&text)?);
    let folder = std::env::var_os("OUT_DIR").ok_or(" `compile` works only in a build script")?;
    let name = path.file_stem().ok_or(" a file name is expected")?;
    let target = PathBuf::from(folder).join(name).with_extension("rs");
    std::fs::write(&target, code).map_err(|e| format!(" {}: {e}", target.display()))
}

/// The Rust code: an enum and its formulas.
#[doc(hidden)]
pub fn generate(protocol: &Protocol) -> String {
    let Protocol { enumeration: name, about, .. } = protocol;
    let (mut variants, mut formulas) = (String::new(), String::new());
    for output in &protocol.outputs {
        let Output { number, identifier, name, range: (minimum, maximum), .. } = output;
        // Writing into a string cannot fail.
        let _ = write!(variants, "    /// `{name}`.\n    {identifier} = {number},\n");
        let shapes = |list: &[blendshape_router_core::Parameter]| {
            list.iter().map(|p| format!("Parameter::{p:?}")).collect::<Vec<_>>().join(", ")
        };
        let values: Vec<_> = output.formulas.iter().map(formula).collect();
        let binary =
            output.binary.as_ref().map_or("None".into(), |b| format!("Some({})", formula(b)));
        let _ = write!(
            formulas,
            "            OutputFormula {{\n                number: {number},\n                name: {name:?},\n                \
             minimum: {minimum:?},\n                maximum: {maximum:?},\n                upper: &[{}],\n                \
             lower: &[{}],\n                values: &[{}],\n                binary: {binary},\n            }},\n",
            shapes(&output.upper),
            shapes(&output.lower),
            values.join(", "),
        );
    }
    format!(
        "// Made by blendshape-router-build. Numbers are part of the public API.
/// {about}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[repr(i32)]
pub enum {name} {{
{variants}}}

impl From<{name}> for ::blendshape_router_core::OutputId {{
    fn from(output: {name}) -> Self {{
        Self::new(output as i32)
    }}
}}

impl {name} {{
    /// The outputs and their formulas, for `Setup::with_formulas`.
    #[allow(clippy::all, clippy::pedantic, unused_parens, unused_imports)]
    pub fn formulas() -> &'static ::blendshape_router_core::Formulas {{
        use ::blendshape_router_core::{{Formulas, Parameter}};
        use ::blendshape_router_core::internal::{{Axis, EulerOrder, Formula, OutputFormula, Variable}};
        static FORMULAS: Formulas = Formulas::new(&[
{formulas}        ]);
        &FORMULAS
    }}
}}
"
    )
}

fn formula(expression: &Expression) -> String {
    if let Some(linear) = expression.linear() {
        let term = |t: &(f64, _)| format!("({:?}, {})", t.0, variable_in_rust(t.1));
        let terms = linear.terms.iter().map(term).collect::<Vec<_>>().join(", ");
        return format!("Formula::Linear {{ constant: {:?}, terms: &[{terms}] }}", linear.constant);
    }
    let code = expression.rust();
    let number = if expression.is_condition() { format!("f64::from({code})") } else { code };
    let mut variables = Vec::new();
    expression.variables(&mut variables);
    let variables = variables.into_iter().map(variable_in_rust).collect::<Vec<_>>().join(", ");
    format!("Formula::Function {{ calculate: |v| {number}, variables: &[{variables}] }}")
}
