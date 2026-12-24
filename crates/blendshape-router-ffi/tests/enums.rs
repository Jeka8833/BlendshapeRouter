//! `src/output.rs` and `src/parameter.rs` are made from the TOML files and from `Parameter` of the core.
//! BoltFFI reads the sources, so they cannot be made in a build script. If they are old, the test
//! updates them and fails once.

use blendshape_router_build::Protocol;
use blendshape_router_core::Parameter;
use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::Path;

/// Text of the file for an enum: component or "", documentation, name, number.
fn file(name: &str, about: &str, values: &[(&str, String, String, i32)]) -> String {
    let (mut variants, mut all) = (String::new(), String::new());
    for (component, about, value, number) in values {
        if !component.is_empty() {
            let _ = writeln!(variants, "    #[cfg(feature = \"{component}\")]");
            let _ = writeln!(all, "        #[cfg(feature = \"{component}\")]");
        }
        let _ = writeln!(variants, "    /// {about}\n    {value} = {number},");
        let _ = writeln!(all, "        {name}::{value},");
    }
    format!(
        "// Made by tests/enums.rs. Numbers are part of the public API: never change or reuse them.
use boltffi::*;

/// {about}
#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum {name} {{
{variants}}}

impl {name} {{
    /// Ordered by number.
    #[rustfmt::skip]
    const ALL: &[{name}] = &[
{all}    ];

    /// BoltFFI does not generate the conversion from a number.
    pub(crate) fn from_number(number: i32) -> Option<Self> {{
        let index = Self::ALL.binary_search_by_key(&number, |v| *v as i32).ok()?;
        Self::ALL.get(index).copied()
    }}
}}
"
    )
}

/// Names and numbers of the enum in a file.
fn numbers(text: &str) -> BTreeMap<&str, &str> {
    text.lines()
        .filter_map(|l| l.strip_prefix("    ")?.strip_suffix(',')?.split_once(" = "))
        .filter(|(name, _)| name.chars().all(|c| c.is_ascii_alphanumeric()))
        .collect()
}

fn check(path: &str, expected: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    let old = std::fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
    let new_numbers = numbers(expected);
    for (name, number) in numbers(&old) {
        let new = new_numbers.get(name);
        assert_eq!(new, Some(&number), "the number of `{name}` is public and cannot change");
    }
    if old != expected {
        std::fs::write(&path, expected).unwrap();
        panic!("{} was old and is updated now, run the test again", path.display());
    }
}

#[test]
fn outputs() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut values = Vec::new();
    for (component, files) in [
        ("vrcft", &["vrchat"][..]),
        ("general", &["ifacialmocap", "meowface", "foxyface", "livelink", "babble"]),
    ] {
        let folder = crates.join(format!("blendshape-router-{component}/formulas"));
        let count = std::fs::read_dir(&folder).unwrap().count();
        assert_eq!(count, files.len(), "a protocol is not in the list of this test");
        for file in files {
            let text = std::fs::read_to_string(folder.join(format!("{file}.toml"))).unwrap();
            let protocol = Protocol::read(&text).unwrap();
            for output in protocol.outputs {
                let name = format!("{}{}", protocol.prefix, output.identifier);
                values.push((component, format!("`{}`.", output.name), name, output.number));
            }
        }
    }
    assert!(values.is_sorted_by_key(|v| v.3), "the ranges of numbers of the protocols overlap");
    let about =
        "Every value the library can send, for all protocols. The prefix names the protocol.";
    check("src/output.rs", &file("Output", about, &values));
}

#[test]
fn parameters() {
    let about = |parameter: Parameter| match format!("{parameter:?}").as_str() {
        name if name.starts_with("EyeClosed") => "0 = open, 1 = closed.",
        name if name.starts_with("PupilDiameter") => {
            "Pupil diameter in centimetres, 0 to 1. 0 = no data."
        }
        name if name.starts_with("HeadPosition") => "-1 to 1.",
        _ if parameter.is_rotation() => "Quaternion, 4 values: x, y, z, w.",
        _ => "0 to 1.",
    };
    let values = Parameter::ALL.map(|p| ("", about(p).into(), format!("{p:?}"), p.number()));
    let about = "Everything the library accepts. The first 88 have the order of `UnifiedExpressions` in VRCFaceTracking.";
    check("src/parameter.rs", &file("Parameter", about, &values));
}
