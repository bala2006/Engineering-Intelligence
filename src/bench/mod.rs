//! Offline paired exercises. benchmarks/README.md describes the protocol.

mod report;
mod suite;

pub use report::report;
pub use suite::{ARMS, CRITERIA, EXERCISES, Exercise, Outcome, PROFILE, Suite};

use crate::args::{Args, Failure, usage};
use crate::json::{self, Value, object};
use std::env::consts::{ARCH, OS};
use std::path::{Path, PathBuf};

const COMMANDS: &str = "bench needs one of: list, prepare CASE DIRECTORY, check DIRECTORY, \
                        report DIRECTORY..., overhead [--repeat COUNT]";

/// Returns the text to print and the exit status.
pub fn run(raw: &[String], root: &Path) -> Result<(String, u8), Failure> {
    let (command, rest) = raw.split_first().ok_or_else(|| usage(COMMANDS))?;
    let values: &[&str] = match command.as_str() {
        "overhead" => &["repeat"],
        _ => &[],
    };
    let args = Args::parse(rest, values, &[])?;
    let loader = std::env::current_exe().map_err(|error| error.to_string())?;
    let suite = Suite::new(root, &loader)?;
    let positionals: Vec<&str> = args.positionals.iter().map(String::as_str).collect();
    let print = |value: &Value| json::pretty(value) + "\n";
    match (command.as_str(), &positionals[..]) {
        ("list", []) => {
            let mut output = String::new();
            for exercise in &EXERCISES {
                let task = suite.task(exercise)?;
                let summary = task.split(". ").next().unwrap_or_default();
                output += &format!("{:<14} {summary}\n", exercise.name);
            }
            Ok((output, 0))
        }
        ("prepare", [case, directory]) => {
            let exercise = Exercise::find(case)
                .ok_or_else(|| usage(format!("unknown exercise {case:?}, see bench list")))?;
            suite.prepare(exercise, Path::new(directory))?;
            let output = format!(
                "Prepared {directory}. Keep assignment.json private. See benchmarks/README.md.\n"
            );
            Ok((output, 0))
        }
        ("check", [directory]) => {
            let (verdicts, passed) = suite.check(Path::new(directory))?;
            Ok((print(&verdicts), u8::from(!passed)))
        }
        ("report", [_, ..]) => {
            let directories: Vec<PathBuf> = positionals.iter().map(PathBuf::from).collect();
            Ok((print(&report(&suite, &directories)?), 0))
        }
        ("overhead", []) => {
            let mut samples = Vec::new();
            for _ in 0..args.positive("repeat", 1)? {
                for exercise in &EXERCISES {
                    let load = suite.load_context(exercise)?;
                    let mut sample = vec![("case".to_owned(), Value::from(exercise.name))];
                    sample.extend(load.measurements());
                    samples.push(Value::Object(sample));
                }
            }
            let build = if cfg!(debug_assertions) {
                "debug"
            } else {
                "release"
            };
            let output = object([
                ("version", Value::from(env!("CARGO_PKG_VERSION"))),
                ("build", Value::from(build)),
                ("platform", Value::from(format!("{OS} {ARCH}").as_str())),
                ("samples", samples.into_iter().collect()),
            ]);
            Ok((print(&output), 0))
        }
        _ => Err(usage(COMMANDS)),
    }
}
