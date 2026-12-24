//! BoltFFI does not catch panics: a panic in an exported function ends the whole process of the user.

/// Functions that cannot fail and call nothing that could panic. A new one needs a look before it gets here.
const SIMPLE: [&str; 8] = [
    "new",
    "defaults",
    "calculate", // only calls `calculate_at`
    "version",
    "now_ns",
    "unified_expressions",
    "poll_log",
    "set_log_level",
];

#[test]
fn every_exported_function_catches_panics() {
    let mut checked = 0;
    let mut wrong = Vec::new();
    for file in std::fs::read_dir("src").unwrap() {
        let path = file.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
        // Exported blocks and functions start with one of these marks and end with the next `}` at the
        // beginning of a line.
        for part in text.split("\n#[export]").chain(text.split("\n#[data(impl)]")).skip(1) {
            let part = part.split_once("\n}").map_or(part, |p| p.0);
            for (at, _) in part.match_indices("pub fn ").chain(part.match_indices("pub async fn "))
            {
                let function = &part[at..];
                let name = function.split_once("fn ").unwrap().1.split(['(', '<']).next().unwrap();
                // Up to the next function of the block.
                let end = function[7..].find("\n    pub ").map_or(function.len(), |end| end + 7);
                let is_guarded = function[..end].contains("guard");
                let is_setter = name.starts_with("with_") && !function[..end].contains("Result<");
                checked += 1;
                if !is_guarded && !is_setter && !SIMPLE.contains(&name) {
                    wrong.push(format!("{}: `{name}`", path.display()));
                }
            }
        }
    }
    assert!(checked > 60, "only {checked} functions were found");
    assert!(wrong.is_empty(), "without `guard`: {wrong:#?}");
}
