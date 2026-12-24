//! Stateless, bounded registry. Only an explicit ID can cause a document read.
use crate::args::{Args, Failure, usage};
use crate::catalog::{self, Skill};
use crate::json::{self, Value, object};
use crate::text::casefold;
use std::path::Path;
use std::time::Instant;

fn metadata(id: &str, s: &Skill, brief: bool) -> Value {
    let m = &s.meta;
    let mut fields = vec![
        ("id".into(), id.into()),
        ("domain".into(), (&m.domain).into()),
        ("description".into(), (&m.description).into()),
        ("requires".into(), m.requires[..].iter().collect()),
        ("bytes".into(), s.body.bytes.into()),
        ("version".into(), (&m.version).into()),
    ];
    if !brief {
        fields.extend([
            ("name".into(), id.into()),
            ("triggers".into(), m.triggers.iter().collect()),
            ("guide_bytes".into(), s.guide.bytes.into()),
            ("reviewed".into(), (&m.reviewed).into()),
        ]);
    }
    Value::Object(fields)
}

pub fn run(root: &Path, raw: &[String]) -> Result<String, Failure> {
    let start = Instant::now();
    let (op, rest) = raw
        .split_first()
        .ok_or_else(|| usage("expected registry operation"))?;
    let options: &[&str] = match op.as_str() {
        "shortlist" => &["query", "active", "limit", "start", "budget"],
        "discover" | "search" => &["domain", "query", "tag", "limit", "page", "budget"],
        "get" | "references" => &["active", "budget"],
        "validate" => &["version", "budget"],
        "metadata" | "resolve" | "stats" => &["budget"],
        _ => return Err(usage("unknown registry operation")),
    };
    let a = Args::parse(rest, options, &[])?;
    let budget = a.positive("budget", 8500)?.min(32768);
    let c = catalog::load(root)?;
    let ids = &a.positionals;
    let data = match op.as_str() {
        "shortlist" => crate::shortlist::candidates(&c, &a, budget)?,
        "stats" => {
            a.at_most(0)?;
            object([
                ("skills", c.skills.len().into()),
                (
                    "domains",
                    Value::Object(
                        c.domains
                            .iter()
                            .map(|(k, v)| (k.clone(), v.len().into()))
                            .collect(),
                    ),
                ),
            ])
        }
        "discover" | "search" => {
            a.at_most(0)?;
            let domains = a.all("domain");
            for d in &domains {
                if !c.domains.contains_key(d) {
                    return Err(usage(format!("unknown domain {d}")));
                }
            }
            let queries: Vec<_> = a.all("query").iter().map(|q| casefold(q.trim())).collect();
            let tags = a.all("tag");
            let limit = a.positive("limit", 6)?.min(20);
            let page = a.positive("page", 1)?;
            let matches: Vec<_> = c
                .skills
                .iter()
                .filter(|(id, s)| {
                    let m = &s.meta;
                    if !domains.is_empty() && !domains.contains(&m.domain) {
                        return false;
                    }
                    if !tags
                        .iter()
                        .all(|tag| m.triggers.iter().any(|t| casefold(t) == casefold(tag)))
                    {
                        return false;
                    }
                    let fields = casefold(&format!(
                        "{} {} {} {}",
                        id,
                        m.domain,
                        m.description,
                        m.triggers.join(" ")
                    ));
                    queries.iter().all(|q| fields.contains(q))
                })
                .collect();
            let offset = (page - 1).saturating_mul(limit);
            let more = offset.saturating_add(limit) < matches.len();
            object([
                ("total", matches.len().into()),
                ("next", more.then(|| page + 1).into()),
                (
                    "candidates",
                    matches
                        .into_iter()
                        .skip(offset)
                        .take(limit)
                        .map(|(id, s)| metadata(id, s, true))
                        .collect(),
                ),
            ])
        }
        _ => {
            if ids.is_empty() || ids.len() > 10 {
                return Err(usage("supply 1 to 10 explicit IDs"));
            }
            let order = catalog::closure(&c.skills, ids)?;
            let active = a.all("active");
            catalog::closure(&c.skills, &active)?;
            match op.as_str() {
                "resolve" => order.iter().collect(),
                "metadata" => order
                    .iter()
                    .filter(|id| ids.contains(id))
                    .map(|id| metadata(id, &c.skills[id], false))
                    .collect(),
                _ => {
                    if a.last("version").is_some() {
                        a.at_most(1)?;
                    }
                    let mut items = Vec::new();
                    for id in order {
                        let s = &c.skills[&id];
                        if op == "references" && !ids.contains(&id) {
                            continue;
                        }
                        if active.contains(&id) {
                            continue;
                        }
                        if op == "validate" {
                            if ids.contains(&id)
                                && a.last("version").is_some_and(|v| v != s.meta.version)
                            {
                                return Err(format!("{id}: version mismatch").into());
                            }
                            if catalog::compile(root, &id)? != *s {
                                return Err(format!("{id}: integrity mismatch").into());
                            }
                            items.push(metadata(&id, s, true));
                            continue;
                        }
                        let (body, mark) = if op == "references" {
                            (
                                catalog::read(root, &format!("skills/{id}/references/guide.md"))?
                                    .trim()
                                    .to_owned(),
                                &s.guide,
                            )
                        } else {
                            let doc = catalog::unpack(&catalog::read(
                                root,
                                &format!("skills/{id}/SKILL.md"),
                            )?)?;
                            if doc.meta != s.meta || doc.name != id {
                                return Err(format!("{id}: metadata mismatch").into());
                            }
                            (doc.body, &s.body)
                        };
                        if catalog::digest(&body) != mark.sha256 || body.len() != mark.bytes {
                            return Err(format!("{id}: integrity mismatch").into());
                        }
                        items.push(object([
                            ("id", id.as_str().into()),
                            ("version", (&s.meta.version).into()),
                            ("content", Value::String(body)),
                        ]));
                    }
                    Value::Array(items)
                }
            }
        }
    };
    let bytes = json::stringify(&data).len();
    let response = json::stringify(&object([
        ("schema", 1usize.into()),
        ("data_bytes", bytes.into()),
        ("elapsed_us", (start.elapsed().as_micros() as usize).into()),
        ("data", data),
    ])) + "\n";
    if response.len() > budget {
        return Err(format!(
            "requires {} bytes, budget {budget}. Narrow the request or split phases.",
            response.len()
        )
        .into());
    }
    Ok(response)
}
