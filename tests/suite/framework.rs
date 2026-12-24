//! Helpers: the program under test and a complete framework with a single skill.

use engineering_intelligence::catalog;
use engineering_intelligence::process;
use std::env::consts::EXE_SUFFIX;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::Duration;

pub const PROGRAM: &str = env!("CARGO_BIN_EXE_ei");

pub fn checkout() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// Sources that a test may change, small enough to install repeatedly.
pub fn create(parent: &Path) -> PathBuf {
    let root = parent.join("framework");
    let skill = root.join("skills/debugging-root-cause");
    fs::create_dir_all(skill.join("references")).unwrap();
    fs::create_dir_all(root.join("adapters")).unwrap();
    for file in [
        "SKILL.md",
        "ENGINEERING.md",
        "POLICY.md",
        "LICENSE",
        "adapters/project.md",
        "adapters/cursor.mdc",
    ] {
        fs::copy(checkout().join(file), root.join(file)).unwrap();
    }
    fs::write(skill.join("references/guide.md"), "# Reproduction\n").unwrap();
    fs::write(
        skill.join("SKILL.md"),
        "---\nname: debugging-root-cause\ndescription: \"Test routing\"\nmetadata:\n  \
         domain: \"debugging\"\n  triggers: \"debug|regression\"\n  requires: \"\"\n  \
         version: \"1.0.0\"\n  reviewed: \"2026-01-01\"\n---\n# Test case\n\
         [Reproduce](references/guide.md)\n",
    )
    .unwrap();
    catalog::write_index(&root).unwrap();
    root
}

/// A copy of the program that belongs to the given framework.
pub fn program_in(root: &Path) -> PathBuf {
    fs::create_dir_all(root.join("target")).unwrap();
    let program = root.join("target").join(format!("ei{EXE_SUFFIX}"));
    fs::copy(PROGRAM, &program).unwrap();
    program
}

pub fn run(program: impl AsRef<Path>, folder: &Path, arguments: &[&str]) -> Output {
    let mut command = Command::new(program.as_ref());
    command
        .args(arguments)
        .current_dir(folder)
        .env_remove("CODEX_THREAD_ID")
        .env_remove("GEMINI_CLI")
        .env_remove("EI_ROOT");
    process::output(&mut command, Duration::from_secs(60)).unwrap()
}

pub fn stdout(output: &Output) -> String {
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{}: {errors}", output.status);
    String::from_utf8(output.stdout.clone()).unwrap()
}

pub fn failure(output: &Output, status: i32) -> String {
    assert_eq!(output.status.code(), Some(status), "{output:?}");
    String::from_utf8(output.stderr.clone()).unwrap()
}
