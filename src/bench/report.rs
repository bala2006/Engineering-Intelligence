//! Validate each pair before summarizing its outcomes.

use super::suite::{ARMS, Assignment, CRITERIA, PROFILE, Suite, description, read};
use crate::json::{Value, object};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Settings that must agree before pairs may be averaged.
const SHARED: [&str; 7] = [
    "model",
    "harness",
    "tools",
    "settings",
    "budget",
    "environment",
    "framework_revision",
];

type Metrics = Vec<(&'static str, Option<f64>)>;

struct Pair {
    assignment: Assignment,
    profile: Value,
    baseline: Metrics,
    framework: Metrics,
}

fn mean(values: impl IntoIterator<Item = f64>) -> f64 {
    let (count, sum) = values
        .into_iter()
        .fold((0.0, 0.0), |(count, sum), value| (count + 1.0, sum + value));
    sum / count
}

fn score(
    suite: &Suite,
    assignment: &Assignment,
    review: &Value,
    checks: &Value,
    framework: bool,
) -> Result<Metrics, String> {
    let mut judged = Vec::new();
    for key in CRITERIA {
        let verdict = review.get(key).and_then(Value::as_bool);
        judged.push(verdict.ok_or_else(|| format!("{key} must be true or false"))?);
    }
    let [
        bug_1,
        bug_2,
        structure,
        maintainability,
        data,
        scope,
        accepted,
    ] = judged[..]
    else {
        return Err("incomplete review criteria".into());
    };
    let both = |first: bool, second: bool| Some(mean([f64::from(first), f64::from(second)]));
    description(review, "evidence").ok_or("supply evidence for the review")?;
    let tokens = match review.get("input_tokens") {
        None | Some(Value::Null) => {
            description(review, "tokens_unavailable_reason")
                .ok_or("explain missing token measurement")?;
            None
        }
        Some(count) => Some(
            count
                .as_i64()
                .filter(|count| *count > 0)
                .ok_or("input_tokens must be a positive integer")? as f64,
        ),
    };

    let expected: BTreeSet<String> = suite.names(assignment.exercise)?.into_iter().collect();
    let tests = checks
        .get("tests")
        .and_then(Value::as_object)
        .unwrap_or(&[]);
    let found: BTreeSet<String> = tests.iter().map(|(name, _)| name.clone()).collect();
    if found != expected || tests.len() != expected.len() {
        return Err("missing or unexpected test result".into());
    }
    let valid = |status: &Value| match status {
        Value::Null => true,
        Value::String(reason) => !reason.trim().is_empty(),
        _ => false,
    };
    if !tests.iter().all(|(_, status)| valid(status)) {
        return Err("invalid check status".into());
    }
    let passing = |prefix: &str| {
        let selected = tests.iter().filter(|(name, _)| name.starts_with(prefix));
        mean(selected.map(|(_, status)| f64::from(*status == Value::Null)))
    };
    let complete = tests.iter().all(|(_, status)| *status == Value::Null);
    let timing = match checks.get("workload_ms") {
        None | Some(Value::Null) => None,
        Some(value) => Some(
            value
                .as_f64()
                .filter(|time| *time > 0.0)
                .ok_or("invalid workload timing")?,
        ),
    };
    if timing.is_some() != (assignment.exercise.name == "performance" && complete) {
        return Err("missing or unexpected workload timing".into());
    }
    let overhead = |cost: f64| Some(if framework { cost } else { 0.0 });
    Ok(vec![
        ("correctness", Some(passing("feature_"))),
        ("test_pass_rate", Some(passing(""))),
        ("bug_detection", both(bug_1, bug_2)),
        ("regression_rate", Some(1.0 - passing("preserve_"))),
        ("architecture_quality", both(structure, maintainability)),
        ("security", both(data, scope)),
        ("workload_ms", timing),
        ("task_completion", Some(f64::from(complete && accepted))),
        ("input_tokens", tokens),
        ("load_ms", overhead(assignment.load_ms)),
        ("context_bytes", overhead(assignment.context_bytes as f64)),
    ])
}

fn pair(suite: &Suite, dest: &Path) -> Result<Pair, String> {
    let assignment = suite.assignment(dest)?;
    let review = read(&dest.join("review.json"))?;
    let profile = review.get("profile").cloned().unwrap_or(Value::Null);
    if let Some(key) = PROFILE
        .iter()
        .find(|key| description(&profile, key).is_none())
    {
        return Err(format!("incomplete experiment profile, describe {key}"));
    }
    let checks = read(&dest.join("checks.json"))?;
    if checks.get("sha256") != Some(&suite.fingerprint(dest, assignment.exercise)?) {
        return Err("assignment or submission changed after checks".into());
    }
    let arm = |framework: bool| {
        let name = ARMS
            .into_iter()
            .find(|arm| (*arm == assignment.framework_arm) == framework)
            .unwrap_or_default();
        let part = |value: &Value| value.get(name).cloned().unwrap_or(Value::Null);
        score(
            suite,
            &assignment,
            &part(&review),
            &part(&checks),
            framework,
        )
    };
    let (baseline, framework) = (arm(false)?, arm(true)?);
    Ok(Pair {
        assignment,
        profile,
        baseline,
        framework,
    })
}

pub fn report(suite: &Suite, directories: &[PathBuf]) -> Result<Value, String> {
    let mut pairs = Vec::new();
    for directory in directories {
        let pair = pair(suite, directory);
        pairs.push(pair.map_err(|error| format!("{}: {error}", directory.display()))?);
    }
    let ids: BTreeSet<&str> = pairs
        .iter()
        .map(|pair| pair.assignment.id.as_str())
        .collect();
    if pairs.is_empty() || ids.len() != pairs.len() {
        return Err("supply unique runs".into());
    }
    for key in SHARED {
        if pairs
            .iter()
            .any(|pair| pair.profile.get(key) != pairs[0].profile.get(key))
        {
            return Err(format!("mixed profiles for {key}"));
        }
    }
    let mut summary = Vec::new();
    for (index, (metric, _)) in pairs[0].framework.iter().enumerate() {
        let comparable: Vec<(f64, f64)> = pairs
            .iter()
            .filter_map(|pair| pair.baseline[index].1.zip(pair.framework[index].1))
            .collect();
        let mut entry = vec![("n".to_owned(), Value::from(comparable.len()))];
        if !comparable.is_empty() {
            let baseline = mean(comparable.iter().map(|(baseline, _)| *baseline));
            let framework = mean(comparable.iter().map(|(_, framework)| *framework));
            entry.push(("baseline".to_owned(), Value::from(baseline)));
            entry.push(("framework".to_owned(), Value::from(framework)));
            entry.push(("delta".to_owned(), Value::from(framework - baseline)));
        }
        summary.push(((*metric).to_owned(), Value::Object(entry)));
    }
    let metrics = |metrics: &Metrics| {
        let entries = metrics.iter();
        Value::Object(
            entries
                .map(|(name, value)| ((*name).to_owned(), Value::from(*value)))
                .collect(),
        )
    };
    let run = |pair: &Pair| {
        object([
            ("case", Value::from(pair.assignment.exercise.name)),
            ("id", Value::from(&pair.assignment.id)),
            ("suite_sha256", Value::from(&pair.assignment.suite_sha256)),
            ("profile", pair.profile.clone()),
            (
                "context_sha256",
                Value::from(&pair.assignment.context_sha256),
            ),
            ("baseline", metrics(&pair.baseline)),
            ("framework", metrics(&pair.framework)),
        ])
    };
    Ok(object([
        ("runs", pairs.iter().map(run).collect()),
        ("paired_means", Value::Object(summary)),
    ]))
}
