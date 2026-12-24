//! Project-local setup. Keep the reviewed checkout for verification and removal.

use crate::args::{Args, Failure, usage};
use crate::json::{self, Value, object};
use crate::{process, sha256};
use std::collections::{BTreeSet, HashSet};
use std::ffi::OsStr;
use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

const RUNTIME: &str = ".engineering-intelligence";
const RECEIPT: &str = ".engineering-intelligence/installation.json";
const BINARY: &str = if cfg!(windows) {
    ".engineering-intelligence/bin/ei.exe"
} else {
    ".engineering-intelligence/bin/ei"
};
const ROOT_FILES: [&str; 5] = [
    "SKILL.md",
    "ENGINEERING.md",
    "POLICY.md",
    "catalog.json",
    "LICENSE",
];

#[derive(Debug)]
pub struct Harness {
    pub name: &'static str,
    /// Project file that the host reads by itself.
    pub pointer: Option<&'static str>,
    /// Top-level names that suggest this host is in use.
    hints: &'static [&'static str],
}

const fn harness(
    name: &'static str,
    pointer: Option<&'static str>,
    hints: &'static [&'static str],
) -> Harness {
    Harness {
        name,
        pointer,
        hints,
    }
}

static MANUAL: Harness = harness("manual", None, &[]);

pub static HARNESSES: [Harness; 9] = [
    harness(
        "codex",
        Some("AGENTS.md"),
        &[".codex", "AGENTS.override.md"],
    ),
    harness(
        "opencode",
        Some("AGENTS.md"),
        &[".opencode", "opencode.json", "opencode.jsonc"],
    ),
    harness("agents", Some("AGENTS.md"), &[]),
    harness("claude", Some("CLAUDE.md"), &[".claude", "CLAUDE.md"]),
    harness("gemini", Some("GEMINI.md"), &[".gemini", "GEMINI.md"]),
    harness(
        "cursor",
        Some(".cursor/rules/engineering-intelligence.mdc"),
        &[".cursor"],
    ),
    harness(
        "cline",
        Some(".clinerules/engineering-intelligence.md"),
        &[".cline", ".clinerules"],
    ),
    harness("aider", None, &[".aider.conf.yml"]),
    harness("manual", None, &[]),
];

fn find(name: &str) -> Option<&'static Harness> {
    HARNESSES.iter().find(|harness| harness.name == name)
}

/// Paths relative to the project, in installation order.
type Files = Vec<(PathBuf, Vec<u8>)>;

struct Receipt {
    harness: &'static Harness,
    /// How many parents of the pointer setup had to create.
    created_dirs: usize,
    binary_sha256: String,
}

impl Receipt {
    fn to_bytes(&self) -> Vec<u8> {
        let value = object([
            ("format", Value::from(2_usize)),
            ("harness", Value::from(self.harness.name)),
            ("created_dirs", Value::from(self.created_dirs)),
            ("binary_sha256", Value::from(&self.binary_sha256)),
        ]);
        (json::stringify(&value) + "\n").into_bytes()
    }

    fn parse(bytes: &[u8]) -> Result<Self, String> {
        let value = std::str::from_utf8(bytes)
            .ok()
            .and_then(|text| json::parse(text).ok())
            .unwrap_or(Value::Null);
        if value.get("format").and_then(Value::as_i64) == Some(1) {
            return Err(
                "This runtime comes from the earlier Python version. Remove it with \
                 'install.py uninstall' from the revision that installed it."
                    .into(),
            );
        }
        Self::from_value(&value)
            .filter(|receipt| receipt.to_bytes() == bytes)
            .ok_or_else(|| "Invalid installation record. Restore it before retrying.".to_owned())
    }

    fn from_value(value: &Value) -> Option<Self> {
        let harness = find(value.get("harness")?.as_str()?)?;
        let created_dirs = usize::try_from(value.get("created_dirs")?.as_i64()?).ok()?;
        let folders = harness.pointer.map_or(0, |path| parents(path).len());
        (created_dirs <= folders).then_some(Self {
            harness,
            created_dirs,
            binary_sha256: value.get("binary_sha256")?.as_str()?.to_owned(),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Missing,
    Directory,
    File,
}

fn describe(path: &Path, error: &io::Error) -> String {
    format!("{}: {error}", path.display())
}

fn kind(path: &Path) -> Result<Kind, String> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Kind::Missing),
        Err(error) => return Err(describe(path, &error)),
    };
    if metadata.is_symlink() || is_reparse_point(&metadata) {
        let path = path.display();
        return Err(format!("Refusing a link or reparse point at {path}"));
    }
    if metadata.is_dir() {
        Ok(Kind::Directory)
    } else if metadata.is_file() {
        Ok(Kind::File)
    } else {
        Err(format!("Unexpected file type at {}", path.display()))
    }
}

#[cfg(windows)]
fn is_reparse_point(metadata: &fs::Metadata) -> bool {
    std::os::windows::fs::MetadataExt::file_attributes(metadata) & 0x400 != 0
}

#[cfg(not(windows))]
fn is_reparse_point(_: &fs::Metadata) -> bool {
    false
}

fn regular(path: &Path) -> Result<Vec<u8>, String> {
    if kind(path)? != Kind::File {
        return Err(format!("Expected a regular file at {}", path.display()));
    }
    fs::read(path).map_err(|error| describe(path, &error))
}

/// Everything below a directory, parents first.
fn walk(directory: &Path) -> Result<Vec<PathBuf>, String> {
    let failed = |error: io::Error| describe(directory, &error);
    let mut children = Vec::new();
    for entry in fs::read_dir(directory).map_err(failed)? {
        children.push(entry.map_err(failed)?.path());
    }
    children.sort();
    let mut found = Vec::new();
    for child in children {
        let nested = kind(&child)? == Kind::Directory;
        found.push(child);
        if nested {
            found.append(&mut walk(&found[found.len() - 1])?);
        }
    }
    Ok(found)
}

/// Relative parents of a relative path, outermost first.
fn parents<P: AsRef<Path> + ?Sized>(path: &P) -> Vec<&Path> {
    let mut parents: Vec<&Path> = path.as_ref().ancestors().skip(1).collect();
    parents.retain(|parent| !parent.as_os_str().is_empty());
    parents.reverse();
    parents
}

struct Installed {
    harness: &'static Harness,
    /// Managed files that are present. The record comes first.
    files: Files,
    /// Directories that belong to setup, parents first.
    directories: BTreeSet<PathBuf>,
}

pub struct Setup {
    source: PathBuf,
    target: PathBuf,
    binary: Vec<u8>,
}

impl Setup {
    pub fn new(source: &Path, target: &Path, binary: Vec<u8>) -> Result<Self, String> {
        let target = std::path::absolute(target).map_err(|error| describe(target, &error))?;
        for path in target.ancestors().collect::<Vec<_>>().into_iter().rev() {
            if kind(path)? != Kind::Directory {
                let target = target.display();
                return Err(format!("Target must be an existing directory: {target}"));
            }
        }
        let resolve = |path: &Path| path.canonicalize().map_err(|error| describe(path, &error));
        let (framework, project) = (resolve(source)?, resolve(&target)?);
        let inside = |part: &str| project.starts_with(framework.join(part));
        if project == framework || inside("skills") || inside("src") {
            return Err("Choose a separate project, outside the framework itself.".into());
        }
        if kind(&source.join("adapters"))? != Kind::Directory {
            return Err("Run setup from the reviewed checkout, not from a runtime.".into());
        }
        Ok(Self {
            source: source.to_path_buf(),
            target,
            binary,
        })
    }

    /// Refuses links anywhere between the project root and the path.
    fn state(&self, path: &Path) -> Result<Kind, String> {
        for parent in parents(path) {
            match kind(&self.target.join(parent))? {
                Kind::Directory => {}
                Kind::Missing => return Ok(Kind::Missing),
                Kind::File => {
                    return Err(format!("Expected a directory at {}", parent.display()));
                }
            }
        }
        kind(&self.target.join(path))
    }

    fn payload(&self) -> Result<Files, String> {
        let mut files = Files::new();
        for name in ROOT_FILES {
            let data = regular(&self.source.join(name))?;
            if data.is_empty() {
                return Err(format!("Empty {name} in the checkout"));
            }
            files.push((Path::new(RUNTIME).join(name), data));
        }
        for path in walk(&self.source.join("skills"))? {
            let extension = path.extension().and_then(OsStr::to_str);
            if matches!(extension, Some("md" | "json")) && kind(&path)? == Kind::File {
                let relative = path.strip_prefix(&self.source).unwrap_or(&path);
                files.push((Path::new(RUNTIME).join(relative), regular(&path)?));
            }
        }
        files.push((BINARY.into(), self.binary.clone()));
        Ok(files)
    }

    fn pointer(&self, harness: &Harness) -> Result<Option<(PathBuf, Vec<u8>)>, String> {
        let Some(path) = harness.pointer else {
            return Ok(None);
        };
        let mut body = regular(&self.source.join("adapters/project.md"))?;
        if path.ends_with(".mdc") {
            let header = regular(&self.source.join("adapters/cursor.mdc"))?;
            body = [header.trim_ascii_end(), b"\n\n", &body].concat();
        }
        Ok(Some((path.into(), body)))
    }

    /// Treats session hints as stronger than repository conventions.
    fn detect(&self) -> Result<&'static Harness, String> {
        let session = |harness: &&Harness| match harness.name {
            "codex" => std::env::var_os("CODEX_THREAD_ID").is_some_and(|id| !id.is_empty()),
            "gemini" => std::env::var_os("GEMINI_CLI").is_some_and(|value| value == "1"),
            _ => false,
        };
        let mut found: Vec<&'static Harness> = HARNESSES.iter().filter(session).collect();
        if found.is_empty() {
            let failed = |error: io::Error| describe(&self.target, &error);
            let mut names = HashSet::new();
            for entry in fs::read_dir(&self.target).map_err(failed)? {
                names.insert(entry.map_err(failed)?.file_name());
            }
            found.extend(HARNESSES.iter().filter(|harness| {
                let mut hints = harness.hints.iter();
                hints.any(|hint| names.contains(OsStr::new(hint)))
            }));
        }
        Ok(match found[..] {
            [only] => only,
            _ => &MANUAL,
        })
    }

    /// Falls back to manual activation instead of touching or shadowing existing instructions.
    fn select(&self, requested: &str) -> Result<&'static Harness, String> {
        let harness = match requested {
            "auto" => self.detect()?,
            name => find(name).ok_or_else(|| format!("unknown harness {name:?}"))?,
        };
        let Some(pointer) = harness.pointer else {
            return Ok(harness);
        };
        // Some hosts read AGENTS.md and CLAUDE.md and prefer one of them.
        let shadows: &[&str] = match pointer {
            "AGENTS.md" => &["AGENTS.md", "AGENTS.override.md", "CLAUDE.md"],
            "CLAUDE.md" => &["CLAUDE.md", "AGENTS.md", ".claude/CLAUDE.md"],
            _ => &[pointer],
        };
        for path in shadows.iter().map(Path::new) {
            for part in parents(path).into_iter().chain([path]) {
                let state = kind(&self.target.join(part))?;
                if state == Kind::Missing {
                    break;
                }
                if state == Kind::File || part == path {
                    let part = part.display();
                    println!("Keeping {part} intact. Using manual activation.");
                    return Ok(&MANUAL);
                }
            }
        }
        Ok(harness)
    }

    /// Rebuilds every allowed path from the trusted checkout, never from the installed record.
    ///
    /// Removal also accepts missing and cut-off files, to clear an interrupted setup, and the
    /// recorded binary, to work after the checkout was rebuilt. It never executes that binary.
    fn inspect(&self, removal: bool) -> Result<Installed, String> {
        let runtime = self.target.join(RUNTIME);
        if kind(&runtime)? != Kind::Directory {
            let runtime = runtime.display();
            return Err(format!("Expected an installed runtime at {runtime}"));
        }
        let record = regular(&self.target.join(RECEIPT))?;
        let receipt = Receipt::parse(&record)?;
        let mut expected = vec![(PathBuf::from(RECEIPT), record)];
        expected.append(&mut self.payload()?);
        let mut directories: BTreeSet<PathBuf> = expected
            .iter()
            .flat_map(|(path, _)| parents(path))
            .map(Path::to_path_buf)
            .collect();
        if let Some(pointer) = self.pointer(receipt.harness)? {
            let folders = parents(&pointer.0);
            let created = &folders[folders.len() - receipt.created_dirs..];
            directories.extend(created.iter().map(|path| path.to_path_buf()));
            expected.push(pointer);
        }
        let mut files = Files::new();
        for (path, data) in expected {
            if self.state(&path)? == Kind::Missing {
                if removal {
                    continue;
                }
                let path = path.display();
                return Err(format!(
                    "Missing {path}. If setup was interrupted, uninstall and install again."
                ));
            }
            let actual = regular(&self.target.join(&path))?;
            let recorded =
                path == Path::new(BINARY) && sha256::hex(&actual) == receipt.binary_sha256;
            if recorded && !removal && actual != data {
                return Err(
                    "The checkout was rebuilt with a different result since setup. \
                     Uninstall and install again to verify it."
                        .into(),
                );
            }
            if actual != data && !(removal && (recorded || data.starts_with(&actual))) {
                let path = path.display();
                return Err(format!(
                    "Changed {path}. Preserve edits and use the original checkout."
                ));
            }
            files.push((path, actual));
        }
        let managed: HashSet<&Path> = files
            .iter()
            .map(|(path, _)| path.as_path())
            .chain(directories.iter().map(PathBuf::as_path))
            .collect();
        for entry in walk(&runtime)? {
            if !managed.contains(entry.strip_prefix(&self.target).unwrap_or(&entry)) {
                let entry = entry.display();
                return Err(format!(
                    "Unexpected installed path {entry}. Preserve it before retrying."
                ));
            }
        }
        Ok(Installed {
            harness: receipt.harness,
            files,
            directories,
        })
    }

    /// Runs the installed program itself, after its files were compared.
    fn smoke(&self) -> Result<(), String> {
        let program = self.target.join(BINARY);
        let run = |arguments: &[&str]| {
            let mut command = Command::new(&program);
            command.args(arguments).current_dir(&self.target);
            let output = process::output(&mut command, Duration::from_secs(45))
                .map_err(|error| describe(&program, &error))?;
            if !output.status.success() {
                let reason = String::from_utf8_lossy(&output.stderr).trim().to_owned();
                return Err(format!("{} failed: {reason}", arguments[0]));
            }
            String::from_utf8(output.stdout).map_err(|error| error.to_string())
        };
        run(&["validate"])?;
        let master = fs::read_to_string(self.target.join(RUNTIME).join("SKILL.md"))
            .map_err(|e| e.to_string())?;
        if ![
            "name: engineering-intelligence",
            "POLICY.md",
            "registry discover",
            "registry get",
        ]
        .iter()
        .all(|key| master.contains(key))
        {
            return Err("invalid master skill".into());
        }
        let candidates = json::parse(&run(&[
            "registry",
            "discover",
            "--domain",
            "debugging",
            "--query",
            "root-cause",
        ])?)?;
        if !candidates
            .get("data")
            .and_then(|d| d.get("candidates"))
            .and_then(Value::as_array)
            .is_some_and(|v| {
                v.iter().any(|item| {
                    item.get("id").and_then(Value::as_str) == Some("debugging-root-cause")
                })
            })
        {
            return Err("registry discovery failed".into());
        }
        let plan = json::parse(&run(&["registry", "resolve", "debugging-root-cause"])?)?;
        let skills = plan.get("data").and_then(Value::as_array).unwrap_or(&[]);
        if !skills.contains(&Value::from("debugging-root-cause")) {
            return Err("registry did not resolve debugging-root-cause".into());
        }
        let policy = regular(&self.target.join(RUNTIME).join("POLICY.md"))?;
        let docs = json::parse(&run(&["registry", "get", "debugging-root-cause"])?)?;
        if docs
            .get("data")
            .and_then(Value::as_array)
            .and_then(|items| items.last())
            .and_then(|doc| doc.get("content"))
            .and_then(Value::as_str)
            .is_none_or(str::is_empty)
        {
            return Err("registry returned no instructions".into());
        }
        let loaded = run(&["load", "--skill", "debugging-root-cause"])?.into_bytes();
        let marker = b"skills/debugging-root-cause/SKILL.md";
        if !loaded.starts_with(policy.trim_ascii())
            || !loaded.windows(marker.len()).any(|part| part == marker)
        {
            return Err("load did not include the policy and debugging-root-cause".into());
        }
        Ok(())
    }

    /// Never replaces an existing path, even if another setup wins a race.
    fn write(&self, path: &Path, data: &[u8]) -> Result<(), String> {
        let full = self.target.join(path);
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        if path == Path::new(BINARY) {
            std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o755);
        }
        options
            .open(&full)
            .and_then(|mut file| file.write_all(data))
            .map_err(|error| describe(&full, &error))
    }

    fn create(
        &self,
        files: &Files,
        check: impl FnOnce() -> Result<(), String>,
    ) -> Result<(), String> {
        let (mut folders, mut written) = (Vec::new(), Vec::new());
        let mut write_all = || {
            for (path, data) in files {
                for parent in parents(path) {
                    if kind(&self.target.join(parent))? == Kind::Missing {
                        let full = self.target.join(parent);
                        fs::create_dir(&full).map_err(|error| describe(&full, &error))?;
                        folders.push(parent);
                    }
                }
                if self.state(path)? != Kind::Missing {
                    return Err(format!("{} appeared during setup", path.display()));
                }
                written.push((path, data));
                self.write(path, data)?;
            }
            Ok(())
        };
        let result = write_all().and_then(|()| check());
        if result.is_err() {
            for (path, data) in written.into_iter().rev() {
                let full = self.target.join(path);
                // A file with other content belongs to someone else by now.
                if self.state(path) == Ok(Kind::File)
                    && regular(&full).is_ok_and(|actual| data.starts_with(&actual))
                {
                    let _ = fs::remove_file(full);
                }
            }
            self.remove_empty(folders.into_iter().rev());
        }
        result
    }

    fn remove_empty<'a>(&self, folders: impl IntoIterator<Item = &'a Path>) {
        for folder in folders {
            // The call itself refuses a directory that still has content.
            if self.state(folder) == Ok(Kind::Directory) {
                let _ = fs::remove_dir(self.target.join(folder));
            }
        }
    }

    pub fn install(&self, requested: &str, dry_run: bool) -> Result<(), String> {
        let target = self.target.display();
        if kind(&self.target.join(RUNTIME))? != Kind::Missing {
            let installed = self.inspect(false)?.harness;
            let unchanged = requested == "auto"
                || requested == installed.name
                || (installed.name == MANUAL.name && self.select(requested)?.name == MANUAL.name);
            if !unchanged {
                let name = installed.name;
                return Err(format!(
                    "Already installed for {name}. Uninstall first to change adapters."
                ));
            }
            activation(installed);
            if dry_run {
                println!("Files already match. No changes or execution.");
            } else {
                self.smoke()?;
                println!("Existing installation verified. No changes.");
            }
            return Ok(());
        }
        let harness = self.select(requested)?;
        let pointer = self.pointer(harness)?;
        let mut created_dirs = 0;
        for folder in pointer.iter().flat_map(|(path, _)| parents(path)) {
            created_dirs += usize::from(kind(&self.target.join(folder))? == Kind::Missing);
        }
        let receipt = Receipt {
            harness,
            created_dirs,
            binary_sha256: sha256::hex(&self.binary),
        };
        // The record is written first, so that removal can clear a setup interrupted later.
        let mut files = vec![(PathBuf::from(RECEIPT), receipt.to_bytes())];
        files.append(&mut self.payload()?);
        files.extend(pointer);
        activation(harness);
        let count = files.len();
        if dry_run {
            println!("Would create {count} files in {target}. No changes or execution.");
            return Ok(());
        }
        self.create(&files, || {
            self.inspect(false)?;
            self.smoke()
        })?;
        println!("Installed and verified {count} files in {target}.");
        Ok(())
    }

    /// Returns the name of the installed harness.
    pub fn verify(&self) -> Result<&'static str, String> {
        let harness = self.inspect(false)?.harness;
        self.smoke()?;
        activation(harness);
        println!("Verified local files, master, discovery, dependencies and retrieval.");
        Ok(harness.name)
    }

    pub fn uninstall(&self, dry_run: bool) -> Result<(), String> {
        let installed = self.inspect(true)?;
        let (count, target) = (installed.files.len(), self.target.display());
        if dry_run {
            let name = installed.harness.name;
            println!("Would remove {count} managed files for {name} from {target}.");
            return Ok(());
        }
        // The record and its folder go last, so that a repeated call can finish the work.
        let (record, files) = installed.files.split_first().ok_or("Nothing to remove")?;
        let mut removed: Files = Vec::new();
        for (path, data) in files.iter().rev() {
            if let Err(error) = self.remove(path, data) {
                for (path, data) in removed.iter().rev() {
                    self.write(path, data)
                        .map_err(|lost| format!("{error}. Could not restore {lost}"))?;
                }
                return Err(error);
            }
            removed.push((path.clone(), data.clone()));
        }
        let folders = installed.directories.iter().rev().map(PathBuf::as_path);
        self.remove_empty(folders.filter(|path| *path != Path::new(RUNTIME)));
        self.remove(&record.0, &record.1)?;
        self.remove_empty([Path::new(RUNTIME)]);
        println!("Removed {count} managed files from {target}.");
        Ok(())
    }

    fn remove(&self, path: &Path, data: &[u8]) -> Result<(), String> {
        let full = self.target.join(path);
        if self.state(path)? != Kind::File || regular(&full)? != data {
            let path = path.display();
            return Err(format!("Concurrent change at {path}. Stopping removal."));
        }
        fs::remove_file(&full).map_err(|error| describe(&full, &error))
    }
}

fn activation(harness: &Harness) {
    println!("Harness: {}", harness.name);
    match (harness.name, harness.pointer) {
        (_, Some(path)) => {
            println!("Project instructions: {path}. Check discovery in a new session.");
        }
        ("aider", None) => {
            println!("Start from the project root: aider --read {RUNTIME}/ENGINEERING.md");
        }
        (_, None) => {
            println!("Manual activation. Read ENGINEERING.md and POLICY.md inside {RUNTIME}/.");
        }
    }
}

pub fn run(command: &str, raw: &[String], source: &Path) -> Result<(), Failure> {
    let values: &[&str] = match command {
        "install" => &["target", "harness"],
        _ => &["target"],
    };
    let flags: &[&str] = if command == "verify" {
        &[]
    } else {
        &["dry-run"]
    };
    let args = Args::parse(raw, values, flags)?;
    args.at_most(0)?;
    let target = args
        .last("target")
        .ok_or_else(|| usage("--target needs the path of an existing project"))?;
    let requested = args.last("harness").unwrap_or("auto");
    if requested != "auto" && find(requested).is_none() {
        let names: Vec<&str> = HARNESSES.iter().map(|harness| harness.name).collect();
        let names = names.join(", ");
        return Err(usage(format!(
            "unknown harness {requested:?}, choose auto, {names}"
        )));
    }
    let program = std::env::current_exe().map_err(|error| error.to_string())?;
    let binary = fs::read(&program).map_err(|error| describe(&program, &error))?;
    let setup = Setup::new(source, Path::new(target), binary)?;
    match command {
        "install" => setup.install(requested, args.has("dry-run"))?,
        "uninstall" => setup.uninstall(args.has("dry-run"))?,
        _ => {
            setup.verify()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{RUNTIME, Setup, find};
    use crate::scratch::Scratch;
    use std::fs;
    use std::path::Path;

    fn setup(target: &Path) -> Setup {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        Setup::new(root, target, b"not a program".to_vec()).unwrap()
    }

    #[test]
    fn rollback_keeps_files_that_changed_meanwhile() {
        let target = Scratch::new().unwrap();
        let setup = setup(&target);
        let pointer = target.join("AGENTS.md");
        let mut files = setup.payload().unwrap();
        files.extend(setup.pointer(find("agents").unwrap()).unwrap());
        let failed = setup.create(&files, || {
            fs::write(&pointer, "someone else's instructions").unwrap();
            Err("verification failed".into())
        });
        assert_eq!(failed.unwrap_err(), "verification failed");
        let kept = fs::read_to_string(&pointer).unwrap();
        assert_eq!(kept, "someone else's instructions");
        assert!(!target.join(RUNTIME).exists());
    }

    #[test]
    fn a_program_that_does_not_start_leaves_nothing_behind() {
        let target = Scratch::new().unwrap();
        assert!(setup(&target).install("cursor", false).is_err());
        assert_eq!(fs::read_dir(&*target).unwrap().count(), 0);
    }
}
