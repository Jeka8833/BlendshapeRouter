//! Formulas of a protocol. `blendshape-router-build` translates them from a TOML file at build
//! time, nothing is parsed at run time.
use crate::rotation::Rotation;
use crate::{OutputId, OutputInfo, Parameter};

/// Everything that a formula can use.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(missing_docs, reason = "described in blendshape-router-build")]
pub enum Variable {
    /// Any parameter except rotations.
    Parameter(Parameter),
    GazeLeftX,
    GazeLeftY,
    GazeRightX,
    GazeRightY,
    HeadYaw,
    HeadPitch,
    HeadRoll,
    PupilDilation,
    /// Euler angle of a rotation, in radians.
    Angle(Parameter, crate::rotation::EulerOrder, crate::rotation::Axis),
}

/// Number of parameters that are numbers. Their stable numbers are smaller than this one.
pub(crate) const NUMBERS: usize = Parameter::HeadRotation as usize;
const DERIVED: [Variable; 8] = [
    Variable::GazeLeftX,
    Variable::GazeLeftY,
    Variable::GazeRightX,
    Variable::GazeRightY,
    Variable::HeadYaw,
    Variable::HeadPitch,
    Variable::HeadRoll,
    Variable::PupilDilation,
];

impl Variable {
    /// All variables except angles.
    pub fn all() -> impl Iterator<Item = Variable> {
        let numbers = Parameter::ALL[..NUMBERS].iter().map(|p| Variable::Parameter(*p));
        numbers.chain(DERIVED)
    }

    /// Name in the formulas.
    pub fn name(self) -> String {
        match self {
            Variable::Parameter(parameter) => format!("{parameter:?}"),
            other => format!("{other:?}"),
        }
    }

    /// Smallest and largest value.
    pub fn range(self) -> (f64, f64) {
        use std::f64::consts::{FRAC_PI_2, PI};
        match self {
            Variable::Parameter(parameter) => parameter.range(),
            Variable::PupilDilation => (0.0, 1.0),
            Variable::Angle(_, order, axis) if order.axes[1] == axis => (-FRAC_PI_2, FRAC_PI_2),
            Variable::Angle(..) => (-PI, PI),
            _ => (-1.0, 1.0),
        }
    }

    /// Value when there is no data.
    pub fn neutral(self) -> f64 {
        if self == Variable::PupilDilation { 0.5 } else { 0.0 }
    }

    /// Parameters that make the value larger (`up`) or smaller.
    pub fn parameters(self, up: bool) -> Vec<Parameter> {
        use Parameter as P;
        match self {
            Variable::Parameter(P::HeadPositionX | P::HeadPositionY | P::HeadPositionZ)
            | Variable::PupilDilation
                if !up =>
            {
                self.parameters(true)
            }
            Variable::Parameter(parameter) => {
                if up {
                    vec![parameter]
                } else {
                    Vec::new()
                }
            }
            Variable::GazeLeftX => {
                vec![if up { P::EyeLookInLeft } else { P::EyeLookOutLeft }, P::EyeRotationLeft]
            }
            Variable::GazeLeftY => {
                vec![if up { P::EyeLookUpLeft } else { P::EyeLookDownLeft }, P::EyeRotationLeft]
            }
            Variable::GazeRightX => {
                vec![if up { P::EyeLookOutRight } else { P::EyeLookInRight }, P::EyeRotationRight]
            }
            Variable::GazeRightY => {
                vec![if up { P::EyeLookUpRight } else { P::EyeLookDownRight }, P::EyeRotationRight]
            }
            Variable::HeadYaw | Variable::HeadPitch | Variable::HeadRoll => vec![P::HeadRotation],
            Variable::PupilDilation => vec![P::PupilDiameterRight, P::PupilDiameterLeft],
            Variable::Angle(rotation, ..) => vec![rotation],
        }
    }

    const fn index(self) -> usize {
        match self {
            Variable::Parameter(parameter) => parameter as usize,
            Variable::GazeLeftX => NUMBERS,
            Variable::GazeLeftY => NUMBERS + 1,
            Variable::GazeRightX => NUMBERS + 2,
            Variable::GazeRightY => NUMBERS + 3,
            Variable::HeadYaw => NUMBERS + 4,
            Variable::HeadPitch => NUMBERS + 5,
            Variable::HeadRoll => NUMBERS + 6,
            Variable::PupilDilation | Variable::Angle(..) => NUMBERS + 7,
        }
    }
}

/// Values of all variables for one frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Inputs {
    values: [f64; NUMBERS + DERIVED.len()],
    /// Head, right eye, left eye: the order of the parameters.
    pub(crate) rotations: [Rotation; 3],
    /// Whether the application has given data for a parameter. The look of an eye counts as a whole.
    pub(crate) known: [bool; Parameter::ALL.len()],
}

impl Default for Inputs {
    fn default() -> Self {
        let mut inputs = Self {
            values: [0.0; NUMBERS + DERIVED.len()],
            rotations: [Rotation::IDENTITY; 3],
            known: [false; Parameter::ALL.len()],
        };
        inputs.set(Variable::PupilDilation, Variable::PupilDilation.neutral());
        inputs
    }
}

impl Inputs {
    /// Value of a variable.
    #[inline]
    pub fn get(&self, variable: Variable) -> f64 {
        match variable {
            Variable::Angle(rotation, order, axis) => {
                self.rotations[rotation as usize - NUMBERS].angle(order, axis)
            }
            other => self.values[other.index()],
        }
    }
    pub(crate) fn set(&mut self, variable: Variable, value: f64) {
        self.values[variable.index()] = value;
    }
}

/// A translated formula.
#[derive(Debug)]
pub enum Formula {
    /// `constant + sum(factor * variable)`. The solver works with this kind.
    Linear {
        /// Value without data.
        constant: f64,
        /// Factors, never 0, and variables.
        terms: &'static [(f64, Variable)],
    },
    /// Everything else.
    Function {
        /// The formula.
        calculate: fn(&Inputs) -> f64,
        /// What it uses.
        variables: &'static [Variable],
    },
}

impl Formula {
    /// Calculates the value.
    pub fn value(&self, inputs: &Inputs) -> f64 {
        match self {
            Formula::Linear { constant, terms } => {
                terms.iter().fold(*constant, |sum, (factor, v)| sum + factor * inputs.get(*v))
            }
            Formula::Function { calculate, .. } => calculate(inputs),
        }
    }

    /// What the formula uses.
    pub(crate) fn variables(&self) -> Vec<Variable> {
        match self {
            Formula::Linear { terms, .. } => terms.iter().map(|t| t.1).collect(),
            Formula::Function { variables, .. } => variables.to_vec(),
        }
    }
}

/// One output of a protocol.
#[derive(Debug)]
#[allow(missing_docs, reason = "described in blendshape-router-build")]
pub struct OutputFormula {
    pub number: i32,
    pub name: &'static str,
    pub minimum: f64,
    pub maximum: f64,
    pub upper: &'static [Parameter],
    pub lower: &'static [Parameter],
    /// One formula per number that the output sends. A rotation has several. Empty: the output
    /// exists only in the binary form.
    pub values: &'static [Formula],
    /// The other formula of the binary form, only for a few old parameters of VRChat.
    pub binary: Option<Formula>,
}

/// The formulas of all outputs of a protocol, made from a TOML file by `blendshape-router-build`.
#[derive(Debug)]
pub struct Formulas {
    outputs: &'static [OutputFormula],
}

impl Formulas {
    /// Only for the generated code. `outputs` are ordered by number.
    #[doc(hidden)]
    pub const fn new(outputs: &'static [OutputFormula]) -> Self {
        Self { outputs }
    }
    /// Only for the protocol crates of this project.
    #[doc(hidden)]
    pub fn outputs(&self) -> &'static [OutputFormula] {
        self.outputs
    }
    /// Only for the protocol crates of this project.
    #[doc(hidden)]
    pub fn find(&self, output: OutputId) -> Option<&'static OutputFormula> {
        let index = self.outputs.binary_search_by_key(&output.number(), |o| o.number).ok()?;
        self.outputs.get(index)
    }
    /// Describes an output: its name, range and the shapes in each half.
    pub fn info(&self, output: OutputId) -> Option<OutputInfo> {
        let found = self.find(output)?;
        let formula = found.values.first().or(found.binary.as_ref())?;
        Some(OutputInfo {
            output,
            name: found.name.into(),
            minimum: found.minimum as f32,
            maximum: found.maximum as f32,
            neutral: formula.value(&Inputs::default()) as f32,
            upper: found.upper.to_vec(),
            lower: found.lower.to_vec(),
        })
    }
}
