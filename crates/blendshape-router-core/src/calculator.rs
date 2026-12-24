//! Calculates the numbers of one connection for one frame: solver, formulas, disabled halves.
use crate::formula::{Formulas, Inputs, Variable};
use crate::plan::{MeshPlan, Plan, Selected, Source};
use crate::solver::Solver;
use crate::{ConnectionConfig, OutputId, Result, SolverMode, Timestamp};

/// How fast `Smooth` changes the side of a signed output: the shown half may be at most this many times
/// the difference of both halves. So a half is shown in full while the other one has less than about half of
/// its effect, and the value goes through 0 where both are equal. More is nearer to the best face there, but
/// noise moves the output more.
const SLOPE: f64 = 2.0;
/// How much more a half counts when the face itself shows this side. Often a smile and a frown imitate something else
/// equally well, for example stretched lips. Then a face that frowns must not lose its frown.
const OWN_SIDE: f64 = 2.0;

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

/// The number that a face itself asks for a signed output: every half is the mean of its shapes.
fn signed_input(variables: &[Vec<usize>], pair: [usize; 2], target: &[f64]) -> f64 {
    let [upper, lower] = pair.map(|variable| {
        let shapes = &variables[variable];
        shapes.iter().map(|s| target[*s]).sum::<f64>() / shapes.len() as f64
    });
    upper - lower
}

/// What each half of a signed output does in the answer `x`: how far it moves the vertices, not its number. A full
/// frown moves them less than a third of a full smile. The avatar can show only one half, and it is the larger one.
fn effects(x: &[f64], pair: [usize; 2], lengths: [f64; 2], asked: f64) -> [f64; 2] {
    let effect = |k: usize, own: f64| x[pair[k]] * lengths[k] * (1.0 + OWN_SIDE * own.max(0.0));
    [effect(0, asked), effect(1, -asked)]
}

/// The solver of the face or of the tongue.
#[derive(Debug)]
struct Mesh {
    plan: MeshPlan,
    solver: Solver,
    /// Solves again when both halves of an output are above 0. An own solver, because its table also
    /// changes little from frame to frame.
    second: Option<Solver>,
    /// How far the vertices move when a half is 1, for every pair.
    lengths: Vec<[f64; 2]>,
    /// The best face if an output could show both halves at once.
    ideal: Vec<f64>,
    /// The largest value of every variable in this frame, without the limit of the speed.
    highest: Vec<f64>,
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
        let length = |variable: usize| h[variable * variables + variable].sqrt();
        let lengths = plan.pairs.iter().map(|pair| pair.map(length)).collect();
        Self {
            solver: Solver::new(variables, h, g),
            second,
            lengths,
            ideal: vec![0.0; variables],
            highest: vec![1.0; variables],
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
        // One number cannot show both halves: the one with the smaller effect goes away and the others take its part.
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
            let pairs = self.plan.pairs.iter().zip(&self.lengths);
            for (pair, lengths) in pairs.filter(|(pair, _)| both(pair)) {
                let asked = signed_input(&self.plan.variables, *pair, &self.target);
                let [upper, lower] = effects(x, *pair, *lengths, asked);
                second.hold_low(pair[usize::from(upper >= lower)]);
            }
            solved = second.solve().is_ok();
            x.copy_from_slice(second.x());
        }
        solved
    }

    /// The fastest change of the input since the last frame.
    fn moved(&self) -> f64 {
        let moved = self.target.iter().zip(&self.last_target).map(|(a, b)| (a - b).abs());
        moved.fold(0.0, f64::max)
    }

    /// The same, but an output cannot move much faster than the input.
    fn smooth(&mut self, gain: f64, drift: f64) -> bool {
        if self.second.is_some() {
            return self.smooth_signed(gain, drift);
        }
        // With a smaller gain the answer is late even if every shape is sent.
        if self.direct && gain >= 1.0 {
            self.copy_target();
            (self.started, self.settled) = (false, true);
            return true;
        }
        if self.started {
            self.solver.limit(gain * self.moved() + drift);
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

    /// `smooth` for an avatar with signed outputs. One number cannot show both halves, so:
    ///
    /// 1. The best face with both halves and without a limit of the speed. It depends only on this frame.
    /// 2. In every pair only the half with the larger effect stays, at most `SLOPE` times the difference.
    ///    This changes continuously with the face, also where the other half becomes the larger one.
    /// 3. The best face inside of these bounds and of the limits of the speed, now for the sent numbers.
    ///
    /// A face that stands still has one end, no matter what was before.
    fn smooth_signed(&mut self, gain: f64, drift: f64) -> bool {
        let reach = if self.started { gain * self.moved() + drift } else { f64::INFINITY };
        self.settled = false;
        if self.direct {
            for (target, owner) in self.target.iter().zip(&self.owner) {
                if let Some(variable) = owner {
                    self.ideal[*variable] = *target;
                }
            }
        } else {
            self.solver.unlimit();
            self.solver.set_input(&self.target);
            if self.solver.solve().is_err() {
                return false;
            }
            self.ideal.copy_from_slice(self.solver.x());
        }
        let Some(second) = &mut self.second else { return false };
        // Around the last answer. The pairs follow.
        second.limit(reach);
        self.highest.fill(1.0);
        let mut forced = false;
        for (pair, lengths) in self.plan.pairs.iter().zip(&self.lengths) {
            let input = |target: &[f64]| signed_input(&self.plan.variables, *pair, target);
            let asked = input(&self.target);
            let [upper, lower] = effects(&self.ideal, *pair, *lengths, asked);
            let side = usize::from(upper < lower);
            let [shown, hidden] = [pair[side], pair[1 - side]];
            let highest = (SLOPE * (upper - lower).abs() / lengths[side]).min(1.0);
            // It may always be as fast as its own input: from one side to the other that one goes twice as far
            // as each of its shapes.
            let own = (asked - input(&self.last_target)).abs();
            let reach = reach.max(gain.min(1.0) * own + drift);
            // The last number, above 0 on the shown side.
            let last = self.answer[shown] - self.answer[hidden];
            let (low, high) = ((last - reach).max(0.0), (last + reach).min(highest));
            // Still on the other side, or still above the highest value.
            forced |= high < low;
            second.set_bounds(shown, low, high.max(low));
            let rest = (-last - reach).max(0.0);
            second.set_bounds(hidden, rest, rest);
            (self.highest[shown], self.highest[hidden]) = (highest, 0.0);
        }
        self.started = true;
        // Nothing to change: every output has one half and is fast enough. A resting face, for example.
        if second.accept(&self.ideal) {
            self.answer.copy_from_slice(&self.ideal);
            self.settled = true;
            return true;
        }
        if self.direct {
            second.set_input(&self.target);
        } else {
            second.copy_input(&self.solver);
        }
        let solved = second.solve().is_ok();
        self.answer.copy_from_slice(second.x());
        let stopped = |(variable, highest)| second.is_stopped(variable, highest);
        self.settled = solved && !forced && !self.highest.iter().copied().enumerate().any(stopped);
        solved
    }
}

#[cfg(test)]
mod tests;
