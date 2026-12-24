//! Calculates the numbers of one connection for one frame: solver, formulas, disabled halves.
use crate::formula::{Formulas, Inputs, Variable};
use crate::plan::{MeshPlan, Plan, Selected, Source};
use crate::solver::Solver;
use crate::{ConnectionConfig, OutputId, Result, SolverMode, Timestamp};

/// The calculation of one connection. It remembers the last frame, so every connection has its own.
/// After `new` nothing is allocated.
#[derive(Debug)]
pub struct Calculator {
    plan: Plan,
    meshes: Vec<Mesh>,
    mode: SolverMode,
    gain: f64,
    drift: f64,
    last_time: Option<Timestamp>,
    /// The input, where the solved shapes are replaced by the answer.
    pose: Inputs,
    values: Vec<f32>,
    failures: u64,
}

impl Calculator {
    /// `selected` are the outputs that the receiver takes. The disabled ones are taken from `config`.
    pub fn new(
        formulas: &Formulas,
        selected: &[Selected],
        config: &ConnectionConfig,
    ) -> Result<Self> {
        let mut plan = Plan::new(formulas, selected, config)?;
        let meshes = plan.meshes.drain(..).filter(|m| !m.variables.is_empty()).map(Mesh::new);
        Ok(Self {
            meshes: meshes.collect(),
            values: vec![0.0; plan.channels.len()],
            plan,
            mode: config.mode(),
            gain: config.gain(),
            drift: config.drift(),
            last_time: None,
            pose: Inputs::default(),
            failures: 0,
        })
    }

    /// Changes the smoothing from the next frame on, without a new calculator.
    pub fn set_smoothing(&mut self, gain: f64, drift: f64) {
        (self.gain, self.drift) = (gain, drift);
    }

    /// The outputs of [`Calculator::values`]. An output of several numbers is repeated. `true`: the
    /// number is made by the own formula of the binary form.
    pub fn outputs(&self) -> impl Iterator<Item = (OutputId, bool)> {
        self.plan.channels.iter().map(|c| (c.output, c.binary))
    }

    /// Smallest and largest value of a result.
    pub(crate) fn limits(&self, index: usize) -> (f32, f32) {
        let (minimum, maximum) = self.plan.channels[index].limits;
        (minimum as f32, maximum as f32)
    }

    /// A result without data.
    pub(crate) fn neutral(&self, index: usize) -> f32 {
        self.plan.channels[index].neutral as f32
    }

    /// Results of the last frame.
    pub fn values(&self) -> &[f32] {
        &self.values
    }

    /// How many times the solver had to return the previous answer. Must stay 0.
    pub fn failures(&self) -> u64 {
        self.failures
    }

    /// Whether the smoothing has caught up with the input. If not, repeat the last inputs with a
    /// later time.
    pub fn is_settled(&self) -> bool {
        self.mode != SolverMode::Smooth || self.meshes.iter().all(|m| m.settled)
    }

    /// For tests and measurements: works as on a processor without AVX2.
    pub fn forget_avx2(&mut self) {
        for mesh in &mut self.meshes {
            mesh.solver.forget_avx2();
            mesh.second.iter_mut().for_each(Solver::forget_avx2);
        }
    }

    /// Calculates a frame. `time` must not go back.
    pub fn calculate(&mut self, inputs: &Inputs, time: Timestamp) {
        let last = self.last_time.replace(time).unwrap_or(time);
        let seconds = time.as_nanos().saturating_sub(last.as_nanos()).max(0) as f64 * 1e-9;
        self.pose.clone_from(inputs);
        for mesh in &mut self.meshes {
            mesh.read(inputs);
            let solved = match self.mode {
                SolverMode::Smooth => mesh.smooth(self.gain, self.drift * seconds),
                _ => mesh.exact(),
            };
            self.failures += u64::from(!solved);
            mesh.write(&mut self.pose);
        }
        for (channel, result) in self.plan.channels.iter().zip(&mut self.values) {
            let value = match &channel.source {
                Source::Linear { constant, terms, solved } => {
                    let shapes = if *solved { &self.pose } else { inputs };
                    terms.iter().fold(*constant, |sum, (factor, v)| sum + factor * shapes.get(*v))
                }
                Source::Function(calculate) => calculate(inputs),
            };
            *result = value.clamp(channel.limits.0, channel.limits.1) as f32;
        }
    }
}

/// The solver of the face or of the tongue.
#[derive(Debug)]
struct Mesh {
    plan: MeshPlan,
    solver: Solver,
    /// Solves again when both halves of an output are above 0. An own solver, because its table also
    /// changes little from frame to frame.
    second: Option<Solver>,
    /// Variable that moves the shape.
    owner: Vec<Option<usize>>,
    /// Every shape that has to be shown has an own variable: the answer is the input.
    direct: bool,
    /// The target and the one of the last solved frame.
    target: Vec<f64>,
    last_target: Vec<f64>,
    answer: Vec<f64>,
    /// There is a last frame.
    started: bool,
    settled: bool,
}

impl Mesh {
    fn new(plan: MeshPlan) -> Self {
        let (shapes, variables) = (plan.matrix.shapes.len(), plan.variables.len());
        let mut owner = vec![None; shapes];
        for (variable, shapes) in plan.variables.iter().enumerate() {
            shapes.iter().for_each(|s| owner[*s] = Some(variable));
        }
        let single = plan.variables.iter().all(|v| v.len() == 1);
        let direct = single && owner.iter().zip(&plan.removed).all(|(o, r)| o.is_some() || *r);
        let (h, g) = plan.matrices();
        let second = (!plan.pairs.is_empty()).then(|| Solver::new(variables, h.clone(), g.clone()));
        Self {
            solver: Solver::new(variables, h, g),
            second,
            owner,
            direct,
            target: vec![0.0; shapes],
            last_target: vec![0.0; shapes],
            answer: vec![0.0; variables],
            started: false,
            settled: true,
            plan,
        }
    }

    fn read(&mut self, inputs: &Inputs) {
        std::mem::swap(&mut self.target, &mut self.last_target);
        let shapes = self.plan.matrix.shapes.iter().zip(&self.plan.removed);
        for (target, (shape, removed)) in self.target.iter_mut().zip(shapes) {
            *target = if *removed { 0.0 } else { inputs.get(Variable::Parameter(*shape)) };
        }
    }

    fn write(&self, pose: &mut Inputs) {
        for (shape, owner) in self.plan.matrix.shapes.iter().zip(&self.owner) {
            pose.set(Variable::Parameter(*shape), owner.map_or(0.0, |v| self.answer[v]));
        }
    }

    fn copy_target(&mut self) {
        for (target, owner) in self.target.iter().zip(&self.owner) {
            if let Some(variable) = owner {
                self.answer[*variable] = *target;
            }
        }
    }

    /// The smallest error.
    fn exact(&mut self) -> bool {
        if self.direct && self.plan.pairs.is_empty() {
            self.copy_target();
            return true;
        }
        self.solver.unlimit();
        self.solver.set_input(&self.target);
        let mut solved = self.solver.solve().is_ok();
        self.answer.copy_from_slice(self.solver.x());
        // One number cannot show both halves: the smaller one goes away and the others take its part.
        let Some(second) = &mut self.second else { return solved };
        let mut first_time = true;
        while solved {
            let x = &mut self.answer;
            let both = |[a, b]: &&[usize; 2]| x[*a] > 0.0 && x[*b] > 0.0;
            if !self.plan.pairs.iter().any(|pair| both(&pair)) {
                break;
            }
            if std::mem::take(&mut first_time) {
                second.unlimit();
                second.copy_input(&self.solver);
            }
            for [a, b] in self.plan.pairs.iter().filter(both) {
                second.hold_low(if x[*a] < x[*b] { *a } else { *b });
            }
            solved = second.solve().is_ok();
            x.copy_from_slice(second.x());
        }
        solved
    }

    /// The same, but an output cannot move much faster than the input.
    fn smooth(&mut self, gain: f64, drift: f64) -> bool {
        // With a smaller gain the answer is late even if every shape is sent.
        if self.direct && gain >= 1.0 {
            self.copy_target();
            (self.started, self.settled) = (false, true);
            return true;
        }
        if self.started {
            let moved = self.target.iter().zip(&self.last_target).map(|(a, b)| (a - b).abs());
            self.solver.limit(gain * moved.fold(0.0, f64::max) + drift);
        } else {
            self.solver.unlimit();
        }
        self.started = true;
        self.solver.set_input(&self.target);
        let solved = self.solver.solve().is_ok();
        self.settled = solved && self.solver.is_settled();
        self.answer.copy_from_slice(self.solver.x());
        solved
    }
}

#[cfg(test)]
mod tests;
