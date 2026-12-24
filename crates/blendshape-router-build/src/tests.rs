use crate::generate;
use crate::protocol::Protocol;

fn file(outputs: &str) -> String {
    format!("format = 1\nenum = \"Test\"\nabout = \"Test.\"\n{outputs}\n")
}
fn error(outputs: &str) -> String {
    Protocol::read(&file(outputs)).expect_err(outputs)
}
/// The error of a file with one formula.
fn formula(text: &str) -> String {
    error(&format!("[outputs]\nA = {{ number = 1, formula = \"{text}\", range = [-9, 9] }}"))
}
/// The generated line with the formula.
fn code(text: &str) -> String {
    let text = format!("[outputs]\nA = {{ number = 1, formula = \"{text}\", range = [-9, 9] }}");
    let code = generate(&Protocol::read(&file(&text)).unwrap());
    let line = code.lines().find_map(|l| l.trim().strip_prefix("values: &[")).unwrap();
    line.strip_suffix("],").unwrap().replace("Variable::Parameter(Parameter::", "(")
}

#[test]
fn linear_formulas_are_expanded() {
    for (text, expected) in [
        ("JawOpen", "constant: 0.0, terms: &[(1.0, (JawOpen))]"),
        ("0.5", "constant: 0.5, terms: &[]"),
        (
            "-(JawLeft - 2 * JawRight) / 4",
            "constant: -0.0, terms: &[(-0.25, (JawLeft)), (0.5, (JawRight))]",
        ),
        (
            "(3 - 3 * EyeClosedLeft + EyeWideLeft) / 4",
            "constant: 0.75, terms: &[(-0.75, (EyeClosedLeft)), (0.25, (EyeWideLeft))]",
        ),
        ("1 - EyeClosedLeft", "constant: 1.0, terms: &[(-1.0, (EyeClosedLeft))]"),
        ("JawOpen + JawLeft - JawOpen", "constant: 0.0, terms: &[(1.0, (JawLeft))]"),
    ] {
        assert_eq!(code(text), format!("Formula::Linear {{ {expected} }}"), "{text}");
    }
}

#[test]
fn other_formulas_become_functions() {
    for (text, expected) in [
        (
            "max(JawOpen, 0.5, JawLeft)",
            "f64::max(f64::max(v.get((JawOpen)), 0.5_f64), v.get((JawLeft)))",
        ),
        ("JawOpen * JawLeft", "(v.get((JawOpen)) * v.get((JawLeft)))"),
        ("pow(JawOpen, 2)", "f64::powf(v.get((JawOpen)), 2.0_f64)"),
        ("JawOpen >= 0.5", "f64::from((v.get((JawOpen)) >= 0.5_f64))"),
        (
            "select(JawOpen > 0.5, 1, -JawLeft)",
            "(if (v.get((JawOpen)) > 0.5_f64) { 1.0_f64 } else { (-v.get((JawLeft))) })",
        ),
    ] {
        let code = code(text);
        let expected = format!("Formula::Function {{ calculate: |v| {expected}, variables: &[");
        assert!(code.starts_with(&expected), "{text}: {code}");
    }
}

#[test]
fn mistakes_in_a_formula_are_explained() {
    for (text, expected) in [
        ("JawOpen + JawOpne", "5: `A`: unknown name `JawOpne`"),
        ("sin(JawOpen)", "unknown function `sin`"),
        ("max(JawOpen)", "`max` cannot have 1 arguments"),
        ("pow(1, 2, 3)", "`pow` cannot have 3 arguments"),
        ("select(JawOpen, 1, 2)", "`select` needs a comparison"),
        ("(JawOpen > 1) + 1", "a comparison can only be"),
        ("JawOpen +", "`JawOpen +`: "),
        ("JawOpen % 2", "allowed operators"),
        ("JawOpen.max(1)", "this is not a formula"),
        ("2f32", "only plain numbers"),
        ("HeadRotation", "unknown name `HeadRotation`"),
        ("angle(JawOpen, zxy, y)", "`JawOpen` is not a rotation"),
        ("angle(HeadRotation, zxz, x)", "three different axes"),
        ("angle(HeadRotation, YXZ, y)", "three different axes"),
        ("angle(HeadRotation, YxZ, Y)", "three different axes"),
        ("20 * JawOpen", "outside of the range -9 to 9"),
        ("1 / JawOpen", "outside of the range"),
        ("0 / JawOpen", "outside of the range"),
        ("", "``: "),
    ] {
        let error = formula(text);
        assert!(error.contains(expected), "`{text}`: {error}");
    }
}

#[test]
fn mistakes_in_a_file_are_explained() {
    for (text, expected) in [
        (
            "[helpers]\nA = \"B\"\nB = \"1 + C\"\nC = \"A\"\n[outputs]\nX = { number = 1, formula = \"A\" }",
            "5: `A`: a cycle: A -> B -> C -> A",
        ),
        (
            "[helpers]\nA = \"JawOpen\"\n[outputs]\nX = { number = 1, formula = \"JawOpen\" }",
            "5: the helper `A` is not used",
        ),
        (
            "[helpers]\nJawOpen = \"1\"\n[outputs]\nX = { number = 1, formula = \"JawOpen\" }",
            "an input has the same name",
        ),
        (
            "[outputs]\nX = { number = 1, formula = \"Y\" }\nY = { number = 2, formula = \"JawOpen\" }",
            "`Y` is an output",
        ),
        (
            "[outputs]\nX = { number = 1, formula = \"1\" }\nY = { number = 1, formula = \"1\" }",
            "6: `Y`: the number 1 is used twice",
        ),
        (
            "[outputs]\nX = { number = 1, name = \"Y\", formula = \"1\" }\nY = { number = 2, formula = \"1\" }",
            "the name `Y` is used twice",
        ),
        ("[outputs]\nx = { number = 1, formula = \"1\" }", "must be a name like"),
        ("[outputs]\nX = { number = 1 }", "there is no formula"),
        ("[outputs]\nX = { number = 1, formula = [] }", "there is no formula"),
        ("[outputs]\nX = { number = 1, formula = \"1\", range = [1, 0] }", "the range must grow"),
        (
            "[outputs]\nX = { number = 1, formula = \"1\", range = [\"JawOpen\", 2] }",
            "`JawOpen` is not a constant",
        ),
        ("[outputs]\nX = { number = 1, formla = \"1\" }", "5: unknown field `formla`"),
        ("[outputs]\nX = { number = 1, formula = \"1\" ", "5: unclosed"),
    ] {
        let error = error(text);
        assert!(error.contains(expected), "{text}: {error}");
    }
    let other = file("[outputs]").replace("format = 1", "format = 2");
    assert_eq!(Protocol::read(&other).unwrap_err(), "format 2 is not supported, only 1");
}

#[test]
fn halves_come_from_the_effect_of_a_shape() {
    let read = |formula: &str| {
        let text =
            format!("[outputs]\nA = {{ number = 1, formula = \"{formula}\", range = [-1, 1] }}");
        let output = Protocol::read(&file(&text)).unwrap().outputs.remove(0);
        [output.upper, output.lower].map(|l| format!("{l:?}"))
    };
    assert_eq!(read("JawRight - JawLeft"), ["[JawRight]", "[JawLeft]"]);
    // MouthClosed only takes away what JawOpen has added, the value is never below the neutral one.
    assert_eq!(read("max(0, JawOpen - MouthClosed)"), ["[JawOpen]", "[]"]);
    assert_eq!(
        read("GazeRightX"),
        ["[EyeLookOutRight, EyeRotationRight]", "[EyeLookInRight, EyeRotationRight]"]
    );
    assert_eq!(read("-HeadPitch"), ["[HeadRotation]", "[HeadRotation]"]);
}
