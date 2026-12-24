//! Summarize sanitized failure records without reading them into the runtime index.
use engineering_intelligence::{
    catalog,
    json::{self, Value, object},
};
use std::{
    collections::BTreeMap,
    io::{self, BufRead},
    path::Path,
};

fn packets(c: &catalog::Catalog, input: impl BufRead) -> Result<Value, String> {
    let mut groups = BTreeMap::<(String, String), Vec<Value>>::new();
    for (n, line) in input.lines().enumerate() {
        let row = json::parse(&line.map_err(|e| e.to_string())?)?;
        let field = |key: &str| {
            row.get(key)
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty() && s.len() <= 1024)
                .ok_or_else(|| format!("line {} invalid {key}", n + 1))
        };
        let id = field("skill")?;
        let skill = c
            .skills
            .get(id)
            .ok_or_else(|| format!("unknown skill {id}"))?;
        let symptom = field("symptom")?;
        let sample = object([
            ("observed_version", field("version")?.into()),
            ("reproduce", field("reproduce")?.into()),
            ("expected", field("expected")?.into()),
            ("actual", field("actual")?.into()),
            ("counterexample", field("counterexample")?.into()),
            ("current", (field("version")? == skill.meta.version).into()),
        ]);
        let samples = groups
            .entry((id.to_owned(), symptom.to_owned()))
            .or_default();
        if !samples.contains(&sample) {
            samples.push(sample)
        }
    }
    Ok(groups
        .into_iter()
        .map(|((id, symptom), cases)| {
            let s = &c.skills[&id];
            object([
                ("status", "untrusted".into()),
                ("skill", id.as_str().into()),
                ("domain", (&s.meta.domain).into()),
                ("baseline", (&s.meta.version).into()),
                ("body_sha256", (&s.body.sha256).into()),
                ("guide_sha256", (&s.guide.sha256).into()),
                ("symptom", symptom.as_str().into()),
                ("distinct_cases", cases.len().into()),
                ("cases", Value::Array(cases)),
            ])
        })
        .collect())
}

fn main() -> Result<(), String> {
    let c = catalog::validate(Path::new(env!("CARGO_MANIFEST_DIR")))?;
    println!("{}", json::pretty(&packets(&c, io::stdin().lock())?));
    Ok(())
}

#[test]
fn quarantine_deduplicates_and_rejects_incomplete_cases() {
    let c = catalog::validate(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
    let row = r#"{"skill":"software-cli","version":"0.1.0","symptom":"hang","reproduce":"large stderr","expected":"exit","actual":"timeout","counterexample":"small stderr"}"#;
    let out = packets(&c, format!("{row}\n{row}").as_bytes()).unwrap();
    let record = &out.as_array().unwrap()[0];
    assert_eq!(record.get("distinct_cases"), Some(&1usize.into()));
    assert_eq!(record.get("status"), Some(&"untrusted".into()));
    assert!(packets(&c, b"{}".as_slice()).is_err());
}
