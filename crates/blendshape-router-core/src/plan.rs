//! Decides which outputs are variables of the solver. A variable is a group of shapes that move together, a
//! signed output has two. Every shape belongs to at most one variable. What is disabled is either imitated by
//! the other outputs or taken out of the target.
use crate::formula::{Formula, Formulas, Inputs, OutputFormula, Variable};
use crate::matrix::{FACE, ShapeMatrix, TONGUE};
use crate::{
    ConnectionConfig, DisableMode, Error, ErrorCode, OutputId, OutputPart, Parameter, Result,
    SolverMode,
};

/// An output that the receiver takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Selected {
    /// The output.
    pub output: OutputId,
    /// The ordinary form.
    pub value: bool,
    /// The binary form, only for VRChat. Without an own formula it is the ordinary number.
    pub binary: bool,
}

/// How one number is calculated.
#[derive(Debug)]
pub(crate) enum Source {
    /// `constant + sum(factor * variable)`. `solved`: the shapes are the answer of the solver.
    Linear { constant: f64, terms: Vec<(f64, Variable)>, solved: bool },
    /// From the input.
    Function(fn(&Inputs) -> f64),
}

/// One number to send.
#[derive(Debug)]
pub(crate) struct Channel {
    pub(crate) output: OutputId,
    /// Made by the own formula of the binary form.
    pub(crate) binary: bool,
    pub(crate) source: Source,
    /// Limits. A disabled half ends at the neutral value.
    pub(crate) limits: (f64, f64),
    pub(crate) neutral: f64,
}

/// The task of the solver for one mesh. Shapes are numbers of rows of the matrix.
#[derive(Debug)]
pub(crate) struct MeshPlan {
    pub(crate) matrix: &'static ShapeMatrix,
    /// Shapes that every variable moves. No shape is in two variables.
    pub(crate) variables: Vec<Vec<usize>>,
    /// Shapes whose movement must not be imitated by others.
    pub(crate) removed: Vec<bool>,
    /// Two halves of one output: one number cannot send both at once.
    pub(crate) pairs: Vec<[usize; 2]>,
}

/// What a connection calculates in every frame.
#[derive(Debug)]
pub(crate) struct Plan {
    pub(crate) channels: Vec<Channel>,
    /// Face and tongue. Empty for `SolverMode::Graph`.
    pub(crate) meshes: Vec<MeshPlan>,
}

/// Modes of the disabled halves: upper, lower.
type Halves = [Option<DisableMode>; 2];

/// Which halves of the output are disabled.
fn halves(config: &ConnectionConfig, output: OutputId) -> Halves {
    let mut halves = [None; 2];
    for disabled in config.disabled().iter().filter(|d| d.output == output) {
        let mode = Some(disabled.mode);
        match disabled.part {
            OutputPart::Whole => halves = [mode; 2],
            OutputPart::Upper => halves[0] = mode,
            OutputPart::Lower => halves[1] = mode,
        }
    }
    halves
}

/// Checks that the settings fit the outputs.
pub(crate) fn check(formulas: &Formulas, config: &ConnectionConfig) -> Result<()> {
    let find = |output: OutputId| {
        formulas.find(output).ok_or_else(|| {
            let number = output.number();
            let message = format!("the protocol has no output with the number {number}");
            Error::new(ErrorCode::NotFound, message)
        })
    };
    for enabled in config.enabled() {
        find(*enabled)?;
    }
    for disabled in config.disabled() {
        let output = find(disabled.output)?;
        if disabled.part != OutputPart::Whole
            && (output.upper.is_empty() || output.lower.is_empty())
        {
            let message = format!("`{}` has only one side, disable the whole output", output.name);
            return Err(Error::new(ErrorCode::Unsupported, message));
        }
    }
    Ok(())
}

/// An enabled output that can take part in the solver.
struct Candidate {
    name: &'static str,
    /// Mesh of the shapes.
    mesh: usize,
    /// Shapes of the enabled halves: upper, lower.
    groups: [Vec<usize>; 2],
}

impl Plan {
    pub(crate) fn new(
        formulas: &Formulas,
        selected: &[Selected],
        config: &ConnectionConfig,
    ) -> Result<Self> {
        check(formulas, config)?;
        let matrices = [&*FACE, &*TONGUE];
        // The solver would close the eyelids to imitate a look down. Protocols that send the gaze by
        // itself take these shapes from the input.
        let separate_gaze = formulas.outputs().iter().any(uses_gaze);
        let place = |variable: &Variable| {
            let Variable::Parameter(shape) = variable else { return None };
            if separate_gaze && is_eye_look(*shape) {
                return None;
            }
            matrices.iter().enumerate().find_map(|(mesh, m)| Some((mesh, m.row(*shape)?)))
        };
        let solve = config.mode() != SolverMode::Graph;

        let mut channels = Vec::new();
        let mut candidates = Vec::new();
        // Shapes that are sent only by formulas from the input or that the user has removed.
        let mut hidden: Vec<Variable> = Vec::new();
        for selected in selected {
            let output = formulas
                .find(selected.output)
                .ok_or_else(|| Error::new(ErrorCode::NotFound, "no such output"))?;
            let halves = halves(config, selected.output);
            if halves.iter().all(Option::is_some) {
                continue;
            }
            let binary = output.binary.as_ref().filter(|_| selected.binary);
            let value = selected.value || selected.binary && binary.is_none();
            for formula in if value { output.values } else { &[] } {
                let candidate = candidate(output.name, formula, halves, &place);
                let solved = solve && output.values.len() == 1 && candidate.is_some();
                if solved {
                    candidates.extend(candidate);
                } else {
                    hidden.extend(formula.variables());
                }
                channels.push(channel(output, formula, halves, solved, false));
            }
            if let Some(formula) = binary {
                hidden.extend(formula.variables());
                channels.push(channel(output, formula, halves, false, true));
            }
        }
        for disabled in config.disabled() {
            if let Some(output) = formulas.find(disabled.output) {
                hide_removed(output, halves(config, disabled.output), &mut hidden);
            }
        }

        let mut meshes = Vec::new();
        if solve {
            meshes = matrices.map(MeshPlan::new).into();
            // First the outputs that move few shapes at once: a direct output keeps its shape, and a composite
            // one takes only what is left. The largest side counts first: `v2/EyeLidLeft` closes one eye or
            // opens it wide, so it goes before `v2/EyeClosed`, which closes both.
            candidates.sort_by_key(|c: &Candidate| {
                let sizes = || c.groups.iter().map(Vec::len);
                (sizes().max(), sizes().sum::<usize>(), c.name)
            });
            for candidate in candidates {
                let mesh: &mut MeshPlan = &mut meshes[candidate.mesh];
                let new = candidate.groups.map(|group| {
                    let taken = |s: &usize| mesh.variables.iter().any(|v| v.contains(s));
                    let left: Vec<_> = group.into_iter().filter(|s| !taken(s)).collect();
                    (!left.is_empty()).then(|| {
                        mesh.variables.push(left);
                        mesh.variables.len() - 1
                    })
                });
                if let [Some(upper), Some(lower)] = new {
                    mesh.pairs.push([upper, lower]);
                }
            }
            for (mesh, row) in hidden.iter().filter_map(place) {
                let mesh = &mut meshes[mesh];
                mesh.removed[row] = !mesh.variables.iter().any(|v| v.contains(&row));
            }
            for (row, shape) in FACE.shapes.iter().enumerate() {
                if separate_gaze && is_eye_look(*shape) {
                    meshes[0].removed[row] = true;
                }
            }
        }
        Ok(Self { channels, meshes })
    }
}

/// `None` if the formula cannot take part in the solver.
fn candidate(
    name: &'static str,
    formula: &Formula,
    halves: Halves,
    place: &impl Fn(&Variable) -> Option<(usize, usize)>,
) -> Option<Candidate> {
    let Formula::Linear { terms, .. } = formula else { return None };
    let (mesh, _) = place(&terms.first()?.1)?;
    let mut groups = [Vec::new(), Vec::new()];
    for (factor, variable) in *terms {
        let (_, row) = place(variable).filter(|p| p.0 == mesh)?;
        let half = usize::from(*factor < 0.0);
        if halves[half].is_none() {
            groups[half].push(row);
        }
    }
    Some(Candidate { name, mesh, groups })
}

fn channel(
    output: &OutputFormula,
    formula: &Formula,
    halves: Halves,
    solved: bool,
    binary: bool,
) -> Channel {
    let source = match formula {
        Formula::Linear { constant, terms } => {
            // The shapes of a disabled half are always 0, even if another output sends them.
            let enabled = |(factor, variable): &&(f64, Variable)| {
                variable.range().0 < 0.0 || halves[usize::from(*factor < 0.0)].is_none()
            };
            let terms = terms.iter().filter(enabled).copied().collect();
            Source::Linear { constant: *constant, terms, solved }
        }
        Formula::Function { calculate, .. } => Source::Function(*calculate),
    };
    let neutral = formula.value(&Inputs::default());
    let limits = (
        if halves[1].is_some() { neutral } else { output.minimum },
        if halves[0].is_some() { neutral } else { output.maximum },
    );
    Channel { output: OutputId::new(output.number), binary, source, limits, neutral }
}

/// Adds the shapes of the halves that are disabled together with their movement.
fn hide_removed(output: &OutputFormula, halves: Halves, hidden: &mut Vec<Variable>) {
    for (mode, shapes) in halves.iter().zip([output.upper, output.lower]) {
        if *mode == Some(DisableMode::Remove) {
            hidden.extend(shapes.iter().map(|p| Variable::Parameter(*p)));
        }
    }
    if halves == [Some(DisableMode::Remove); 2] {
        // Also the shapes that are in no half, because they only weaken others.
        hidden.extend(output.values.iter().chain(&output.binary).flat_map(Formula::variables));
    }
}

fn uses_gaze(output: &OutputFormula) -> bool {
    let formulas = output.values.iter().chain(&output.binary);
    formulas.flat_map(Formula::variables).any(|variable| {
        matches!(
            variable,
            Variable::GazeLeftX
                | Variable::GazeLeftY
                | Variable::GazeRightX
                | Variable::GazeRightY
                | Variable::Angle(Parameter::EyeRotationLeft | Parameter::EyeRotationRight, ..)
        )
    })
}

fn is_eye_look(shape: Parameter) -> bool {
    (Parameter::EyeLookUpRight..=Parameter::EyeLookOutLeft).contains(&shape)
}

impl MeshPlan {
    fn new(matrix: &'static ShapeMatrix) -> Self {
        let removed = vec![false; matrix.shapes.len()];
        Self { matrix, variables: Vec::new(), removed, pairs: Vec::new() }
    }

    /// `H = C^T * K * C` and `G = C^T * K` by columns. The columns of `C` are 0 and 1, so these are
    /// sums of elements of `K`.
    pub(crate) fn matrices(&self) -> (Vec<f64>, Vec<f64>) {
        let shapes = self.matrix.shapes.len();
        let sum = |a: &[usize], column: &[f64]| a.iter().map(|row| column[*row]).sum::<f64>();
        let columns = self.matrix.products.chunks_exact(shapes);
        let g: Vec<f64> =
            columns.flat_map(|column| self.variables.iter().map(move |v| sum(v, column))).collect();
        let rows: Vec<&[f64]> = g.chunks_exact(self.variables.len().max(1)).collect();
        let h = self.variables.iter().flat_map(|b| {
            let rows = &rows;
            (0..self.variables.len()).map(move |a| b.iter().map(|row| rows[*row][a]).sum::<f64>())
        });
        (h.collect(), g)
    }
}
