//! Compile a strict, YAML-compatible subset of skill metadata to a deterministic routing index.

use crate::json::{self, Value, object};
use crate::{date, sha256, text};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

const KEYS: [&str; 6] = [
    "description",
    "domain",
    "triggers",
    "requires",
    "version",
    "reviewed",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Metadata {
    pub description: String,
    pub domain: String,
    pub triggers: Vec<String>,
    pub requires: Vec<String>,
    pub version: String,
    pub reviewed: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fingerprint {
    pub sha256: String,
    pub bytes: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Skill {
    pub meta: Metadata,
    pub body: Fingerprint,
    pub guide: Fingerprint,
}

/// A parsed SKILL.md.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Document {
    pub name: String,
    pub meta: Metadata,
    pub body: String,
}

pub type Skills = BTreeMap<String, Skill>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Catalog {
    pub policy: String,
    pub domains: BTreeMap<String, Vec<String>>,
    pub skills: Skills,
}

/// The framework around this executable, or `EI_ROOT` for a binary that is kept elsewhere.
pub fn root() -> Result<PathBuf, String> {
    let is_root = |path: &Path| path.join("POLICY.md").is_file() && path.join("skills").is_dir();
    let executable = std::env::current_exe().map_err(|error| error.to_string())?;
    let resolved = executable.canonicalize().unwrap_or_default();
    let mut around = executable.ancestors().chain(resolved.ancestors());
    if let Some(found) = around.find(|path| is_root(path)) {
        return Ok(found.to_path_buf());
    }
    match std::env::var_os("EI_ROOT").map(PathBuf::from) {
        Some(path) if is_root(&path) => Ok(path),
        Some(path) => Err(format!("EI_ROOT has no framework at {}", path.display())),
        None => Err("no framework around this executable, set EI_ROOT to a reviewed one".into()),
    }
}

/// Read framework text with normalized newlines. Links must not lead outside the framework.
pub fn read(root: &Path, relative: &str) -> Result<String, String> {
    let describe = |error: std::io::Error| format!("{relative}: {error}");
    let root = root.canonicalize().map_err(describe)?;
    let path = root.join(relative).canonicalize().map_err(describe)?;
    if !path.starts_with(&root) {
        return Err(format!("outside framework: {relative}"));
    }
    let source = fs::read_to_string(path).map_err(describe)?;
    Ok(source.replace("\r\n", "\n").replace('\r', "\n"))
}

pub fn digest(value: &str) -> String {
    sha256::hex(value.as_bytes())
}

fn fingerprint(value: &str) -> Fingerprint {
    Fingerprint {
        sha256: digest(value),
        bytes: value.len(),
    }
}

pub fn valid_id(value: &str) -> bool {
    value.split('-').all(|part| {
        !part.is_empty()
            && part
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
    })
}

pub fn unpack(source: &str) -> Result<Document, String> {
    let malformed = "expected EI frontmatter and Markdown body";
    let (front, body) = source.split_once("\n---\n").ok_or(malformed)?;
    let lines: Vec<&str> = front.lines().collect();
    let ["---", name, description, "metadata:", fields @ ..] = &lines[..] else {
        return Err(malformed.into());
    };
    if fields.len() != KEYS.len() - 1 {
        return Err(malformed.into());
    }
    let name = name
        .strip_prefix("name: ")
        .filter(|name| name.len() <= 64 && valid_id(name))
        .ok_or("invalid name")?;
    let mut values = Vec::with_capacity(KEYS.len());
    for (key, line) in KEYS.iter().zip(std::iter::once(description).chain(fields)) {
        values.push(field(key, line)?);
    }
    let Ok([description, domain, triggers, requires, version, reviewed]) =
        <[String; 6]>::try_from(values)
    else {
        return Err(malformed.into());
    };
    if domain.is_empty() || !domain.bytes().all(|byte| byte.is_ascii_lowercase()) {
        return Err("invalid domain".into());
    }
    if description.chars().count() > 1024 || !name.starts_with(&format!("{domain}-")) {
        return Err("description too long or domain prefix mismatch".into());
    }
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    if version.split('.').count() != 3 || !version.split('.').all(digits) {
        return Err("expected major.minor.patch".into());
    }
    date::parse(&reviewed)?;
    let body = body.trim();
    if !body.contains("(references/guide.md)") || !body.starts_with("# ") {
        return Err("missing heading or guide link".into());
    }
    Ok(Document {
        name: name.to_owned(),
        meta: Metadata {
            triggers: split("triggers", &triggers)?,
            requires: split("requires", &requires)?,
            description,
            domain,
            version,
            reviewed,
        },
        body: body.to_owned(),
    })
}

fn field(key: &str, line: &str) -> Result<String, String> {
    let indent = if key == "description" { "" } else { "  " };
    let prefix = format!("{indent}{key}: ");
    let encoded = line
        .strip_prefix(&prefix)
        .ok_or_else(|| format!("expected {prefix:?}"))?;
    let value = match json::parse(encoded)? {
        Value::String(value) if value.trim() == value => value,
        _ => return Err(format!("invalid {key}")),
    };
    if value.is_empty() && key != "requires" {
        return Err(format!("invalid {key}"));
    }
    if value
        .chars()
        .any(|ch| ch.is_control() || matches!(ch, '\u{2028}' | '\u{2029}'))
    {
        return Err(format!("control character in {key}"));
    }
    Ok(value)
}

fn split(key: &str, value: &str) -> Result<Vec<String>, String> {
    if value.is_empty() {
        return Ok(Vec::new());
    }
    let mut seen = HashSet::new();
    let usable =
        |item: &str| !item.is_empty() && item.trim() == item && seen.insert(text::casefold(item));
    if !value.split('|').all(usable) {
        return Err(format!("empty, duplicate or untrimmed {key}"));
    }
    Ok(value.split('|').map(str::to_owned).collect())
}

/// Stable postorder with an explicit path for cycle diagnostics.
pub fn closure<'a>(
    skills: &Skills,
    roots: impl IntoIterator<Item = &'a String>,
) -> Result<Vec<String>, String> {
    // One cursor per ancestor keeps pending work bounded by depth even on dense DAGs.
    let mut path: Vec<(&str, std::slice::Iter<'_, String>)> = Vec::new();
    let mut active = HashSet::new();
    let mut emitted = HashSet::new();
    let mut done = Vec::new();
    for root in roots {
        let mut next = Some(root);
        loop {
            if let Some(name) = next.take() {
                let (key, skill) = skills
                    .get_key_value(name)
                    .ok_or_else(|| format!("unknown skill: {name}"))?;
                let id = key.as_str();
                if !emitted.contains(id) {
                    if !active.insert(id) {
                        let trace = path
                            .iter()
                            .map(|(id, _)| *id)
                            .chain([id])
                            .collect::<Vec<_>>();
                        return Err(format!("cycle: {}", trace.join(" -> ")));
                    }
                    path.push((id, skill.meta.requires.iter()));
                }
            }
            let Some((id, children)) = path.last_mut() else {
                break;
            };
            next = children.next();
            if next.is_none() {
                active.remove(*id);
                emitted.insert(*id);
                done.push((*id).to_owned());
                path.pop();
            }
        }
    }
    Ok(done)
}

pub fn build(root: &Path) -> Result<Catalog, String> {
    let mut names = Vec::new();
    for entry in fs::read_dir(root.join("skills")).map_err(|error| format!("skills: {error}"))? {
        let path = entry.map_err(|error| format!("skills: {error}"))?.path();
        if path.is_dir() {
            let name = path.file_name().and_then(|name| name.to_str());
            names.push(name.ok_or("unreadable skill directory name")?.to_owned());
        }
    }
    if names.is_empty() {
        return Err("no skills found".into());
    }
    names.sort();
    let mut domains: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut skills = Skills::new();
    for name in names {
        let skill = compile(root, &name).map_err(|error| format!("{name}: {error}"))?;
        let group = domains.entry(skill.meta.domain.clone()).or_default();
        group.push(name.clone());
        skills.insert(name, skill);
    }
    closure(&skills, skills.keys())?;
    Ok(Catalog {
        policy: digest(&read(root, "POLICY.md")?),
        domains,
        skills,
    })
}

pub(crate) fn compile(root: &Path, name: &str) -> Result<Skill, String> {
    let document = unpack(&read(root, &format!("skills/{name}/SKILL.md"))?)?;
    let guide = read(root, &format!("skills/{name}/references/guide.md"))?;
    let guide = guide.trim();
    if document.name != name || !guide.starts_with("# ") {
        return Err("directory mismatch or invalid guide heading".into());
    }
    Ok(Skill {
        meta: document.meta,
        body: fingerprint(&document.body),
        guide: fingerprint(guide),
    })
}

pub fn load(root: &Path) -> Result<Catalog, String> {
    from_value(&json::parse(&read(root, "catalog.json")?)?)
        .ok_or_else(|| "invalid catalog format, regenerate it with 'index'".to_owned())
}

pub fn write_index(root: &Path) -> Result<(), String> {
    let path = root.join("catalog.json");
    if path.is_symlink() {
        return Err("refusing symlinked index".into());
    }
    let temporary = root.join(format!(".catalog-{}.tmp", std::process::id()));
    let result = fs::write(&temporary, to_text(&build(root)?))
        .and_then(|()| fs::rename(&temporary, &path))
        .map_err(|error| format!("catalog.json: {error}"));
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

pub fn validate(root: &Path) -> Result<Catalog, String> {
    let actual = build(root)?;
    if read(root, "catalog.json")? != to_text(&actual) {
        return Err("catalog drift: review sources, then regenerate with 'index'".into());
    }
    master(root, &actual)?;
    Ok(actual)
}

pub fn master(root: &Path, index: &Catalog) -> Result<String, String> {
    let entry = read(root, "ENGINEERING.md")?;
    let policy = read(root, "POLICY.md")?;
    let skill = read(root, "SKILL.md")?;
    if !entry.contains("POLICY.md") || !entry.contains("SKILL.md") {
        return Err("entrypoint must reference master and policy".into());
    }
    if digest(&policy) != index.policy {
        return Err("policy drift".into());
    }
    if !skill.starts_with("---\nname: engineering-intelligence\n")
        || !["POLICY.md", "registry discover", "registry get"]
            .iter()
            .all(|key| skill.contains(key))
    {
        return Err("invalid master skill".into());
    }
    Ok([entry, policy, skill].join("\n"))
}

fn to_text(catalog: &Catalog) -> String {
    let mark = |mark: &Fingerprint| {
        object([
            ("sha256", Value::from(&mark.sha256)),
            ("bytes", Value::from(mark.bytes)),
        ])
    };
    let skill = |(name, skill): (&String, &Skill)| {
        let meta = &skill.meta;
        let value = object([
            ("description", Value::from(&meta.description)),
            ("domain", Value::from(&meta.domain)),
            ("triggers", Value::from(&meta.triggers[..])),
            ("requires", Value::from(&meta.requires[..])),
            ("version", Value::from(&meta.version)),
            ("reviewed", Value::from(&meta.reviewed)),
            ("body", mark(&skill.body)),
            ("guide", mark(&skill.guide)),
        ]);
        (name.clone(), value)
    };
    let domain = |(name, ids): (&String, &Vec<String>)| (name.clone(), Value::from(&ids[..]));
    let value = object([
        ("format", Value::from(1_usize)),
        ("policy", Value::from(&catalog.policy)),
        (
            "domains",
            Value::Object(catalog.domains.iter().map(domain).collect()),
        ),
        (
            "skills",
            Value::Object(catalog.skills.iter().map(skill).collect()),
        ),
    ]);
    json::pretty(&value) + "\n"
}

fn from_value(value: &Value) -> Option<Catalog> {
    let text = |value: &Value, key: &str| value.get(key)?.as_str().map(str::to_owned);
    let list = |value: &Value| {
        let items = value.as_array()?.iter();
        items
            .map(|item| item.as_str().map(str::to_owned))
            .collect::<Option<Vec<_>>>()
    };
    let mark = |value: &Value| {
        Some(Fingerprint {
            sha256: text(value, "sha256")?,
            bytes: value.get("bytes")?.as_i64()?.try_into().ok()?,
        })
    };
    if value.get("format")?.as_i64()? != 1 {
        return None;
    }
    let mut domains = BTreeMap::new();
    for (name, ids) in value.get("domains")?.as_object()? {
        domains.insert(name.clone(), list(ids)?);
    }
    let mut skills = Skills::new();
    for (name, item) in value.get("skills")?.as_object()? {
        // Names become paths, so an unsafe one must not get past this point.
        if !valid_id(name) {
            return None;
        }
        let meta = Metadata {
            description: text(item, "description")?,
            domain: text(item, "domain")?,
            triggers: list(item.get("triggers")?)?,
            requires: list(item.get("requires")?)?,
            version: text(item, "version")?,
            reviewed: text(item, "reviewed")?,
        };
        let skill = Skill {
            meta,
            body: mark(item.get("body")?)?,
            guide: mark(item.get("guide")?)?,
        };
        skills.insert(name.clone(), skill);
    }
    Some(Catalog {
        policy: text(value, "policy")?,
        domains,
        skills,
    })
}

#[cfg(test)]
mod tests {
    use super::{closure, from_value, load, read, to_text, unpack, validate};
    use crate::json;
    use std::path::Path;

    const ROOT: &str = env!("CARGO_MANIFEST_DIR");

    #[test]
    fn checked_in_catalog_is_exactly_what_the_sources_compile_to() {
        let root = Path::new(ROOT);
        let catalog = validate(root).unwrap();
        assert_eq!((catalog.skills.len(), catalog.domains.len()), (101, 20));
        assert_eq!(load(root).unwrap(), catalog);
        assert_eq!(read(root, "catalog.json").unwrap(), to_text(&catalog));
    }

    #[test]
    fn dependencies_come_first_and_errors_name_the_path() {
        let mut skills = load(Path::new(ROOT)).unwrap().skills;
        let names = ["debugging-races", "debugging-root-cause"].map(str::to_owned);
        assert_eq!(
            closure(&skills, &names).unwrap(),
            ["debugging-root-cause", "debugging-races"]
        );
        let unknown = closure(&skills, [&"missing".to_owned()]).unwrap_err();
        assert_eq!(unknown, "unknown skill: missing");
        let root_cause = skills.get_mut("debugging-root-cause").unwrap();
        root_cause.meta.requires = vec!["debugging-races".into()];
        assert_eq!(
            closure(&skills, &names).unwrap_err(),
            "cycle: debugging-races -> debugging-root-cause -> debugging-races"
        );
    }

    #[test]
    fn malformed_skill_sources_are_rejected() {
        let source = read(Path::new(ROOT), "skills/debugging-root-cause/SKILL.md").unwrap();
        assert_eq!(unpack(&source).unwrap().name, "debugging-root-cause");
        for (before, after) in [
            ("name: debugging-root", "name: debugging--root"),
            ("name: debugging", "name: other"),
            ("  triggers: \"", "  trigger: \""),
            ("  triggers: \"", "  triggers: \"debug||"),
            ("  triggers: \"", "  triggers: \"Same|same|"),
            ("requires: \"\"", "requires: \"x|x\""),
            ("requires: \"\"", "requires: \"\"\n  extra: \"x\""),
            ("version: \"1.", "version: \"v1."),
            ("reviewed: \"2026-", "reviewed: \"2026-13-"),
            ("description: \"", "description: \" "),
            ("description: \"", "description: \"\\u0007"),
            ("(references/guide.md)", "(../missing)"),
            ("\n---\n\n# ", "\n---\n\n"),
        ] {
            let changed = source.replacen(before, after, 1);
            assert_ne!(changed, source, "{before:?} is not in the sample");
            assert!(unpack(&changed).is_err(), "accepted {after:?}");
        }
    }

    #[test]
    fn unusable_catalogs_are_rejected() {
        let text = read(Path::new(ROOT), "catalog.json").unwrap();
        assert!(from_value(&json::parse(&text).unwrap()).is_some());
        for (before, after) in [
            ("\"format\": 1", "\"format\": 2"),
            ("\"debugging-races\": {", "\"../debugging-races\": {"),
            ("\"bytes\": ", "\"bytes\": -"),
            ("\"policy\"", "\"other\""),
        ] {
            let changed = text.replacen(before, after, 1);
            assert_ne!(changed, text, "{before:?} is not in the catalog");
            assert!(from_value(&json::parse(&changed).unwrap()).is_none());
        }
        assert!(from_value(&json::parse("[]").unwrap()).is_none());
    }
}
