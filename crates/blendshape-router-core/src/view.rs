//! What a receiver sees: the numbers of the calculator, cut into the messages that the receiver takes.
//! VRChat can take one output as a number, as a bool and as several bits at the same time.
use crate::calculator::Calculator;
use crate::formula::{Formula, Formulas, Inputs, OutputFormula, Variable};
use crate::plan::Selected;
use crate::{
    ConnectionConfig, DisableMode, OutputId, OutputPart, Parameter, Result, SolverMode, Timestamp,
};

/// How a message shows an output.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Show {
    /// All its numbers.
    Numbers,
    /// 1 if it is above 0.5.
    AboveHalf,
    /// 1 if the binary form is below 0.
    Negative,
    /// One bit of the binary form. `signed`: there is a `Negative` message, so the size of a negative
    /// value is sent. Without it a negative value is 0.
    Bit {
        /// 0 is the smallest bit.
        index: u8,
        /// Number of bits.
        count: u8,
        /// There is a `Negative` message.
        signed: bool,
    },
}

/// One thing that the receiver takes, for example one address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Message {
    /// Any number of the protocol to find the address again.
    pub tag: u32,
    /// The output.
    pub output: OutputId,
    /// How it is shown.
    pub show: Show,
}

/// Everything that the receiver takes, without the settings of the user.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Layout {
    /// The messages in the order of sending.
    pub messages: Vec<Message>,
    /// Outputs that are not needed while all the outputs in their list are sent. Then they are off
    /// until the settings enable them.
    pub replaced: Vec<(OutputId, Vec<OutputId>)>,
    /// Outputs that are sent only while the application gives data for them, because the receiver does
    /// something by itself when it gets nothing. Only for `Delivery::Changes`.
    pub only_with_data: Vec<OutputId>,
}

impl Layout {
    /// Every output of the protocol as numbers. The tag is the place in the list.
    pub fn all(formulas: &Formulas) -> Self {
        let message = |(tag, o): (usize, &OutputFormula)| Message {
            tag: tag as u32,
            output: OutputId::new(o.number),
            show: Show::Numbers,
        };
        let messages = formulas.outputs().iter().enumerate().map(message).collect();
        Self { messages, ..Self::default() }
    }

    /// The different outputs, in the order of the messages.
    pub fn outputs(&self) -> Vec<OutputId> {
        let mut outputs = Vec::new();
        for message in &self.messages {
            if !outputs.contains(&message.output) {
                outputs.push(message.output);
            }
        }
        outputs
    }

    /// Whether an output of this layout is sent with these settings.
    pub(crate) fn is_sent(&self, output: OutputId, config: &ConnectionConfig) -> bool {
        let is_replaced = || {
            let mut lists = self.replaced.iter().filter(|r| r.0 == output);
            lists.any(|(_, by)| by.iter().all(|o| !config.is_disabled(*o)))
        };
        !config.is_disabled(output) && (config.enabled().contains(&output) || !is_replaced())
    }
}

/// One number of a message.
#[derive(Clone, Copy, Debug)]
struct Entry {
    /// Place in the values of the calculator.
    source: usize,
    show: Show,
    minimum: f32,
    maximum: f32,
    neutral: f32,
}

/// A message with its place in the list of all numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ViewMessage {
    /// See [`Message::tag`].
    pub tag: u32,
    /// The output.
    pub output: OutputId,
    /// First number.
    pub start: usize,
    /// Count of numbers.
    pub count: usize,
}

/// The calculation of one connection with its messages.
#[derive(Debug)]
pub struct View {
    calculator: Calculator,
    messages: Vec<ViewMessage>,
    /// For every message: it is sent only with data for one of these parameters. Empty: always.
    needs: Vec<Vec<Parameter>>,
    /// For every message: there is no data that it needs.
    absent: Vec<bool>,
    entries: Vec<Entry>,
    /// Results of the last frame.
    values: Vec<f32>,
    test: Option<Test>,
}

/// The tested output and the face around it.
#[derive(Debug)]
struct Test {
    output: OutputId,
    minimum: f32,
    maximum: f32,
    face: Inputs,
}

fn encode(value: f32, show: Show) -> f32 {
    let bool = |b: bool| f32::from(u8::from(b));
    match show {
        Show::Numbers => value,
        Show::AboveHalf => bool(value > 0.5),
        Show::Negative => bool(value < 0.0),
        Show::Bit { index, count, signed } => {
            let size = if signed { value.abs() } else { value.max(0.0) };
            // 1 has all bits, everything else is cut off.
            let scaled = (f64::from(size) * (1_u64 << count) as f64) as u64;
            bool(size > 0.99999 || scaled >> index & 1 == 1)
        }
    }
}

impl View {
    /// Leaves out what the settings disable.
    pub fn new(
        formulas: &'static Formulas,
        layout: &Layout,
        config: &ConnectionConfig,
    ) -> Result<Self> {
        let mut config = config.clone();
        let mut selected = Vec::new();
        for output in layout.outputs() {
            if !layout.is_sent(output, &config) {
                continue;
            }
            let shows = || layout.messages.iter().filter(|m| m.output == output).map(|m| m.show);
            let is_binary = |s: Show| matches!(s, Show::Negative | Show::Bit { .. });
            let own_binary = formulas.find(output).is_some_and(|o| o.binary.is_some());
            let binary = shows().any(is_binary);
            // The numbers of an output without an own binary form serve both.
            let value = shows().any(|s| !is_binary(s)) || binary && !own_binary;
            selected.push(Selected { output, value, binary: binary && own_binary });

            // The receiver has no way to show a value below 0: then the solver must know it.
            let info = formulas.info(output);
            let below_zero = info.is_some_and(|i| i.minimum < 0.0 && i.neutral == 0.0);
            let shows_negative = shows().any(|s| matches!(s, Show::Numbers | Show::Negative));
            let has_lower = formulas.find(output).is_some_and(|o| !o.lower.is_empty());
            let user = config.disabled().iter().filter(|d| d.output == output);
            let by_user = user.into_iter().any(|d| d.part != OutputPart::Upper);
            if below_zero && has_lower && !shows_negative && !by_user {
                config = config.with_disabled([output], OutputPart::Lower, DisableMode::Replace);
            }
        }
        let calculator = Calculator::new(formulas, &selected, &config)?;

        let sources: Vec<_> = calculator.outputs().collect();
        let (mut messages, mut entries) = (Vec::new(), Vec::new());
        let mut needs = Vec::new();
        for message in &layout.messages {
            let wants_binary = matches!(message.show, Show::Negative | Show::Bit { .. });
            let own_binary = sources.contains(&(message.output, true));
            let wanted = (message.output, wants_binary && own_binary);
            let start = entries.len();
            let found = sources.iter().enumerate().filter(|(_, s)| **s == wanted);
            for (source, _) in found {
                let limits = calculator.limits(source);
                let number = message.show == Show::Numbers;
                entries.push(Entry {
                    source,
                    show: message.show,
                    minimum: if number { limits.0 } else { 0.0 },
                    maximum: if number { limits.1 } else { 1.0 },
                    neutral: encode(calculator.neutral(source), message.show),
                });
            }
            let count = entries.len() - start;
            if count > 0 {
                let only_with_data = layout.only_with_data.contains(&message.output);
                let found = formulas.find(message.output).filter(|_| only_with_data);
                needs.push(found.map_or_else(Vec::new, parameters));
                messages.push(ViewMessage {
                    tag: message.tag,
                    output: message.output,
                    start,
                    count,
                });
            }
        }
        let values = entries.iter().map(|e| e.neutral).collect();
        let absent = needs.iter().map(|n| !n.is_empty()).collect();
        Ok(Self { calculator, messages, needs, absent, entries, values, test: None })
    }

    /// Shows only the movement of one output through its whole range, also if a half of it or the
    /// whole output is disabled. The rest of the face is neutral.
    pub fn new_test(
        formulas: &'static Formulas,
        layout: &Layout,
        config: &ConnectionConfig,
        output: OutputId,
    ) -> Result<Self> {
        let config = config.clone().with_enabled([output]).with_mode(SolverMode::Graph);
        let mut view = Self::new(formulas, layout, &config)?;
        view.test = formulas.find(output).map(|found| Test {
            output,
            minimum: found.minimum as f32,
            maximum: found.maximum as f32,
            face: test_face(found),
        });
        for (message, needs) in view.messages.iter().zip(&mut view.needs) {
            if message.output == output {
                needs.clear();
            }
        }
        view.find_absent(&Inputs::default());
        Ok(view)
    }

    /// The message shows the tested output.
    pub(crate) fn is_tested(&self, tag: u32) -> bool {
        let output = self.test.as_ref().map(|test| test.output);
        self.messages.iter().any(|m| m.tag == tag && Some(m.output) == output)
    }

    /// Finds the messages that have no data.
    pub(crate) fn find_absent(&mut self, inputs: &Inputs) {
        for (absent, needs) in self.absent.iter_mut().zip(&self.needs) {
            *absent = !needs.is_empty() && !needs.iter().any(|p| inputs.known[*p as usize]);
        }
    }
    /// The message with this place in the list has no data: the receiver must get nothing.
    pub(crate) fn is_absent(&self, message: usize) -> bool {
        self.absent[message]
    }

    /// The messages that are sent.
    pub fn messages(&self) -> &[ViewMessage] {
        &self.messages
    }
    /// Numbers of the last frame, see [`ViewMessage::start`].
    pub fn values(&self) -> &[f32] {
        &self.values
    }
    /// The calculator, for its settings and counters.
    pub fn calculator(&mut self) -> &mut Calculator {
        &mut self.calculator
    }
    pub(crate) fn is_settled(&self) -> bool {
        self.calculator.is_settled()
    }
    pub(crate) fn failures(&self) -> u64 {
        self.calculator.failures()
    }
    /// The numbers of a face without data.
    pub fn neutral(&self) -> impl Iterator<Item = f32> {
        self.entries.iter().map(|e| e.neutral)
    }

    /// Whether a number has to be sent again. Small changes wait, but the ends and the neutral value
    /// are exact, so that a mouth closes completely.
    pub(crate) fn is_change(&self, entry: usize, old: f32) -> bool {
        /// A smaller movement is not seen on an avatar.
        const SMALLEST_CHANGE: f32 = 1.0 / 256.0;
        let (new, e) = (self.values[entry], &self.entries[entry]);
        let exact = [e.minimum, e.maximum, e.neutral].contains(&new);
        new != old && (exact || (new - old).abs() >= SMALLEST_CHANGE)
    }

    /// Calculates a frame.
    pub fn calculate(&mut self, inputs: &Inputs, time: Timestamp) {
        self.calculator.calculate(inputs, time);
        self.find_absent(inputs);
        self.encode();
    }

    /// Calculates a moment of the test. `phase` goes from 0 to 1 and starts again. `inputs` is the face of
    /// the application, only to know what it gives.
    pub(crate) fn calculate_test(&mut self, phase: f64, inputs: &Inputs, time: Timestamp) {
        let Some(test) = &self.test else { return };
        self.calculator.calculate(&test.face, time);
        let test = (test.output, test.minimum, test.maximum);
        self.find_absent(inputs);
        self.encode();
        let angle = phase * std::f64::consts::TAU;
        for message in self.messages.iter().filter(|m| m.output == test.0) {
            for k in 0..message.count {
                let value = if message.count == 1 {
                    let part = (angle.sin() as f32 + 1.0) / 2.0;
                    test.1 + part * (test.2 - test.1)
                } else {
                    // Several numbers are a rotation in degrees. A small circle, not half a turn.
                    const DEGREES: f64 = 15.0;
                    // Four numbers are pitch and yaw of two eyes. Both eyes get the same circle.
                    let quarter = if message.count == 4 { k % 2 } else { k };
                    (DEGREES * (angle + quarter as f64 * std::f64::consts::FRAC_PI_2).sin()) as f32
                };
                let entry = message.start + k;
                self.values[entry] = encode(value, self.entries[entry].show);
            }
        }
    }

    fn encode(&mut self) {
        let numbers = self.calculator.values();
        for (value, entry) in self.values.iter_mut().zip(&self.entries) {
            *value = encode(numbers[entry.source], entry.show);
        }
        // The solver could imitate something with them, and the smoothing could still be on its way.
        for (message, _) in self.messages.iter().zip(&self.absent).filter(|m| *m.1) {
            for k in message.start..message.start + message.count {
                self.values[k] = self.entries[k].neutral;
            }
        }
    }
}

/// The parameters that an output shows.
fn parameters(output: &OutputFormula) -> Vec<Parameter> {
    let variables = output.values.iter().chain(&output.binary).flat_map(Formula::variables);
    variables.flat_map(|v| [true, false].map(|up| v.parameters(up))).flatten().collect()
}

/// Some movements are visible only with an open mouth.
fn test_face(output: &OutputFormula) -> Inputs {
    use Parameter::*;
    let formulas = output.values.iter().chain(&output.binary);
    let shapes: Vec<_> = formulas
        .flat_map(|f| f.variables())
        .filter_map(|v| if let Variable::Parameter(p) = v { Some(p) } else { None })
        .collect();
    let all = |fits: &dyn Fn(&Parameter) -> bool| !shapes.is_empty() && shapes.iter().all(fits);
    let tongue = all(&|p| (TongueUp..=TongueTwistLeft).contains(p));
    let inside = all(&|p| [MouthClosed, TongueOut, SoftPalateClose, ThroatSwallow].contains(p));
    let mut face = Inputs::default();
    if tongue || inside {
        face.set(Variable::Parameter(JawOpen), 1.0);
    }
    if tongue {
        face.set(Variable::Parameter(TongueOut), 1.0);
    }
    face
}
