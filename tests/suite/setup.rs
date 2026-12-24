//! Setup and removal against disposable projects only.

use crate::framework::{self, PROGRAM, checkout, failure, run, stdout};
use engineering_intelligence::install::{HARNESSES, Setup};
use engineering_intelligence::scratch::Scratch;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const RUNTIME: &str = ".engineering-intelligence";

struct Fixture {
    folder: Scratch,
    source: PathBuf,
    target: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let folder = Scratch::new().unwrap();
        let source = framework::create(&folder);
        let target = folder.join("work tree");
        fs::create_dir(&target).unwrap();
        Self {
            folder,
            source,
            target,
        }
    }

    fn setup(&self) -> Setup {
        self.setup_with(fs::read(PROGRAM).unwrap())
    }

    fn setup_with(&self, binary: Vec<u8>) -> Setup {
        Setup::new(&self.source, &self.target, binary).unwrap()
    }

    fn runtime(&self, file: &str) -> PathBuf {
        self.target.join(RUNTIME).join(file)
    }

    fn assert_empty(&self) {
        let left: Vec<_> = fs::read_dir(&self.target).unwrap().collect();
        assert!(left.is_empty(), "{left:?}");
    }
}

#[test]
fn every_harness_installs_verifies_and_leaves_no_trace() {
    let fixture = Fixture::new();
    let setup = fixture.setup();
    for harness in &HARNESSES {
        setup.install(harness.name, false).unwrap();
        assert_eq!(setup.verify().unwrap(), harness.name);
        if let Some(path) = harness.pointer {
            let body = fs::read_to_string(fixture.target.join(path)).unwrap();
            assert!(body.contains(".engineering-intelligence/ENGINEERING.md"));
            assert!(body.contains("POLICY.md"));
            assert_eq!(body.contains("alwaysApply: true"), harness.name == "cursor");
        }
        setup.uninstall(false).unwrap();
        fixture.assert_empty();
    }
}

#[test]
fn the_host_is_detected_only_when_it_is_unambiguous() {
    let fixture = Fixture::new();
    let detect = |session: &[(&str, &str)]| {
        let program = framework::program_in(&fixture.source);
        let mut command = Command::new(program);
        command.args(["install", "--dry-run", "--target"]);
        command.arg(&fixture.target);
        command.env("CODEX_THREAD_ID", "").env("GEMINI_CLI", "");
        command.envs(session.iter().copied());
        let output = stdout(&command.output().unwrap());
        let name = output
            .lines()
            .find_map(|line| line.strip_prefix("Harness: "));
        name.unwrap().to_owned()
    };
    assert_eq!(detect(&[]), "manual");
    fs::create_dir(fixture.target.join(".cursor")).unwrap();
    assert_eq!(detect(&[]), "cursor");
    fs::create_dir(fixture.target.join(".cline")).unwrap();
    assert_eq!(detect(&[]), "manual");
    assert_eq!(detect(&[("CODEX_THREAD_ID", "present")]), "codex");
    assert_eq!(detect(&[("GEMINI_CLI", "1")]), "gemini");
    let both = [("CODEX_THREAD_ID", "present"), ("GEMINI_CLI", "1")];
    assert_eq!(detect(&both), "manual");
}

#[test]
fn existing_instructions_are_never_replaced_or_shadowed() {
    for (existing, harnesses) in [
        ("CLAUDE.md", &["claude", "opencode", "codex", "agents"][..]),
        ("AGENTS.md", &["claude", "codex"]),
        ("AGENTS.override.md", &["codex"]),
        ("GEMINI.md", &["gemini"]),
        (".clinerules", &["cline"]),
    ] {
        let fixture = Fixture::new();
        let setup = fixture.setup();
        let path = fixture.target.join(existing);
        fs::write(&path, "custom\r\n").unwrap();
        for harness in harnesses {
            setup.install(harness, false).unwrap();
            setup.install(harness, false).unwrap();
            assert_eq!(setup.verify().unwrap(), "manual", "{harness}");
            assert_eq!(fs::read_dir(&fixture.target).unwrap().count(), 2);
            setup.uninstall(false).unwrap();
            assert_eq!(fs::read_to_string(&path).unwrap(), "custom\r\n");
        }
    }
}

#[test]
fn previews_and_repeats_do_not_write() {
    let fixture = Fixture::new();
    let setup = fixture.setup();
    setup.install("cursor", true).unwrap();
    fixture.assert_empty();
    fs::create_dir(fixture.target.join(".cursor")).unwrap();
    setup.install("cursor", false).unwrap();
    let modified = || {
        let policy = fs::metadata(fixture.runtime("POLICY.md")).unwrap();
        policy.modified().unwrap()
    };
    let before = modified();
    setup.install("auto", false).unwrap();
    setup.install("cursor", true).unwrap();
    setup.uninstall(true).unwrap();
    assert_eq!(modified(), before);
    assert!(setup.install("cline", false).is_err());
    let other = fixture.target.join(".cursor/rules/other.mdc");
    fs::write(&other, "keep").unwrap();
    setup.uninstall(false).unwrap();
    assert_eq!(fs::read_to_string(&other).unwrap(), "keep");
    assert!(!fixture.target.join(RUNTIME).exists());
}

#[test]
fn edits_and_unknown_files_block_verification_and_removal() {
    let fixture = Fixture::new();
    let setup = fixture.setup();
    setup.install("gemini", false).unwrap();
    let edited = "{\"harness\":\"../../other\"}";
    for path in [
        fixture.target.join("GEMINI.md"),
        fixture.runtime("POLICY.md"),
        fixture.runtime("installation.json"),
        fixture.runtime(&format!("bin/ei{}", std::env::consts::EXE_SUFFIX)),
    ] {
        let original = fs::read(&path).unwrap();
        fs::write(&path, edited).unwrap();
        assert!(setup.verify().is_err());
        assert!(setup.uninstall(false).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), edited);
        fs::write(&path, original).unwrap();
    }
    let extra = fixture.runtime("skills/notes.txt");
    fs::write(&extra, "mine").unwrap();
    assert!(setup.uninstall(false).unwrap_err().contains("Unexpected"));
    assert!(extra.exists() && fixture.target.join("GEMINI.md").exists());
    fs::remove_file(extra).unwrap();
    setup.uninstall(false).unwrap();
    fixture.assert_empty();
}

#[test]
fn foreign_runtimes_and_broken_checkouts_are_refused() {
    let fixture = Fixture::new();
    let runtime = fixture.target.join(RUNTIME);
    fs::create_dir(&runtime).unwrap();
    assert!(fixture.setup().install("codex", false).is_err());
    fs::write(
        runtime.join("installation.json"),
        "{\"format\": 1, \"harness\": \"manual\", \"created_dirs\": 0}\n",
    )
    .unwrap();
    let error = fixture.setup().uninstall(false).unwrap_err();
    assert!(error.contains("Python"), "{error}");
    fs::remove_dir_all(&runtime).unwrap();

    fs::write(fixture.source.join("catalog.json"), "{}").unwrap();
    let error = fixture.setup().install("cursor", false).unwrap_err();
    assert!(error.contains("validate failed"), "{error}");
    fixture.assert_empty();
}

#[test]
fn an_interrupted_setup_can_be_removed() {
    let fixture = Fixture::new();
    let setup = fixture.setup();
    setup.install("cursor", false).unwrap();
    fs::remove_file(
        fixture
            .target
            .join(".cursor/rules/engineering-intelligence.mdc"),
    )
    .unwrap();
    fs::remove_file(fixture.runtime("skills/debugging-root-cause/references/guide.md")).unwrap();
    let skill = fixture.runtime("skills/debugging-root-cause/SKILL.md");
    let text = fs::read(&skill).unwrap();
    fs::write(&skill, &text[..text.len() / 2]).unwrap();
    assert!(setup.verify().is_err());
    assert!(setup.install("cursor", false).is_err());
    setup.uninstall(false).unwrap();
    fixture.assert_empty();
}

#[test]
fn a_rebuilt_checkout_can_remove_but_not_vouch_for_an_older_binary() {
    let fixture = Fixture::new();
    fixture.setup().install("codex", false).unwrap();
    let mut rebuilt = fs::read(PROGRAM).unwrap();
    rebuilt.push(0);
    let setup = fixture.setup_with(rebuilt);
    let error = setup.verify().unwrap_err();
    assert!(error.contains("rebuilt"), "{error}");
    setup.uninstall(false).unwrap();
    fixture.assert_empty();
}

#[test]
fn a_failed_removal_restores_what_was_already_deleted() {
    let fixture = Fixture::new();
    let setup = fixture.setup();
    setup.install("cursor", false).unwrap();
    let locked = fixture.runtime("skills/debugging-root-cause");
    let file = locked.join("SKILL.md");
    let Some(lock) = lock(&file, &locked) else {
        eprintln!("skipped: this account may delete files from read-only folders");
        return;
    };
    assert!(setup.uninstall(false).is_err());
    drop(lock);
    assert_eq!(setup.verify().unwrap(), "cursor");
    setup.uninstall(false).unwrap();
    fixture.assert_empty();
}

/// Keeps a file from being deleted while it stays readable.
#[cfg(windows)]
fn lock(file: &Path, _: &Path) -> Option<fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    let share_read = 1;
    let mut options = fs::OpenOptions::new();
    options.read(true).share_mode(share_read).open(file).ok()
}

#[cfg(unix)]
fn lock(_: &Path, folder: &Path) -> Option<impl Drop> {
    use std::os::unix::fs::PermissionsExt;
    struct ReadOnly(PathBuf);
    impl Drop for ReadOnly {
        fn drop(&mut self) {
            fs::set_permissions(&self.0, fs::Permissions::from_mode(0o755)).unwrap();
        }
    }
    fs::set_permissions(folder, fs::Permissions::from_mode(0o555)).unwrap();
    let guard = ReadOnly(folder.to_path_buf());
    fs::write(folder.join("probe"), "")
        .is_err()
        .then_some(guard)
}

#[test]
fn links_are_never_followed() {
    let fixture = Fixture::new();
    let elsewhere = fixture.folder.join("unrelated");
    fs::create_dir(&elsewhere).unwrap();
    link(&elsewhere, &fixture.target.join(".cursor"));
    let error = fixture.setup().install("cursor", false).unwrap_err();
    assert!(error.contains("Refusing a link"), "{error}");
    assert_eq!(fs::read_dir(&elsewhere).unwrap().count(), 0);
    assert!(!fixture.target.join(RUNTIME).exists());

    let alias = fixture.folder.join("alias");
    link(&fixture.target, &alias);
    let error = Setup::new(&fixture.source, &alias, Vec::new()).err();
    assert!(error.unwrap().contains("Refusing a link"));
}

/// Junctions need no special rights on Windows, unlike symbolic links.
#[cfg(windows)]
fn link(target: &Path, link: &Path) {
    let mut command = Command::new("cmd");
    command.args(["/C", "mklink", "/J"]).arg(link).arg(target);
    assert!(command.output().unwrap().status.success());
}

#[cfg(unix)]
fn link(target: &Path, link: &Path) {
    std::os::unix::fs::symlink(target, link).unwrap();
}

#[test]
fn the_framework_does_not_install_into_itself() {
    let fixture = Fixture::new();
    for target in ["", "skills", "skills/debugging-root-cause"] {
        let target = fixture.source.join(target);
        assert!(Setup::new(&fixture.source, &target, Vec::new()).is_err());
    }
    fixture.setup().install("manual", false).unwrap();
    let runtime = fixture.target.join(RUNTIME);
    let error = Setup::new(&runtime, &fixture.target, Vec::new()).err();
    assert!(error.unwrap().contains("reviewed checkout"));
}

#[test]
fn the_real_checkout_works_from_the_command_line() {
    let folder = Scratch::new().unwrap();
    let target = folder.join("project");
    fs::create_dir(&target).unwrap();
    let ei = |arguments: &[&str]| run(PROGRAM, &folder, arguments);
    let installed = stdout(&ei(&[
        "install",
        "--target",
        "project",
        "--harness",
        "codex",
    ]));
    assert!(
        installed.contains("Installed and verified 210 files"),
        "{installed}"
    );
    assert!(stdout(&ei(&["verify", "--target", "project"])).contains("Verified"));

    let own = target.join(RUNTIME).join("bin").join("ei");
    let loaded = stdout(&run(&own, &target, &["load", "--", "race condition"]));
    assert!(loaded.contains("skills/debugging-races/SKILL.md"));
    let refused = failure(&run(&own, &target, &["uninstall", "--target", "."]), 1);
    assert!(refused.contains("reviewed checkout"), "{refused}");

    stdout(&ei(&["uninstall", "--target", "project", "--dry-run"]));
    assert!(target.join("AGENTS.md").exists());
    stdout(&ei(&["uninstall", "--target", "project"]));
    assert_eq!(fs::read_dir(&target).unwrap().count(), 0);
    assert!(checkout().join("adapters").is_dir());
}
