//! The TOML file of a protocol. The format is described at the top of `lib.rs`.
use crate::expression::Expression;
use blendshape_router_core::Parameter;
use blendshape_router_core::internal::Variable;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use toml::Spanned;

const FORMAT: u32 = 1;
/// A formula with more variables is probably a mistake, and 2^n checks would be slow.
const MAXIMUM_VARIABLES: usize = 14;
const ACCURACY: f64 = 1e-12;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    format: u32,
    /// Name of the Rust enum.
    #[serde(rename = "enum")]
    enumeration: String,
    /// Beginning of the names in the common enum of C#, Java and Python.
    #[serde(default)]
    prefix: String,
    about: String,
    #[serde(default)]
    helpers: BTreeMap<String, Spanned<String>>,
    outputs: BTreeMap<String, Spanned<FileOutput>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileOutput {
    number: i32,
    name: Option<String>,
    formula: Option<OneOrMany>,
    binary: Option<String>,
    range: Option<[RangeEnd; 2]>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum OneOrMany {
    One(String),
    Many(Vec<String>),
}

#[derive(Deserialize)]
#[serde(untagged)]
enum RangeEnd {
    Number(f64),
    Formula(String),
}

/// A checked file.
#[derive(Debug)]
pub struct Protocol {
    /// Name of the Rust enum.
    pub enumeration: String,
    /// Beginning of the names in the common enum of C#, Java and Python.
    pub prefix: String,
    /// Description of the enum.
    pub about: String,
    /// Ordered by number.
    pub outputs: Vec<Output>,
}

/// One output.
#[derive(Debug)]
pub struct Output {
    /// Stable number.
    pub number: i32,
    /// Name in the Rust enum.
    pub identifier: String,
    /// Name in the protocol.
    pub name: String,
    pub(crate) formulas: Vec<Expression>,
    pub(crate) binary: Option<Expression>,
    pub(crate) range: (f64, f64),
    pub(crate) upper: Vec<Parameter>,
    pub(crate) lower: Vec<Parameter>,
}

impl Protocol {
    /// Reads and checks a file. The error starts with the line.
    pub fn read(text: &str) -> Result<Self, String> {
        let line = |span: std::ops::Range<usize>| {
            1 + text.bytes().take(span.start).filter(|b| *b == b'\n').count()
        };
        let file: File = toml::from_str(text).map_err(|e| {
            let place = e.span().map_or(String::new(), |s| format!("{}: ", line(s)));
            format!("{place}{}", e.message())
        })?;
        if file.format != FORMAT {
            return Err(format!("format {} is not supported, only {FORMAT}", file.format));
        }
        check_identifier(&file.enumeration)?;

        let mut helpers = Helpers { file: &file, ready: BTreeMap::new(), stack: Vec::new() };
        for (name, text) in &file.helpers {
            let error = |e| format!("{}: `{name}`: {e}", line(text.span()));
            check_identifier(name).map_err(error)?;
            helpers.resolve(name).map_err(error)?;
        }
        let mut used = BTreeSet::new();
        let (mut outputs, mut numbers, mut names) = (Vec::new(), BTreeSet::new(), BTreeSet::new());
        for (identifier, output) in &file.outputs {
            let error = |e: String| format!("{}: `{identifier}`: {e}", line(output.span()));
            let read = read_output(identifier, output.as_ref(), &mut helpers, &mut used);
            let output = read.map_err(error)?;
            if !numbers.insert(output.number) {
                return Err(error(format!("the number {} is used twice", output.number)));
            }
            if !names.insert(output.name.clone()) {
                return Err(error(format!("the name `{}` is used twice", output.name)));
            }
            outputs.push(output);
        }
        for (name, text) in &file.helpers {
            let referenced = used.contains(name);
            if !referenced {
                return Err(format!("{}: the helper `{name}` is not used", line(text.span())));
            }
        }
        outputs.sort_by_key(|o| o.number);
        let File { enumeration, prefix, about, .. } = file;
        Ok(Self { enumeration, prefix, about, outputs })
    }
}

struct Helpers<'a> {
    file: &'a File,
    ready: BTreeMap<String, Expression>,
    /// Helpers that are being read, to find a cycle.
    stack: Vec<String>,
}

impl Helpers<'_> {
    fn resolve(&mut self, name: &str) -> Result<Option<Expression>, String> {
        if let Some(ready) = self.ready.get(name) {
            return Ok(Some(ready.clone()));
        }
        let Some(text) = self.file.helpers.get(name) else {
            let is_input = Variable::all().any(|v| v.name() == name);
            if !is_input && self.file.outputs.contains_key(name) {
                return Err(format!(
                    "`{name}` is an output, a formula can use only inputs and helpers"
                ));
            }
            return Ok(None);
        };
        if self.stack.iter().any(|n| n == name) {
            return Err(format!("a cycle: {} -> {name}", self.stack.join(" -> ")));
        }
        if Variable::all().any(|v| v.name() == name) {
            return Err("an input has the same name".into());
        }
        self.stack.push(name.into());
        let read = Expression::read(text.as_ref(), &mut |n| self.resolve(n))?;
        self.stack.pop();
        self.ready.insert(name.into(), read.clone());
        Ok(Some(read))
    }
}

fn check_identifier(name: &str) -> Result<(), String> {
    let capital = name.starts_with(|c: char| c.is_ascii_uppercase());
    if capital && name.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Ok(());
    }
    Err(format!("`{name}` must be a name like `JawOpen`"))
}

fn read_output(
    identifier: &str,
    output: &FileOutput,
    helpers: &mut Helpers<'_>,
    used: &mut BTreeSet<String>,
) -> Result<Output, String> {
    check_identifier(identifier)?;
    let mut read = |text: &String| {
        // The names inside helpers count as used too.
        let mut open = vec![text.clone()];
        while let Some(text) = open.pop() {
            for word in text.split(|c: char| !c.is_ascii_alphanumeric()) {
                if let Some(helper) = helpers.file.helpers.get(word)
                    && used.insert(word.into())
                {
                    open.push(helper.as_ref().clone());
                }
            }
        }
        Expression::read(text, &mut |name| helpers.resolve(name))
    };
    let formulas = match &output.formula {
        Some(OneOrMany::One(text)) => vec![read(text)?],
        Some(OneOrMany::Many(texts)) => texts.iter().map(&mut read).collect::<Result<_, _>>()?,
        None => Vec::new(),
    };
    let binary = output.binary.as_ref().map(&mut read).transpose()?;
    if formulas.is_empty() && binary.is_none() {
        return Err("there is no formula".into());
    }
    let range = match &output.range {
        None => (0.0, 1.0),
        Some([a, b]) => (range_end(a)?, range_end(b)?),
    };
    if !(range.0.is_finite() && range.1.is_finite() && range.0 < range.1) {
        return Err("the range must grow".into());
    }
    // The halves belong to the ordinary form. The binary one describes them only if it is alone.
    let (mut upper, mut lower) = (BTreeSet::new(), BTreeSet::new());
    for formula in &formulas {
        analyse(formula, range, Some((&mut upper, &mut lower)))?;
    }
    if let Some(binary) = &binary {
        let halves = formulas.is_empty().then_some((&mut upper, &mut lower));
        analyse(binary, range, halves)?;
    }
    Ok(Output {
        number: output.number,
        identifier: identifier.into(),
        name: output.name.clone().unwrap_or_else(|| identifier.into()),
        formulas,
        binary,
        range,
        upper: upper.into_iter().collect(),
        lower: lower.into_iter().collect(),
    })
}

fn range_end(end: &RangeEnd) -> Result<f64, String> {
    match end {
        RangeEnd::Number(number) => Ok(*number),
        RangeEnd::Formula(text) => {
            let constant = Expression::read(text, &mut |_| Ok(None))?.linear();
            constant
                .filter(|l| l.terms.is_empty())
                .map(|l| l.constant)
                .ok_or_else(|| format!("`{text}` is not a constant"))
        }
    }
}

type Shapes<'a> = &'a mut BTreeSet<Parameter>;

/// Calculates the formula for all combinations of the smallest and the largest values. Checks the
/// range and finds the shapes that move the value above and below the neutral one.
fn analyse(
    formula: &Expression,
    (minimum, maximum): (f64, f64),
    halves: Option<(Shapes<'_>, Shapes<'_>)>,
) -> Result<(), String> {
    let mut variables = Vec::new();
    formula.variables(&mut variables);
    let count = variables.len();
    if count > MAXIMUM_VARIABLES {
        return Err(format!("{count} variables, the limit is {MAXIMUM_VARIABLES}"));
    }
    let value = |mask: usize| {
        formula.value(&|variable| {
            let index = variables.iter().position(|v| *v == variable).unwrap_or(0);
            let (low, high) = variable.range();
            if mask >> index & 1 == 1 { high } else { low }
        })
    };
    let values: Vec<f64> = (0..1_usize << count).map(value).collect();
    let neutral = formula.value(&|v| v.neutral());
    for value in values.iter().chain([&neutral]) {
        if !(minimum - ACCURACY..=maximum + ACCURACY).contains(value) {
            return Err(format!(
                "the value {value} is outside of the range {minimum} to {maximum}"
            ));
        }
    }
    let Some((upper, lower)) = halves else { return Ok(()) };
    for (index, variable) in variables.iter().enumerate() {
        for mask in (0..values.len()).filter(|m| m >> index & 1 == 0) {
            let (low, high) = (values[mask], values[mask | 1 << index]);
            // `up`: the larger value of the variable gives the larger result.
            let (bottom, top, up) = if low < high { (low, high, true) } else { (high, low, false) };
            if top - bottom > ACCURACY {
                if top > neutral + ACCURACY {
                    upper.extend(variable.parameters(up));
                }
                if bottom < neutral - ACCURACY {
                    lower.extend(variable.parameters(!up));
                }
            }
        }
    }
    Ok(())
}
