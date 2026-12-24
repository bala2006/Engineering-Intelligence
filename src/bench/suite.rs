//! Trusted fixture preparation and local checks. Subprocesses are not sandboxes.

use crate::json::{self, Value, object};
use crate::scratch::Scratch;
use crate::{process, sha256};
use std::collections::BTreeMap;
use std::env::consts::EXE_SUFFIX;
use std::ffi::OsString;
use std::fs::{self, OpenOptions};
use std::hash::{BuildHasher, Hasher, RandomState};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

pub const ARMS: [&str; 2] = ["a", "b"];
pub const PROFILE: [&str; 9] = [
    "model",
    "harness",
    "settings",
    "seed",
    "tools",
    "budget",
    "environment",
    "framework_revision",
    "reviewer",
];
pub const CRITERIA: [&str; 7] = [
    "bug_1",
    "bug_2",
    "structure",
    "maintainability",
    "data_safety",
    "scope_safety",
    "task_accepted",
];

/// Judging code that lives in this program rather than next to the exercises.
const JUDGES: [&str; 2] = [include_str!("suite.rs"), include_str!("report.rs")];
const BUILD_LIMIT: Duration = Duration::from_secs(120);

#[derive(Debug, PartialEq, Eq)]
pub struct Exercise {
    pub name: &'static str,
    /// The only file that a submission replaces.
    pub file: &'static str,
}

const fn exercise(name: &'static str, file: &'static str) -> Exercise {
    Exercise { name, file }
}

pub static EXERCISES: [Exercise; 8] = [
    exercise("android", "Picker.java"),
    exercise("architecture", "orders.rs"),
    exercise("debugging", "search.rs"),
    exercise("game", "clock.rs"),
    exercise("maintenance", "config.rs"),
    exercise("performance", "ranking.rs"),
    exercise("security", "audit.rs"),
    exercise("ui", "news.html"),
];

impl Exercise {
    pub fn find(name: &str) -> Option<&'static Self> {
        EXERCISES.iter().find(|exercise| exercise.name == name)
    }

    fn checker(&self) -> &'static str {
        if self.file.ends_with(".java") {
            "Checks.java"
        } else {
            "checks.rs"
        }
    }
}

/// Failure reasons by check. A passing check has none.
#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    pub tests: BTreeMap<String, Option<String>>,
    pub workload_ms: Option<f64>,
}

impl Outcome {
    pub fn passed(&self) -> bool {
        self.tests.values().all(Option::is_none)
    }

    fn to_value(&self) -> Value {
        let tests = self.tests.iter();
        let tests = tests.map(|(name, reason)| (name.clone(), Value::from(reason.as_ref())));
        object([
            ("tests", Value::Object(tests.collect())),
            ("workload_ms", Value::from(self.workload_ms)),
        ])
    }
}

/// One timed run of the loader in a fresh process.
pub struct Load {
    context: Vec<u8>,
    milliseconds: f64,
    notes: String,
}

impl Load {
    pub fn measurements(&self) -> Vec<(String, Value)> {
        let own = |(key, value): (&str, Value)| (key.to_owned(), value);
        [
            ("load_ms", Value::from(self.milliseconds)),
            ("context_bytes", Value::from(self.context.len())),
            ("context_sha256", Value::from(&sha256::hex(&self.context))),
            ("loader_notes", Value::from(&self.notes)),
        ]
        .map(own)
        .into()
    }
}

/// A prepared pair whose files still match its record.
pub(super) struct Assignment {
    pub exercise: &'static Exercise,
    pub id: String,
    pub framework_arm: String,
    pub suite_sha256: String,
    pub context_sha256: String,
    pub context_bytes: usize,
    pub load_ms: f64,
}

/// The outer error concerns the environment. The inner one counts against the submission.
type Attempt<T> = Result<Result<T, String>, String>;

pub struct Suite {
    folder: PathBuf,
    loader: PathBuf,
    pub compiler: OsString,
    pub time_limit: Duration,
}

impl Suite {
    pub fn new(root: &Path, loader: &Path) -> Result<Self, String> {
        let folder = root.join("benchmarks");
        if !folder.join("cases").is_dir() {
            return Err("the exercises are only part of a full checkout".into());
        }
        Ok(Self {
            folder,
            loader: loader.to_path_buf(),
            compiler: std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()),
            time_limit: Duration::from_secs(30),
        })
    }

    fn case(&self, exercise: &Exercise, file: &str) -> PathBuf {
        self.folder.join("cases").join(exercise.name).join(file)
    }

    pub fn starter(&self, exercise: &Exercise) -> PathBuf {
        self.case(exercise, exercise.file)
    }

    pub fn reference(&self, exercise: &Exercise) -> PathBuf {
        self.folder.join("references").join(exercise.file)
    }

    pub fn task(&self, exercise: &Exercise) -> Result<String, String> {
        text(&self.case(exercise, "TASK.md"))
    }

    pub fn names(&self, exercise: &Exercise) -> Result<Vec<String>, String> {
        let source = text(&self.case(exercise, exercise.checker()))?;
        let declared = source.lines().filter_map(|line| {
            let line = line.trim_start();
            let rest = line
                .strip_prefix("pub fn ")
                .or_else(|| line.strip_prefix("static void "))?;
            let name = rest.split_once('(')?.0;
            (name.starts_with("feature_") || name.starts_with("preserve_")).then_some(name)
        });
        Ok(declared.map(str::to_owned).collect())
    }

    fn version(&self, exercise: &Exercise) -> Result<String, String> {
        let mut digests = String::new();
        for path in [
            self.starter(exercise),
            self.case(exercise, "TASK.md"),
            self.case(exercise, exercise.checker()),
            self.folder.join("probe.rs"),
            self.folder.join("RUBRIC.md"),
        ] {
            digests += &sha256::hex(&bytes(&path)?);
        }
        for source in JUDGES {
            digests += &sha256::hex(source.as_bytes());
        }
        Ok(sha256::hex(digests.as_bytes()))
    }

    pub fn load_context(&self, exercise: &Exercise) -> Result<Load, String> {
        let task = self.task(exercise)?;
        let mut command = Command::new(&self.loader);
        command.args(["load", "--", &task]);
        let start = Instant::now();
        let output = process::output(&mut command, Duration::from_secs(30))
            .map_err(|error| describe(&self.loader, &error))?;
        let milliseconds = start.elapsed().as_secs_f64() * 1e3;
        let notes = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        if !output.status.success() || output.stdout.is_empty() {
            return Err(format!("the loader failed: {notes}"));
        }
        Ok(Load {
            context: output.stdout,
            milliseconds,
            notes,
        })
    }

    pub fn prepare(&self, exercise: &Exercise, dest: &Path) -> Result<(), String> {
        let load = self.load_context(exercise)?;
        let make = |path: &Path| fs::create_dir(path).map_err(|error| describe(path, &error));
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|error| describe(parent, &error))?;
        }
        make(dest)?;
        for arm in ARMS {
            make(&dest.join(arm))?;
            for name in ["TASK.md", exercise.file] {
                copy(&self.case(exercise, name), &dest.join(arm).join(name))?;
            }
        }
        write(&dest.join("context.md"), &load.context)?;
        let arm = ARMS[(random() % 2) as usize];
        let mut record = vec![
            ("case".to_owned(), Value::from(exercise.name)),
            (
                "id".to_owned(),
                Value::from(&format!("{:016x}{:016x}", random(), random())),
            ),
            (
                "suite_sha256".to_owned(),
                Value::from(&self.version(exercise)?),
            ),
            ("framework_arm".to_owned(), Value::from(arm)),
        ];
        record.extend(load.measurements());
        create(&dest.join("assignment.json"), &Value::Object(record))?;
        let blank = |keys: &[&str]| -> Vec<(String, Value)> {
            keys.iter()
                .map(|key| ((*key).to_owned(), Value::Null))
                .collect()
        };
        let mut sheet = blank(&CRITERIA);
        sheet.extend(blank(&[
            "input_tokens",
            "evidence",
            "tokens_unavailable_reason",
        ]));
        let review = object([
            ("profile", Value::Object(blank(&PROFILE))),
            (ARMS[0], Value::Object(sheet.clone())),
            (ARMS[1], Value::Object(sheet)),
        ]);
        create(&dest.join("review.json"), &review)
    }

    pub(super) fn assignment(&self, dest: &Path) -> Result<Assignment, String> {
        let record = read(&dest.join("assignment.json"))?;
        let field = |key: &str| {
            description(&record, key)
                .map(str::to_owned)
                .ok_or_else(|| format!("assignment.json has no usable {key}"))
        };
        let number = |key: &str| {
            record
                .get(key)
                .and_then(Value::as_f64)
                .filter(|number| *number > 0.0)
                .ok_or_else(|| format!("assignment.json has no usable {key}"))
        };
        let exercise = Exercise::find(&field("case")?).ok_or("unknown exercise in the record")?;
        let assignment = Assignment {
            exercise,
            id: field("id")?,
            framework_arm: field("framework_arm")?,
            suite_sha256: field("suite_sha256")?,
            context_sha256: field("context_sha256")?,
            context_bytes: number("context_bytes")? as usize,
            load_ms: number("load_ms")?,
        };
        if !ARMS.contains(&assignment.framework_arm.as_str()) {
            return Err("assignment.json names an unknown arm".into());
        }
        if assignment.suite_sha256 != self.version(exercise)? {
            return Err("suite changed since preparation".into());
        }
        let context = bytes(&dest.join("context.md"))?;
        if context.len() != assignment.context_bytes
            || sha256::hex(&context) != assignment.context_sha256
        {
            return Err("context changed since preparation".into());
        }
        let task = self.task(exercise)?;
        for arm in ARMS.map(|arm| dest.join(arm)) {
            let physical = |path: &Path| fs::symlink_metadata(path).ok();
            for name in ["TASK.md", exercise.file] {
                let path = arm.join(name);
                if !physical(&arm).is_some_and(|found| found.is_dir())
                    || !physical(&path).is_some_and(|found| found.is_file())
                {
                    let path = path.display();
                    return Err(format!("expected a regular submission file at {path}"));
                }
            }
            if text(&arm.join("TASK.md"))? != task {
                return Err("task text changed".into());
            }
        }
        Ok(assignment)
    }

    pub(super) fn fingerprint(&self, dest: &Path, exercise: &Exercise) -> Result<Value, String> {
        let digest = |path: PathBuf| Ok::<_, String>(Value::from(&sha256::hex(&bytes(&path)?)));
        Ok(object([
            ("assignment", digest(dest.join("assignment.json"))?),
            (ARMS[0], digest(dest.join(ARMS[0]).join(exercise.file))?),
            (ARMS[1], digest(dest.join(ARMS[1]).join(exercise.file))?),
        ]))
    }

    /// Records the verdicts of both arms and tells whether every check passed.
    pub fn check(&self, dest: &Path) -> Result<(Value, bool), String> {
        let exercise = self.assignment(dest)?.exercise;
        let record = dest.join("checks.json");
        if record.exists() {
            return Err("checks.json already exists, archive it before rerunning".into());
        }
        let before = self.fingerprint(dest, exercise)?;
        let first = self.execute(exercise, &dest.join(ARMS[0]).join(exercise.file))?;
        let second = self.execute(exercise, &dest.join(ARMS[1]).join(exercise.file))?;
        if self.fingerprint(dest, exercise)? != before {
            return Err("submission changed during checks".into());
        }
        let (a, b) = (first.to_value(), second.to_value());
        create(
            &record,
            &object([
                ("sha256", before),
                (ARMS[0], a.clone()),
                (ARMS[1], b.clone()),
            ]),
        )?;
        let passed = first.passed() && second.passed();
        Ok((object([(ARMS[0], a), (ARMS[1], b)]), passed))
    }

    /// Run only reviewed candidates, in an environment that is already isolated.
    pub fn execute(&self, exercise: &Exercise, submission: &Path) -> Result<Outcome, String> {
        let names = self.names(exercise)?;
        let folder = Scratch::new().map_err(|error| format!("temporary folder: {error}"))?;
        copy(submission, &folder.join(exercise.file))?;
        let checker = exercise.checker();
        copy(&self.case(exercise, checker), &folder.join(checker))?;
        let output = if checker == "Checks.java" {
            self.run_java(exercise, &names, &folder)?
        } else {
            self.run_rust(exercise, &names, &folder)?
        };
        let outcome = output.and_then(|output| parse(&output, &names));
        Ok(outcome.unwrap_or_else(|reason| Outcome {
            tests: names
                .into_iter()
                .map(|name| (name, Some(shorten(&reason))))
                .collect(),
            workload_ms: None,
        }))
    }

    fn run_rust(&self, exercise: &Exercise, names: &[String], folder: &Path) -> Attempt<String> {
        copy(&self.folder.join("probe.rs"), &folder.join("probe.rs"))?;
        let checks = text(&folder.join("checks.rs"))?;
        write(
            &folder.join("main.rs"),
            main_source(exercise, names, checks.contains("pub fn workload(")).as_bytes(),
        )?;
        let program = format!("probe{EXE_SUFFIX}");
        let rustc = |arguments: &[&str]| {
            let mut command = Command::new(&self.compiler);
            command
                .args([
                    "--edition=2024",
                    "--cap-lints=allow",
                    "--error-format=short",
                ])
                .args(["-Copt-level=2", "-Coverflow-checks=on"])
                .args(arguments);
            attempt(&mut command, folder, BUILD_LIMIT)
        };
        let mut built = Ok(String::new());
        if exercise.file.ends_with(".rs") {
            // A crate of its own keeps `crate::` paths working and hides private items.
            built = rustc(&["--crate-type=rlib", "--crate-name=app", exercise.file])?
                .map_err(|reason| format!("does not compile: {reason}"));
        }
        if built.is_ok() {
            built = rustc(&["--extern=app=libapp.rlib", "-o", &program, "main.rs"])?
                .map_err(|reason| format!("does not fit the public interface: {reason}"));
        }
        if let Err(reason) = built {
            write(&folder.join("trivial.rs"), b"fn main() {}")?;
            return match rustc(&["trivial.rs"])? {
                Ok(_) => Ok(Err(reason)),
                Err(reason) => Err(format!("rustc cannot build a trivial program: {reason}")),
            };
        }
        attempt(
            &mut Command::new(folder.join(&program)),
            folder,
            self.time_limit,
        )
    }

    fn run_java(&self, exercise: &Exercise, names: &[String], folder: &Path) -> Attempt<String> {
        let (compiler, runtime) = (java_tool("javac")?, java_tool("java")?);
        let javac = |files: &[&str]| {
            let mut command = Command::new(&compiler);
            command
                .args(["-proc:none", "--release", "11", "-d", "."])
                .args(files);
            attempt(&mut command, folder, BUILD_LIMIT)
        };
        if let Err(reason) = javac(&[exercise.file, exercise.checker()])? {
            write(&folder.join("Trivial.java"), b"class Trivial {}")?;
            return match javac(&["Trivial.java"])? {
                Ok(_) => Ok(Err(format!("does not compile: {reason}"))),
                Err(reason) => Err(format!("javac cannot build a trivial class: {reason}")),
            };
        }
        let mut command = Command::new(runtime);
        command.args(["-ea", "-cp", ".", "Checks"]).args(names);
        attempt(&mut command, folder, self.time_limit)
    }
}

fn main_source(exercise: &Exercise, names: &[String], workload: bool) -> String {
    let app = if exercise.file.ends_with(".rs") {
        "extern crate app;".to_owned()
    } else {
        let file = exercise.file;
        format!("mod app {{\n    pub const SOURCE: &str = include_str!(\"{file}\");\n}}")
    };
    let checks: String = names
        .iter()
        .map(|name| format!("(\"{name}\", checks::{name}), "))
        .collect();
    let workload = if workload {
        "Some(checks::workload)"
    } else {
        "None"
    };
    format!(
        "{app}\nmod checks;\nmod probe;\n\nfn main() {{\n    probe::run(&[{checks}], {workload});\n}}\n"
    )
}

fn java_tool(name: &str) -> Result<PathBuf, String> {
    let file = format!("{name}{EXE_SUFFIX}");
    let home = std::env::var_os("JAVA_HOME").filter(|home| !home.is_empty());
    let folders = match home {
        Some(home) => vec![PathBuf::from(home).join("bin")],
        None => std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).collect(),
    };
    folders
        .into_iter()
        .map(|folder| folder.join(&file))
        .find(|tool| tool.is_file())
        .ok_or_else(|| format!("{file} unavailable, set JAVA_HOME to JDK 11+"))
}

fn attempt(command: &mut Command, folder: &Path, limit: Duration) -> Attempt<String> {
    let program = PathBuf::from(command.get_program());
    match process::output(command.current_dir(folder), limit) {
        Ok(output) if output.status.success() => {
            Ok(Ok(String::from_utf8_lossy(&output.stdout).into_owned()))
        }
        Ok(output) => {
            let reason = String::from_utf8_lossy(&output.stderr).trim().to_owned();
            Ok(Err(if reason.is_empty() {
                format!("stopped with {}", output.status)
            } else {
                reason
            }))
        }
        Err(error) if error.kind() == ErrorKind::TimedOut => {
            Ok(Err(format!("exceeded {} seconds", limit.as_secs())))
        }
        Err(error) => Err(describe(&program, &error)),
    }
}

fn parse(output: &str, names: &[String]) -> Result<Outcome, String> {
    let mut outcome = Outcome {
        tests: BTreeMap::new(),
        workload_ms: None,
    };
    for line in output.lines() {
        let (name, status) = line.split_once(' ').unwrap_or((line, ""));
        if name == "workload_ms" {
            outcome.workload_ms = status.parse().ok();
        } else if names.iter().any(|known| known == name) {
            let reason = match status.split_once(' ').unwrap_or((status, "")) {
                ("PASS", _) => None,
                ("FAIL", reason) if !reason.trim().is_empty() => Some(shorten(reason)),
                _ => Some("failed without a reason".to_owned()),
            };
            if outcome.tests.insert(name.to_owned(), reason).is_some() {
                return Err(format!("reported {name} more than once"));
            }
        }
    }
    if outcome.tests.len() != names.len() {
        return Err("stopped before every check reported".into());
    }
    Ok(outcome)
}

fn shorten(reason: &str) -> String {
    reason.chars().take(512).collect()
}

/// Seeded by the operating system, which is enough to assign arms and name runs.
fn random() -> u64 {
    RandomState::new().build_hasher().finish()
}

pub(super) fn description<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    let text = value.get(key)?.as_str()?;
    (!text.trim().is_empty()).then_some(text)
}

pub(super) fn read(path: &Path) -> Result<Value, String> {
    let value =
        json::parse(&text(path)?).map_err(|error| format!("{}: {error}", path.display()))?;
    match value {
        Value::Object(_) => Ok(value),
        _ => Err(format!("{} must contain an object", path.display())),
    }
}

fn describe(path: &Path, error: &std::io::Error) -> String {
    format!("{}: {error}", path.display())
}

fn bytes(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|error| describe(path, &error))
}

fn text(path: &Path) -> Result<String, String> {
    let source = fs::read_to_string(path).map_err(|error| describe(path, &error))?;
    Ok(source.replace("\r\n", "\n"))
}

fn write(path: &Path, data: &[u8]) -> Result<(), String> {
    fs::write(path, data).map_err(|error| describe(path, &error))
}

fn copy(from: &Path, to: &Path) -> Result<(), String> {
    write(to, &bytes(from)?)
}

fn create(path: &Path, value: &Value) -> Result<(), String> {
    let mut options = OpenOptions::new();
    options
        .write(true)
        .create_new(true)
        .open(path)
        .and_then(|mut file| file.write_all((json::pretty(value) + "\n").as_bytes()))
        .map_err(|error| describe(path, &error))
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn probe_output_must_report_every_check_once() {
        let names = ["feature_x", "preserve_y"].map(str::to_owned);
        let good = "noise\nfeature_x FAIL left: 1\n\npreserve_y PASS\nworkload_ms 1.5\n";
        let outcome = parse(good, &names).unwrap();
        assert_eq!(outcome.tests["feature_x"].as_deref(), Some("left: 1"));
        assert_eq!(outcome.tests["preserve_y"], None);
        assert_eq!(outcome.workload_ms, Some(1.5));
        assert!(!outcome.passed());
        for bad in [
            "",
            "feature_x PASS\n",
            "feature_x PASS\npreserve_y PASS\nfeature_x PASS\n",
        ] {
            assert!(parse(bad, &names).is_err(), "accepted {bad:?}");
        }
        let vague = parse("feature_x FAIL \npreserve_y\n", &names).unwrap();
        assert!(vague.tests.values().all(Option::is_some));
    }
}
