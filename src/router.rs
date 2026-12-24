//! Select a bounded, dependency-complete set. Never execute skill content.

use crate::catalog::{self, Catalog};
use crate::json::{Value, object};
use crate::text;
use std::path::Path;

const FALLBACK: &str = "reasoning-framing";

#[derive(Clone, Copy, Debug)]
pub struct Request<'a> {
    pub task: &'a str,
    /// Skills that must be loaded.
    pub include: &'a [String],
    /// Skills that must be loaded together with their guide.
    pub deep: &'a [String],
    /// Skills the host already holds.
    pub active: &'a [String],
    /// Restricts automatic matches only.
    pub domain: Option<&'a str>,
    pub limit: usize,
    pub budget: usize,
}

impl Default for Request<'_> {
    fn default() -> Self {
        Self {
            task: "",
            include: &[],
            deep: &[],
            active: &[],
            domain: None,
            limit: 3,
            budget: 8500,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    pub id: String,
    pub score: usize,
    pub matches: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selection {
    pub roots: Vec<String>,
    pub skills: Vec<String>,
    pub deep: Vec<String>,
    pub bytes: usize,
    pub budget: usize,
    pub fallback: bool,
    /// Matching skills that were left out, with the reason.
    pub deferred: Vec<(String, &'static str)>,
    pub evidence: Vec<Hit>,
    pub add: Vec<String>,
    pub release: Vec<String>,
}

#[derive(Clone, Copy)]
enum Part {
    Body,
    Guide,
}

impl Part {
    fn heading(self, name: &str) -> String {
        let file = match self {
            Self::Body => "SKILL.md",
            Self::Guide => "references/guide.md",
        };
        format!("\n\n<!-- skills/{name}/{file} -->\n")
    }
}

pub fn rank(data: &Catalog, task: &str, domain: Option<&str>) -> Result<Vec<Hit>, String> {
    if let Some(domain) = domain.filter(|domain| !data.domains.contains_key(*domain)) {
        return Err(format!("unknown domain: {domain}"));
    }
    let tokens = text::words(task);
    let mut hits = Vec::new();
    for (name, skill) in &data.skills {
        if domain.is_some_and(|domain| domain != skill.meta.domain) {
            continue;
        }
        let mut matched: Vec<(Vec<String>, &String)> = Vec::new();
        for phrase in std::iter::once(name).chain(&skill.meta.triggers) {
            let key = text::words(phrase);
            if contains(&tokens, &key) && !matched.iter().any(|(known, _)| *known == key) {
                matched.push((key, phrase));
            }
        }
        // Nested synonyms should not outweigh independent evidence.
        let nested = |key: &[String]| {
            let mut longer = matched.iter().filter(|(other, _)| other.len() > key.len());
            longer.any(|(other, _)| contains(other, key))
        };
        let (mut score, mut matches) = (0, Vec::new());
        for (key, phrase) in matched.iter().filter(|(key, _)| !nested(key)) {
            score += 2 * key.len() - 1;
            matches.push((*phrase).clone());
        }
        if score > 0 {
            hits.push(Hit {
                id: name.clone(),
                score,
                matches,
            });
        }
    }
    hits.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.id.cmp(&b.id)));
    Ok(hits)
}

fn contains(words: &[String], phrase: &[String]) -> bool {
    !phrase.is_empty() && words.windows(phrase.len()).any(|window| window == phrase)
}

fn unique<'a>(items: impl IntoIterator<Item = &'a String>) -> Vec<String> {
    let mut result: Vec<String> = Vec::new();
    for item in items {
        if !result.contains(item) {
            result.push(item.clone());
        }
    }
    result
}

fn policy(root: &Path, data: &Catalog) -> Result<String, String> {
    let policy = catalog::read(root, "POLICY.md")?;
    if catalog::digest(&policy) != data.policy {
        return Err("policy drift: run validate".into());
    }
    Ok(policy.trim().to_owned())
}

pub fn select(root: &Path, data: &Catalog, request: &Request) -> Result<Selection, String> {
    let Request { limit, budget, .. } = *request;
    if limit < 1 || budget < 1 {
        return Err("limit and budget must be positive".into());
    }
    let skills = &data.skills;
    let explicit = unique(request.include.iter().chain(request.deep));
    catalog::closure(skills, explicit.iter().chain(request.active))?;
    let mut used = policy(root, data)?.len() + 1;
    if used > budget {
        return Err(format!("policy alone needs {used} bytes"));
    }
    let evidence = rank(data, request.task, request.domain)?;
    let fallback = evidence.is_empty() && explicit.is_empty();
    if fallback && request.domain.is_some() {
        return Err("no trigger in domain, use list and choose --skill".into());
    }
    let mut candidates = unique(explicit.iter().chain(evidence.iter().map(|hit| &hit.id)));
    if fallback {
        candidates.push(FALLBACK.to_owned());
    }
    let (mut roots, mut loaded, mut deferred) = (Vec::new(), Vec::new(), Vec::new());
    for name in candidates {
        let required = explicit.contains(&name);
        if !required && roots.len() >= limit {
            deferred.push((name, "limit"));
            continue;
        }
        let mut add = catalog::closure(skills, [&name])?;
        add.retain(|item| !loaded.contains(item));
        let mut cost = 0;
        for item in &add {
            cost += Part::Body.heading(item).len() + skills[item].body.bytes;
        }
        if request.deep.contains(&name) {
            cost += Part::Guide.heading(&name).len() + skills[&name].guide.bytes;
        }
        if used + cost > budget {
            if required {
                let needed = used + cost;
                return Err(format!(
                    "explicit selection requires at least {needed} bytes"
                ));
            }
            deferred.push((name, "budget"));
            continue;
        }
        roots.push(name);
        loaded.append(&mut add);
        used += cost;
    }
    if roots.is_empty() {
        return Err("no complete skill fits with policy, increase --budget".into());
    }
    let mut add = loaded.clone();
    add.retain(|name| !request.active.contains(name));
    let mut release = unique(request.active);
    release.retain(|name| !loaded.contains(name));
    release.sort();
    Ok(Selection {
        roots,
        skills: loaded,
        deep: unique(request.deep),
        bytes: used,
        budget,
        fallback,
        deferred,
        evidence,
        add,
        release,
    })
}

pub fn render(root: &Path, data: &Catalog, selection: &Selection) -> Result<String, String> {
    let mut result = policy(root, data)?;
    for name in &selection.skills {
        let skill = data.skills.get(name).ok_or("unknown skill")?;
        let document = catalog::unpack(&catalog::read(root, &format!("skills/{name}/SKILL.md"))?)?;
        if document.name != *name || document.meta != skill.meta {
            return Err(format!("metadata drift in {name}"));
        }
        if catalog::digest(&document.body) != skill.body.sha256 {
            return Err(format!("body drift in {name}"));
        }
        result += &Part::Body.heading(name);
        result += &document.body;
    }
    for name in &selection.deep {
        let skill = data.skills.get(name).ok_or("unknown skill")?;
        let guide = catalog::read(root, &format!("skills/{name}/references/guide.md"))?;
        if catalog::digest(guide.trim()) != skill.guide.sha256 {
            return Err(format!("guide drift in {name}"));
        }
        result += &Part::Guide.heading(name);
        result += guide.trim();
    }
    result.push('\n');
    if result.len() != selection.bytes {
        return Err("rendered byte count differs from catalog".into());
    }
    Ok(result)
}

impl Selection {
    pub fn to_value(&self) -> Value {
        let deferred = |(id, reason): &(String, &str)| {
            object([("id", Value::from(id)), ("reason", Value::from(*reason))])
        };
        let hit = |hit: &Hit| {
            object([
                ("id", Value::from(&hit.id)),
                ("score", Value::from(hit.score)),
                ("matches", Value::from(&hit.matches[..])),
            ])
        };
        object([
            ("roots", Value::from(&self.roots[..])),
            ("skills", Value::from(&self.skills[..])),
            ("deep", Value::from(&self.deep[..])),
            ("bytes", Value::from(self.bytes)),
            ("budget", Value::from(self.budget)),
            ("fallback", Value::from(self.fallback)),
            ("deferred", self.deferred.iter().map(deferred).collect()),
            ("evidence", self.evidence.iter().map(hit).collect()),
            ("add", Value::from(&self.add[..])),
            ("release", Value::from(&self.release[..])),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::{Request, Selection, rank, render, select};
    use crate::catalog::{Catalog, load, read};
    use std::collections::BTreeSet;
    use std::path::Path;

    const ROOT: &str = env!("CARGO_MANIFEST_DIR");

    fn library() -> Catalog {
        load(Path::new(ROOT)).unwrap()
    }

    fn route(data: &Catalog, task: &str) -> Selection {
        plan(
            data,
            Request {
                task,
                ..Request::default()
            },
        )
        .unwrap()
    }

    fn plan(data: &Catalog, request: Request) -> Result<Selection, String> {
        select(Path::new(ROOT), data, &request)
    }

    fn ids(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn every_skill_is_addressable_complete_and_distinct() {
        let data = library();
        let mut guides = BTreeSet::new();
        for (name, skill) in &data.skills {
            assert_eq!(rank(&data, name, None).unwrap()[0].id, *name);
            let deep = [name.clone()];
            let plan = plan(
                &data,
                Request {
                    deep: &deep,
                    ..Request::default()
                },
            )
            .unwrap();
            let rendered = render(Path::new(ROOT), &data, &plan).unwrap();
            assert_eq!(rendered.len(), plan.bytes);
            assert!(plan.bytes <= plan.budget, "{name}");
            assert_eq!(
                rendered.matches("<!-- skills/").count(),
                plan.skills.len() + 1
            );
            assert!(!rendered.contains("TODO"), "{name}");
            let words = |file: &str| {
                let text = read(Path::new(ROOT), &format!("skills/{name}/{file}")).unwrap();
                text.split_whitespace().count()
            };
            assert!(words("SKILL.md") >= 110, "{name}");
            assert!(words("references/guide.md") >= 110, "{name}");
            assert!(skill.meta.triggers.len() >= 4, "{name}");
            assert!(guides.insert(&skill.guide.sha256), "{name} repeats a guide");
        }
    }

    #[test]
    fn realistic_tasks_reach_their_skill_and_avoid_misleading_words() {
        let data = library();
        for (task, wanted, avoided) in [
            ("docker compose volume", "ops-containers", "mobile-compose"),
            (
                "database permissions",
                "security-controls",
                "mobile-permissions",
            ),
            (
                "React rendering twice",
                "frontend-async-state",
                "game-rendering",
            ),
            ("CLI error message", "debugging-root-cause", "design-forms"),
            ("A gift in a fit", "reasoning-framing", "repository-git"),
            ("VULKAN swap-chain", "game-vulkan", "game-opengl"),
        ] {
            let skills = route(&data, task).skills;
            assert!(skills.contains(&wanted.to_owned()), "{task}: {skills:?}");
            assert!(!skills.contains(&avoided.to_owned()), "{task}: {skills:?}");
        }
        for (case, wanted) in [
            ("android", "mobile-android-state"),
            ("architecture", "distributed-delivery"),
            ("debugging", "debugging-races"),
            ("game", "game-engine-loop"),
            ("maintenance", "repository-maintenance"),
            ("performance", "software-algorithms"),
            ("security", "security-logging"),
            ("ui", "design-accessibility"),
        ] {
            let task = read(Path::new(ROOT), &format!("benchmarks/cases/{case}/TASK.md")).unwrap();
            let plan = route(&data, &task);
            assert!(
                plan.skills.contains(&wanted.to_owned()),
                "{case}: {:?}",
                plan.skills
            );
            assert!(!plan.fallback, "{case}");
            assert!(case != "ui" || !plan.skills.contains(&"backend-http".to_owned()));
        }
    }

    #[test]
    fn nested_synonyms_count_once() {
        let mut data = library();
        let skill = data.skills.get_mut("repository-git").unwrap();
        skill.meta.triggers = ids(&["merge", "merge conflict", "conflict", "rebase"]);
        let hits = rank(&data, "merge conflict after rebase", Some("repository")).unwrap();
        let git = hits.iter().find(|hit| hit.id == "repository-git").unwrap();
        assert_eq!(
            (git.score, &git.matches),
            (4, &ids(&["merge conflict", "rebase"]))
        );
    }

    #[test]
    fn budget_is_exact_and_selections_stay_whole() {
        let data = library();
        let full = route(&data, "race condition");
        assert_eq!(full.skills, ["debugging-root-cause", "debugging-races"]);
        let within = |budget| {
            let task = "race condition";
            plan(
                &data,
                Request {
                    task,
                    budget,
                    ..Request::default()
                },
            )
        };
        assert_eq!(within(full.bytes).unwrap().skills, full.skills);
        assert!(within(full.bytes - 1).is_err());
        assert!(within(10).unwrap_err().contains("policy alone"));
        let deep = ids(&["debugging-races"]);
        let request = Request {
            deep: &deep,
            budget: full.bytes,
            ..Request::default()
        };
        assert!(
            plan(&data, request)
                .unwrap_err()
                .contains("explicit selection")
        );
        let task = "race condition and git";
        let request = Request {
            task,
            budget: full.bytes,
            ..Request::default()
        };
        let smaller = plan(&data, request).unwrap();
        assert!(
            smaller
                .deferred
                .contains(&("repository-git".to_owned(), "budget"))
        );
    }

    #[test]
    fn explicit_ids_survive_limits_and_active_skills_are_reconciled() {
        let data = library();
        let chosen = ids(&["debugging-races"]);
        let active = ids(&["repository-review", "debugging-root-cause"]);
        let request = Request {
            task: "git",
            include: &chosen,
            deep: &chosen,
            active: &active,
            limit: 1,
            ..Request::default()
        };
        let plan_with_active = plan(&data, request).unwrap();
        assert_eq!(plan_with_active.roots, chosen);
        assert_eq!(plan_with_active.deep, chosen);
        assert_eq!(plan_with_active.add, chosen);
        assert_eq!(plan_with_active.release, ["repository-review"]);
        assert_eq!(plan_with_active.deferred[0].1, "limit");
        let unknown = ids(&["missing"]);
        let request = Request {
            active: &unknown,
            ..request
        };
        assert!(plan(&data, request).is_err());
    }

    #[test]
    fn domain_filters_automatic_matches_only() {
        let data = library();
        let within = |task, domain, include| {
            plan(
                &data,
                Request {
                    task,
                    domain,
                    include,
                    ..Request::default()
                },
            )
        };
        let chosen = ids(&["mobile-compose"]);
        let mixed = within("Flutter and SQL", Some("data"), &chosen).unwrap();
        assert!(mixed.skills.contains(&"data-queries".to_owned()));
        assert!(mixed.skills.contains(&chosen[0]));
        assert!(within("Flutter", Some("data"), &[]).is_err());
        assert!(within("Flutter", Some("unknown"), &[]).is_err());
        assert!(route(&data, "").fallback);
    }
}
