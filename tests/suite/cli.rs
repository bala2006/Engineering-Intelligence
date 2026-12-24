//! The command line as an agent sees it, started from an unrelated folder.

use crate::framework::{self, PROGRAM, checkout, failure, run, stdout};
use engineering_intelligence::json::{self, Value};
use engineering_intelligence::scratch::Scratch;
use std::fs;
use std::process::Command;

fn ei(arguments: &[&str]) -> std::process::Output {
    run(PROGRAM, &Scratch::new().unwrap(), arguments)
}

#[test]
fn load_prints_the_policy_and_exactly_the_routed_bytes() {
    let plan = json::parse(&stdout(&ei(&["route", "debug a regression", "--json"]))).unwrap();
    let loaded = stdout(&ei(&["load", "debug a regression"]));
    let policy = fs::read_to_string(checkout().join("POLICY.md")).unwrap();
    assert!(loaded.starts_with(policy.trim()));
    assert!(loaded.contains("<!-- skills/debugging-root-cause/SKILL.md -->"));
    assert_eq!(plan.get("bytes"), Some(&Value::from(loaded.len())));

    let summary = stdout(&ei(&["route", "race condition"]));
    assert!(summary.starts_with("debugging-root-cause -> debugging-races ("));
    let deep = stdout(&ei(&["load", "--deep=debugging-races"]));
    assert!(deep.contains("<!-- skills/debugging-races/references/guide.md -->"));
}

#[test]
fn a_leading_dash_is_a_task_after_the_separator() {
    let route = |arguments: &[&str]| stdout(&ei(arguments));
    let expected = route(&["route", "race condition"]);
    assert_eq!(route(&["route", "--", "--race condition"]), expected);
    assert_eq!(route(&["route", "--race condition"]), expected);
    assert!(route(&["route", "--", "--help"]).starts_with("reasoning-framing"));
}

#[test]
fn wrong_usage_and_failed_work_have_different_statuses() {
    for arguments in [
        &[][..],
        &["unknown"],
        &["load"],
        &["load", "  "],
        &["load", "one", "two"],
        &["load", "git", "--limit", "0"],
        &["load", "git", "--budget", "many"],
        &["load", "git", "--json"],
        &["load", "git", "--active", "debugging-races"],
        &["list", "--domain", "unknown"],
        &["audit", "--as-of", "2026-02-30"],
        &["validate", "extra"],
        &["install"],
        &["install", "--target", ".", "--harness", "unknown"],
        &["verify", "--target", ".", "--dry-run"],
        &["bench"],
        &["bench", "prepare", "unknown", "folder"],
    ] {
        assert!(
            failure(&ei(arguments), 2).starts_with("ei: "),
            "{arguments:?}"
        );
    }
    for arguments in [
        &["load", "--skill", "../x"][..],
        &["load", "--skill", "missing"],
        &["load", "git", "--budget", "10"],
        &["route", "--domain", "unknown", "task"],
        &["route", "--domain", "data", "Flutter"],
        &["verify", "--target", "."],
        &["install", "--target", "missing"],
    ] {
        assert!(
            failure(&ei(arguments), 1).starts_with("ei: "),
            "{arguments:?}"
        );
    }
}

#[test]
fn help_version_and_listings_describe_the_library() {
    assert!(stdout(&ei(&["--help"])).contains("Usage: ei COMMAND"));
    assert!(stdout(&ei(&["load", "-h"])).contains("--deep ID"));
    let version = stdout(&ei(&["--version"]));
    assert_eq!(version.trim(), env!("CARGO_PKG_VERSION"));
    assert_eq!(stdout(&ei(&["list"])).lines().count(), 20);
    let games = stdout(&ei(&["list", "--domain", "game"]));
    assert_eq!(games.lines().count(), 16);
    assert!(games.lines().all(|line| line.starts_with("game-")));
    let validated = stdout(&ei(&["validate"]));
    assert_eq!(validated, "Validated 101 skills in 20 domains.\n");
}

#[test]
fn audit_reports_old_and_future_reviews_with_a_status() {
    let old = ei(&["audit", "--as-of", "2200-01-01"]);
    assert_eq!(old.status.code(), Some(1));
    let due = json::parse(std::str::from_utf8(&old.stdout).unwrap()).unwrap();
    assert_eq!(due.as_object().unwrap().len(), 101);
    let future = ei(&["audit", "--as-of", "2000-01-01"]);
    assert_eq!(future.status.code(), Some(1));
    let distant = ["audit", "--as-of", "2200-01-01", "--days", "100000"];
    assert_eq!(stdout(&ei(&distant)), "{}\n");
}

#[test]
fn changed_sources_are_refused_until_the_index_is_rebuilt() {
    let folder = Scratch::new().unwrap();
    let root = framework::create(&folder);
    let program = framework::program_in(&root);
    let ei = |arguments: &[&str]| run(&program, &folder, arguments);
    let load = ["load", "--deep", "debugging-root-cause"];
    stdout(&ei(&load));
    for (file, before, after, expected) in [
        ("POLICY.md", "Frame", "Framed", "policy drift"),
        (
            "skills/debugging-root-cause/SKILL.md",
            "Test routing",
            "Other routing",
            "metadata drift",
        ),
        (
            "skills/debugging-root-cause/SKILL.md",
            "# Test case",
            "# Best case",
            "body drift",
        ),
        (
            "skills/debugging-root-cause/references/guide.md",
            "Reproduction",
            "Reproductions",
            "guide drift",
        ),
    ] {
        let path = root.join(file);
        let original = fs::read_to_string(&path).unwrap();
        fs::write(&path, original.replacen(before, after, 1)).unwrap();
        assert!(failure(&ei(&load), 1).contains(expected), "{file}");
        let validated = failure(&ei(&["validate"]), 1);
        assert!(validated.contains("catalog drift"), "{validated}");
        stdout(&ei(&["index"]));
        stdout(&ei(&load));
    }
    fs::remove_file(root.join("catalog.json")).unwrap();
    failure(&ei(&load), 1);
    stdout(&ei(&["index"]));
    stdout(&ei(&load));
    fs::write(root.join("ENGINEERING.md"), "# No policy\n").unwrap();
    assert!(failure(&ei(&["validate"]), 1).contains("entrypoint"));
}

#[test]
fn windows_line_endings_do_not_change_the_result() {
    let folder = Scratch::new().unwrap();
    let root = framework::create(&folder);
    let program = framework::program_in(&root);
    let load = || stdout(&run(&program, &folder, &["load", "debug"]));
    let expected = load();
    for file in [
        "POLICY.md",
        "skills/debugging-root-cause/SKILL.md",
        "catalog.json",
    ] {
        let text = fs::read_to_string(root.join(file)).unwrap();
        fs::write(root.join(file), text.replace('\n', "\r\n")).unwrap();
    }
    assert_eq!(load(), expected);
    stdout(&run(&program, &folder, &["validate"]));
}

#[test]
fn a_program_kept_elsewhere_needs_an_explicit_framework() {
    let folder = Scratch::new().unwrap();
    let root = framework::create(&folder);
    let lonely = framework::program_in(&folder.join("tools"));
    let missing = failure(&run(&lonely, &root, &["validate"]), 1);
    assert!(
        missing.contains("EI_ROOT"),
        "the working folder must not be trusted"
    );
    for (path, works) in [(root.clone(), true), (folder.join("tools"), false)] {
        let mut command = Command::new(&lonely);
        command.arg("validate").env("EI_ROOT", path);
        assert_eq!(command.output().unwrap().status.success(), works);
    }
}
