//! The exercises must separate their starters from the references, and reports must be honest.

use crate::framework::{PROGRAM, checkout};
use engineering_intelligence::bench::{
    ARMS, CRITERIA, EXERCISES, Exercise, PROFILE, Suite, report,
};
use engineering_intelligence::json::{self, Value};
use engineering_intelligence::scratch::Scratch;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

fn suite() -> Suite {
    Suite::new(checkout(), Path::new(PROGRAM)).unwrap()
}

fn exercise(name: &str) -> &'static Exercise {
    Exercise::find(name).unwrap()
}

fn assert_controls(suite: &Suite, exercise: &Exercise) {
    let name = exercise.name;
    let starter = suite.execute(exercise, &suite.starter(exercise)).unwrap();
    assert_eq!(starter.tests.len(), 3, "{name}");
    for (check, failure) in &starter.tests {
        let preserved = check.starts_with("preserve_");
        assert_eq!(failure.is_none(), preserved, "{name} {check}: {failure:?}");
        let built = !failure
            .as_ref()
            .is_some_and(|reason| reason.contains("does not"));
        assert!(built, "{name}: {failure:?}");
    }
    let reference = suite.execute(exercise, &suite.reference(exercise)).unwrap();
    assert!(reference.passed(), "{name}: {reference:?}");
    let timed = reference.workload_ms.is_some_and(|time| time > 0.0);
    assert_eq!(timed, name == "performance");
}

#[test]
fn starters_fail_the_requested_changes_and_references_pass() {
    let suite = suite();
    thread::scope(|scope| {
        for exercise in EXERCISES.iter().filter(|item| item.name != "android") {
            let suite = &suite;
            scope.spawn(move || assert_controls(suite, exercise));
        }
    });
}

#[test]
fn java_controls() {
    let suite = suite();
    let android = exercise("android");
    if let Err(reason) = suite.execute(android, &suite.starter(android)) {
        assert!(std::env::var_os("EI_REQUIRE_JDK").is_none(), "{reason}");
        eprintln!("skipped: {reason}");
        return;
    }
    assert_controls(&suite, android);
}

/// Runs a changed reference and returns the checks that fail.
fn failing(suite: &Suite, name: &str, before: &str, after: &str) -> Vec<String> {
    let exercise = exercise(name);
    let folder = Scratch::new().unwrap();
    let source = fs::read_to_string(suite.reference(exercise)).unwrap();
    let changed = source.replacen(before, after, 1);
    assert_ne!(changed, source, "{before:?} is not in the {name} reference");
    let path = folder.join(exercise.file);
    fs::write(&path, changed).unwrap();
    let outcome = suite.execute(exercise, &path).unwrap();
    let failed = outcome
        .tests
        .into_iter()
        .filter(|(_, reason)| reason.is_some());
    failed.map(|(check, _)| check).collect()
}

#[test]
fn plausible_mistakes_are_caught_by_exactly_the_intended_checks() {
    let suite = suite();
    let cases: [(&str, &str, &str, &[&str]); 8] = [
        // Marks the event as delivered before the receiver confirmed it.
        (
            "architecture",
            "            (self.deliver)(&event).map_err(OrderError::Delivery)?;\n",
            "            let sent = (self.deliver)(&event).map_err(OrderError::Delivery);\n",
            &["feature_retry"],
        ),
        // Accepts a second terminal callback for the same request.
        (
            "debugging",
            "        self.active = None;\n",
            "",
            &["feature_failure", "feature_repeated_query"],
        ),
        // Throws the fractional remainder away together with the dropped steps.
        (
            "game",
            "self.pending_ms = remainder % STEP_MS;",
            "self.pending_ms = if steps > MAX_STEPS { 0 } else { remainder % STEP_MS };",
            &["feature_stalls"],
        ),
        // Reports the library itself as the caller.
        (
            "maintenance",
            "#[track_caller]\n",
            "",
            &["feature_migration"],
        ),
        // Prefers the most recent row among equal scores.
        (
            "performance",
            "let key = (score, Reverse(position));",
            "let key = (score, Reverse(usize::MAX - position));",
            &["preserve_stability"],
        ),
        // Forgets the upper bound.
        (
            "security",
            "duration @ 0..=60_000",
            "duration @ 0..",
            &["feature_validation"],
        ),
        // Hides the label from everyone but the parser.
        (
            "ui",
            "<label for=\"email\">Email (required)</label>",
            "<!-- <label for=\"email\">Email (required)</label> -->",
            &["feature_label"],
        ),
        (
            "ui",
            "<p id=\"hint\">",
            "<p id=\"email\">",
            &["feature_description"],
        ),
    ];
    thread::scope(|scope| {
        for (name, before, after, expected) in cases {
            let suite = &suite;
            scope.spawn(move || {
                let failed = failing(suite, name, before, after);
                assert_eq!(failed, expected, "{name}: {after:?}");
            });
        }
    });
}

#[test]
fn unusable_submissions_count_as_failures_and_a_missing_compiler_does_not() {
    let mut suite = suite();
    suite.time_limit = Duration::from_secs(2);
    let game = exercise("game");
    let folder = Scratch::new().unwrap();
    let path = folder.join(game.file);
    let reference = fs::read_to_string(suite.reference(game)).unwrap();
    for (source, reason) in [
        ("pub struct Clock {".to_owned(), "does not compile"),
        ("pub struct Clock;".to_owned(), "does not fit the public"),
        (
            reference.replacen("if elapsed_ms < 0 {", "loop {} if elapsed_ms < 0 {", 1),
            "exceeded 2 seconds",
        ),
        (
            reference.replacen("if elapsed_ms", "std::process::exit(0); if elapsed_ms", 1),
            "stopped before every check reported",
        ),
    ] {
        fs::write(&path, source).unwrap();
        let outcome = suite.execute(game, &path).unwrap();
        for failure in outcome.tests.values() {
            let failure = failure.as_deref().unwrap_or("passed");
            assert!(failure.contains(reason), "{failure}");
        }
    }
    suite.compiler = "missing-rust-compiler".into();
    assert!(suite.execute(game, &suite.starter(game)).is_err());
}

struct Pair {
    folder: Scratch,
    suite: Suite,
    /// The arm that received the framework, and the other one.
    arms: [&'static str; 2],
}

impl Pair {
    fn new() -> Self {
        let folder = Scratch::new().unwrap();
        let suite = suite();
        let dest = folder.join("runs/pair");
        suite.prepare(exercise("game"), &dest).unwrap();
        assert!(suite.prepare(exercise("game"), &dest).is_err());
        let record = json::parse(&fs::read_to_string(dest.join("assignment.json")).unwrap());
        let record = record.unwrap();
        let framework = record.get("framework_arm").and_then(Value::as_str);
        let mut arms = ARMS;
        arms.sort_by_key(|arm| Some(*arm) != framework);
        fs::copy(
            suite.reference(exercise("game")),
            dest.join(arms[0]).join("clock.rs"),
        )
        .unwrap();
        Self {
            folder,
            suite,
            arms,
        }
    }

    fn dest(&self) -> PathBuf {
        self.folder.join("runs/pair")
    }

    fn report(&self) -> Result<Value, String> {
        report(&self.suite, &[self.dest()])
    }

    /// Fills the review sheet. Extra entries override the framework arm.
    fn review(&self, overrides: &str) {
        let list = |keys: &[&str], value: &str| {
            let entries: Vec<String> = keys.iter().map(|k| format!("\"{k}\": {value}")).collect();
            entries.join(", ")
        };
        let [framework, baseline] = self.arms;
        let profile = list(&PROFILE, "\"synthetic\"");
        let (accepted, rejected) = (list(&CRITERIA, "true"), list(&CRITERIA, "false"));
        let overrides = if overrides.is_empty() {
            "\"evidence\": \"unit test\", \"input_tokens\": 250".to_owned()
        } else {
            overrides.to_owned()
        };
        let sheet = format!(
            "{{\"profile\": {{{profile}}}, \
              \"{framework}\": {{{accepted}, {overrides}}}, \
              \"{baseline}\": {{{rejected}, \"evidence\": \"unit test\", \"input_tokens\": 150}}}}"
        );
        fs::write(self.dest().join("review.json"), sheet).unwrap();
    }
}

fn metric(report: &Value, metric: &str, key: &str) -> Option<f64> {
    let means = report.get("paired_means").unwrap();
    means.get(metric).unwrap().get(key).and_then(Value::as_f64)
}

#[test]
fn reports_compare_reviewed_pairs_and_notice_later_changes() {
    let pair = Pair::new();
    let (_, passed) = pair.suite.check(&pair.dest()).unwrap();
    assert!(!passed, "the untouched starter must fail");
    assert!(pair.report().unwrap_err().contains("profile"));
    pair.review("");
    let result = pair.report().unwrap();
    let delta = |name: &str| metric(&result, name, "delta").unwrap();
    assert_eq!(delta("task_completion"), 1.0);
    assert_eq!(delta("input_tokens"), 100.0);
    assert_eq!(delta("regression_rate"), 0.0);
    assert!((delta("test_pass_rate") - 2.0 / 3.0).abs() < 1e-9);
    assert!(delta("load_ms") > 0.0 && delta("context_bytes") > 1800.0);
    assert_eq!(metric(&result, "workload_ms", "n"), Some(0.0));
    assert_eq!(metric(&result, "workload_ms", "delta"), None);

    let twice = report(&pair.suite, &[pair.dest(), pair.dest()]);
    assert!(twice.unwrap_err().contains("unique"));
    let again = pair.suite.check(&pair.dest()).unwrap_err();
    assert!(again.contains("already exists"));
    fs::write(pair.dest().join("a/clock.rs"), "").unwrap();
    assert!(pair.report().unwrap_err().contains("changed after"));
}

#[test]
fn incomplete_or_invented_measurements_are_rejected() {
    let pair = Pair::new();
    pair.suite.check(&pair.dest()).unwrap();
    for (overrides, reason) in [
        ("\"evidence\": \"\", \"input_tokens\": 1", "evidence"),
        ("\"evidence\": \"x\", \"input_tokens\": -1", "input_tokens"),
        ("\"evidence\": \"x\", \"input_tokens\": 1.5", "input_tokens"),
        (
            "\"evidence\": \"x\", \"input_tokens\": true",
            "input_tokens",
        ),
        ("\"evidence\": \"x\", \"input_tokens\": NaN", "invalid JSON"),
        ("\"evidence\": \"x\", \"input_tokens\": null", "explain"),
        (
            "\"structure\": 1, \"evidence\": \"x\", \"input_tokens\": 1",
            "structure",
        ),
    ] {
        pair.review(overrides);
        let error = pair.report().unwrap_err();
        assert!(error.contains(reason), "{overrides}: {error}");
    }
    pair.review(
        "\"evidence\": \"x\", \"input_tokens\": null, \
         \"tokens_unavailable_reason\": \"harness has no telemetry\"",
    );
    let result = pair.report().unwrap();
    assert_eq!(metric(&result, "input_tokens", "n"), Some(0.0));
}

#[test]
fn prepared_guidance_tasks_and_records_must_stay_untouched() {
    let pair = Pair::new();
    for file in ["context.md", "a/TASK.md", "b/TASK.md", "assignment.json"] {
        let path = pair.dest().join(file);
        let original = fs::read(&path).unwrap();
        fs::write(&path, "{\"case\": \"game\"}").unwrap();
        assert!(pair.suite.check(&pair.dest()).is_err(), "{file}");
        fs::write(&path, original).unwrap();
    }
    fs::remove_file(pair.dest().join("a/clock.rs")).unwrap();
    let missing = pair.suite.check(&pair.dest()).unwrap_err();
    assert!(missing.contains("regular submission file"), "{missing}");
}

#[test]
fn field_trials_check_depth_and_atomic_replay() {
    let suite = suite();
    for (name, count, from, to, failed) in [
        (
            "build-plan",
            6,
            "error.push_str(name);",
            "",
            "feature_failure_order",
        ),
        (
            "replay",
            7,
            "if previous.edit != edit {",
            "if previous.edit.doc != edit.doc {",
            "feature_rollback",
        ),
    ] {
        let exercise = Exercise {
            name,
            file: "service.rs",
        };
        let reference = checkout()
            .join("benchmarks/references")
            .join(format!("{name}.rs"));
        let good = suite.execute(&exercise, &reference).unwrap();
        assert_eq!(good.tests.len(), count);
        assert!(good.passed(), "{name}: {good:?}");
        let bad = fs::read_to_string(&reference).unwrap().replace(from, to);
        let temp = Scratch::new().unwrap();
        let candidate = temp.join("service.rs");
        fs::write(&candidate, bad).unwrap();
        let broken = suite.execute(&exercise, &candidate).unwrap();
        assert!(broken.tests[failed].is_some(), "{name}: {broken:?}");
        assert!(
            broken
                .tests
                .iter()
                .any(|(key, v)| key.starts_with("preserve_") && v.is_none())
        );
    }
}
