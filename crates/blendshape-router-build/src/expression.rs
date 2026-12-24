//! One formula: reading, checks, values and translation into Rust.
use blendshape_router_core::Parameter;
use blendshape_router_core::internal::{Axis, EulerOrder, Variable};
use syn::{BinOp, Expr, Lit, UnOp};

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Expression {
    Number(f64),
    Variable(Variable),
    Negate(Box<Expression>),
    /// `+ - * /`, `min`, `max`, `pow` and the comparisons.
    Operation(Operation, Box<[Expression; 2]>),
    /// Condition, value if true, value if false.
    Select(Box<[Expression; 3]>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Operation {
    Add,
    Subtract,
    Multiply,
    Divide,
    Minimum,
    Maximum,
    Power,
    Greater,
    GreaterOrEqual,
    Less,
    LessOrEqual,
}

use Operation as O;

impl Operation {
    fn is_condition(self) -> bool {
        matches!(self, O::Greater | O::GreaterOrEqual | O::Less | O::LessOrEqual)
    }

    /// A condition gives 0 or 1.
    fn value(self, a: f64, b: f64) -> f64 {
        match self {
            O::Add => a + b,
            O::Subtract => a - b,
            O::Multiply => a * b,
            O::Divide => a / b,
            O::Minimum => a.min(b),
            O::Maximum => a.max(b),
            O::Power => a.powf(b),
            O::Greater => f64::from(a > b),
            O::GreaterOrEqual => f64::from(a >= b),
            O::Less => f64::from(a < b),
            O::LessOrEqual => f64::from(a <= b),
        }
    }

    fn rust(self, a: &str, b: &str) -> String {
        let sign = match self {
            O::Add => "+",
            O::Subtract => "-",
            O::Multiply => "*",
            O::Divide => "/",
            O::Minimum => return format!("f64::min({a}, {b})"),
            O::Maximum => return format!("f64::max({a}, {b})"),
            O::Power => return format!("f64::powf({a}, {b})"),
            O::Greater => ">",
            O::GreaterOrEqual => ">=",
            O::Less => "<",
            O::LessOrEqual => "<=",
        };
        format!("({a} {sign} {b})")
    }
}

/// `constant + sum(factor * variable)`, in the order of the first use, without zero factors.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Linear {
    pub(crate) constant: f64,
    pub(crate) terms: Vec<(f64, Variable)>,
}

impl Linear {
    fn scaled(mut self, factor: f64) -> Self {
        self.constant *= factor;
        self.terms.iter_mut().for_each(|t| t.0 *= factor);
        self
    }
    fn plus(mut self, other: Self) -> Self {
        self.constant += other.constant;
        for (factor, variable) in other.terms {
            match self.terms.iter_mut().find(|t| t.1 == variable) {
                Some(term) => term.0 += factor,
                None => self.terms.push((factor, variable)),
            }
        }
        self
    }
    fn as_number(&self) -> Option<f64> {
        self.terms.is_empty().then_some(self.constant)
    }
}

impl Expression {
    /// Reads the text. `resolve` finds the helpers; it is asked before the variables.
    pub(crate) fn read(
        text: &str,
        resolve: &mut dyn FnMut(&str) -> Result<Option<Expression>, String>,
    ) -> Result<Self, String> {
        let tree = syn::parse_str::<Expr>(text).map_err(|e| format!("`{text}`: {e}"))?;
        let expression = convert(&tree, resolve)?;
        Ok(expression)
    }

    /// Whether the result is "true" or "false".
    pub(crate) fn is_condition(&self) -> bool {
        matches!(self, Self::Operation(operation, _) if operation.is_condition())
    }

    fn operation(operation: Operation, a: Self, b: Self) -> Result<Self, String> {
        if a.is_condition() || b.is_condition() {
            return Err(
                "a comparison can only be the first argument of `select` or stand alone".into()
            );
        }
        Ok(Self::Operation(operation, Box::new([a, b])))
    }

    pub(crate) fn value(&self, get: &dyn Fn(Variable) -> f64) -> f64 {
        match self {
            Self::Number(number) => *number,
            Self::Variable(variable) => get(*variable),
            Self::Negate(a) => -a.value(get),
            Self::Operation(operation, ab) => operation.value(ab[0].value(get), ab[1].value(get)),
            Self::Select(c) => c[if c[0].value(get) == 1.0 { 1 } else { 2 }].value(get),
        }
    }

    /// Adds the variables that are not in the list yet.
    pub(crate) fn variables(&self, found: &mut Vec<Variable>) {
        match self {
            Self::Number(_) => {}
            Self::Variable(variable) if found.contains(variable) => {}
            Self::Variable(variable) => found.push(*variable),
            Self::Negate(a) => a.variables(found),
            Self::Operation(_, ab) => ab.iter().for_each(|e| e.variables(found)),
            Self::Select(c) => c.iter().for_each(|e| e.variables(found)),
        }
    }

    /// `None` if the formula is not linear.
    pub(crate) fn linear(&self) -> Option<Linear> {
        let mut linear = match self {
            Self::Number(constant) => Linear { constant: *constant, terms: Vec::new() },
            Self::Variable(variable) => Linear { constant: 0.0, terms: vec![(1.0, *variable)] },
            Self::Negate(a) => a.linear()?.scaled(-1.0),
            Self::Operation(operation, ab) => {
                let (a, b) = (ab[0].linear()?, ab[1].linear()?);
                match (operation, a.as_number(), b.as_number()) {
                    (O::Add, ..) => a.plus(b),
                    (O::Subtract, ..) => a.plus(b.scaled(-1.0)),
                    (O::Multiply, _, Some(factor)) => a.scaled(factor),
                    (O::Multiply, Some(factor), _) => b.scaled(factor),
                    (O::Divide, _, Some(divisor)) => {
                        // Not `* (1 / divisor)`: 3 / 5 must stay 0.6.
                        let terms = a.terms.iter().map(|t| (t.0 / divisor, t.1)).collect();
                        Linear { constant: a.constant / divisor, terms }
                    }
                    _ => return None,
                }
            }
            Self::Select(_) => return None,
        };
        linear.terms.retain(|t| t.0 != 0.0);
        Some(linear)
    }

    /// The formula in Rust. `v` is the variable with `&Inputs`.
    pub(crate) fn rust(&self) -> String {
        match self {
            Self::Number(number) => format!("{number:?}_f64"),
            Self::Variable(variable) => format!("v.get({})", variable_in_rust(*variable)),
            Self::Negate(a) => format!("(-{})", a.rust()),
            Self::Operation(operation, ab) => operation.rust(&ab[0].rust(), &ab[1].rust()),
            Self::Select(c) => {
                let [condition, a, b] = [&c[0], &c[1], &c[2]].map(|e| e.rust());
                format!("(if {condition} {{ {a} }} else {{ {b} }})")
            }
        }
    }
}

pub(crate) fn variable_in_rust(variable: Variable) -> String {
    match variable {
        Variable::Parameter(parameter) => format!("Variable::Parameter(Parameter::{parameter:?})"),
        Variable::Angle(rotation, order, axis) => {
            let axes = order.axes.map(|a| format!("Axis::{a:?}")).join(", ");
            let order = format!("EulerOrder {{ axes: [{axes}], intrinsic: {} }}", order.intrinsic);
            format!("Variable::Angle(Parameter::{rotation:?}, {order}, Axis::{axis:?})")
        }
        other => format!("Variable::{}", other.name()),
    }
}

fn convert(
    tree: &Expr,
    resolve: &mut dyn FnMut(&str) -> Result<Option<Expression>, String>,
) -> Result<Expression, String> {
    Ok(match tree {
        Expr::Paren(inner) => convert(&inner.expr, resolve)?,
        Expr::Lit(literal) => match &literal.lit {
            Lit::Int(n) if n.suffix().is_empty() => {
                Expression::Number(n.base10_parse().map_err(|e| e.to_string())?)
            }
            Lit::Float(n) if n.suffix().is_empty() => {
                Expression::Number(n.base10_parse().map_err(|e| e.to_string())?)
            }
            _ => return Err("only plain numbers are allowed".into()),
        },
        Expr::Unary(unary) if matches!(unary.op, UnOp::Neg(_)) => {
            let inner = convert(&unary.expr, resolve)?;
            if inner.is_condition() {
                return Err("a comparison has no sign".into());
            }
            Expression::Negate(Box::new(inner))
        }
        Expr::Binary(binary) => {
            let operation = match binary.op {
                BinOp::Add(_) => O::Add,
                BinOp::Sub(_) => O::Subtract,
                BinOp::Mul(_) => O::Multiply,
                BinOp::Div(_) => O::Divide,
                BinOp::Gt(_) => O::Greater,
                BinOp::Ge(_) => O::GreaterOrEqual,
                BinOp::Lt(_) => O::Less,
                BinOp::Le(_) => O::LessOrEqual,
                _ => return Err("allowed operators: + - * / > >= < <=".into()),
            };
            let (a, b) = (convert(&binary.left, resolve)?, convert(&binary.right, resolve)?);
            Expression::operation(operation, a, b)?
        }
        Expr::Path(_) => {
            let name = name(tree)?;
            if let Some(helper) = resolve(&name)? {
                return Ok(helper);
            }
            match name.as_str() {
                "pi" => Expression::Number(std::f64::consts::PI),
                _ => match Variable::all().find(|v| v.name() == name) {
                    Some(variable) => Expression::Variable(variable),
                    None => return Err(format!("unknown name `{name}`")),
                },
            }
        }
        Expr::Call(call) => {
            let function = name(&call.func)?;
            if function == "angle" {
                return angle(&call.args.iter().map(name).collect::<Result<Vec<_>, _>>()?);
            }
            let arguments =
                call.args.iter().map(|a| convert(a, resolve)).collect::<Result<Vec<_>, _>>()?;
            let count = arguments.len();
            let operation = match (function.as_str(), count) {
                ("min", 2..) => O::Minimum,
                ("max", 2..) => O::Maximum,
                ("pow", 2) => O::Power,
                ("select", 3) => {
                    let [c, a, b] = <[_; 3]>::try_from(arguments).map_err(|_| "internal error")?;
                    if !c.is_condition() || a.is_condition() || b.is_condition() {
                        return Err("`select` needs a comparison and two numbers".into());
                    }
                    return Ok(Expression::Select(Box::new([c, a, b])));
                }
                ("min" | "max" | "pow" | "select", _) => {
                    return Err(format!("`{function}` cannot have {count} arguments"));
                }
                _ => return Err(format!("unknown function `{function}`")),
            };
            let mut arguments = arguments.into_iter();
            let first = arguments.next().ok_or("internal error")?;
            arguments.try_fold(first, |a, b| Expression::operation(operation, a, b))?
        }
        _ => return Err("this is not a formula".into()),
    })
}

fn name(tree: &Expr) -> Result<String, String> {
    match tree {
        Expr::Path(path) => path.path.get_ident().map(|i| i.to_string()),
        _ => None,
    }
    .ok_or_else(|| "a simple name is expected".into())
}

/// `angle(HeadRotation, YXZ, Y)`.
fn angle(arguments: &[String]) -> Result<Expression, String> {
    let [rotation, order, axis] = arguments else {
        return Err(
            "`angle` needs a rotation, an order and an axis: angle(HeadRotation, zxy, y)".into()
        );
    };
    let found = Parameter::ALL.iter().find(|p| p.is_rotation() && format!("{p:?}") == *rotation);
    let rotation = *found.ok_or_else(|| format!("`{rotation}` is not a rotation"))?;
    let intrinsic = order.starts_with(|c: char| c.is_ascii_uppercase());
    let read = |letter: char| match (letter.to_ascii_uppercase(), letter.is_ascii_uppercase()) {
        ('X', capital) if capital == intrinsic => Some(Axis::X),
        ('Y', capital) if capital == intrinsic => Some(Axis::Y),
        ('Z', capital) if capital == intrinsic => Some(Axis::Z),
        _ => None,
    };
    let axes = order.chars().map(read).collect::<Option<Vec<_>>>();
    match (axes.as_deref(), axis.chars().map(read).collect::<Option<Vec<_>>>().as_deref()) {
        (Some(&[a, b, c]), Some(&[axis])) if a != b && b != c && a != c => {
            let order = EulerOrder { axes: [a, b, c], intrinsic };
            Ok(Expression::Variable(Variable::Angle(rotation, order, axis)))
        }
        _ => Err("the order has three different axes, all small (extrinsic) or all capital (intrinsic) letters, and the axis has the same size of the letter".into()),
    }
}
