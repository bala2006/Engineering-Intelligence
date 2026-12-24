//! Candidate ranking only. No skill document is opened or selected here.
use crate::{
    args::{Args, Failure, usage},
    catalog::{self, Catalog},
    json::{self, Value, object},
    text::words,
};
use std::collections::BTreeSet;

fn terms(text: &str) -> BTreeSet<String> {
    words(text)
        .into_iter()
        .filter(|w| {
            !matches!(
                w.as_str(),
                "the"
                    | "a"
                    | "an"
                    | "and"
                    | "or"
                    | "for"
                    | "in"
                    | "with"
                    | "to"
                    | "use"
                    | "when"
                    | "of"
            )
        })
        .collect()
}

pub fn candidates(c: &Catalog, a: &Args, budget: usize) -> Result<Value, Failure> {
    a.at_most(0)?;
    let q = terms(&a.all("query").join(" "));
    if q.is_empty() || q.len() > 24 {
        return Err(usage("supply 1 to 24 distinct --query terms"));
    }
    let active = a.all("active");
    catalog::closure(&c.skills, &active)?;
    let limit = a.positive("limit", 4)?.min(12);
    let start = a.positive("start", 1)? - 1;
    let mut hits = Vec::new();
    let mut counts = vec![0usize; q.len()];
    for (id, s) in &c.skills {
        let primary = terms(&format!("{id} {}", s.meta.triggers.join(" ")));
        let secondary = terms(&s.meta.description);
        let mut matched = Vec::new();
        for (i, w) in q.iter().enumerate() {
            let weight = if primary.contains(w) {
                3
            } else if secondary.contains(w) {
                2
            } else {
                continue;
            };
            counts[i] += 1;
            matched.push((i, weight));
        }
        if !matched.is_empty() && !active.contains(id) {
            hits.push((id, &s.meta, matched));
        }
    }
    // Use integer inverse document frequency. A repeated synonym in one skill counts once.
    hits.sort_by_cached_key(|(id, _, matches)| {
        let score: usize = matches
            .iter()
            .map(|&(i, w)| w * (1 + (c.skills.len() / counts[i]).ilog2() as usize))
            .sum();
        (
            std::cmp::Reverse(score),
            std::cmp::Reverse(matches.len()),
            *id,
        )
    });
    let mut items = Vec::new();
    let mut used = 0;
    for (id, m, _) in hits.iter().skip(start).take(limit) {
        let desc = m
            .description
            .strip_prefix("Use when ")
            .unwrap_or(&m.description);
        let mut summary = desc.to_string();
        if !m.requires.is_empty() {
            summary += &format!(" [requires {}]", m.requires.join(", "));
        }
        let entry = ((*id).clone(), Value::String(summary));
        // Reserve the fixed envelope, timings and continuation fields before admitting a row.
        let bytes = json::stringify(&Value::Object(vec![entry.clone()])).len();
        if used + bytes + 144 > budget {
            if items.is_empty() {
                return Err(format!("budget {budget} cannot fit the next candidate").into());
            }
            break;
        }
        used += bytes;
        items.push(entry);
    }
    let end = start + items.len();
    Ok(object([
        ("candidates", Value::Object(items)),
        ("next", (end < hits.len()).then(|| end + 1).into()),
    ]))
}
