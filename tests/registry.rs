use engineering_intelligence::{
    catalog,
    json::{self, Value},
    registry,
};
use std::path::Path;

fn query(args: &str) -> Result<Value, String> {
    let args = args
        .split_whitespace()
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let raw = registry::run(Path::new(env!("CARGO_MANIFEST_DIR")), &args)
        .map_err(|e| format!("{e:?}"))?;
    assert!(raw.len() <= 8500);
    let parsed = json::parse(&raw)?;
    let data = parsed.get("data").unwrap();
    assert_eq!(
        parsed.get("data_bytes"),
        Some(&json::stringify(data).len().into())
    );
    Ok(data.clone())
}

#[test]
fn metadata_is_bounded_and_search_is_paginated() {
    let first = query("discover --domain software --limit 1").unwrap();
    let second = query("discover --domain software --limit 1 --page 2").unwrap();
    assert_eq!(first.get("next"), Some(&2usize.into()));
    assert_ne!(first, second);
    let page = query("search --tag TCP --query framing").unwrap();
    let item = &page.get("candidates").unwrap().as_array().unwrap()[0];
    assert_eq!(item.get("id"), Some(&"networking-transport".into()));
    assert!(item.get("content").is_none() && item.get("triggers").is_none());
    let empty = query("search --query xxyyunrelated").unwrap();
    assert_eq!(empty.get("total"), Some(&0usize.into()));
    assert!(query("get").is_err());
    assert!(query("get ../POLICY").is_err());
    assert!(query("discover --domain nowhere").is_err());
}

#[test]
fn dependencies_are_unique_and_budget_failure_is_atomic() {
    let order = query("resolve debugging-races debugging-races").unwrap();
    assert_eq!(
        order,
        json::parse(r#"["debugging-root-cause","debugging-races"]"#).unwrap()
    );
    let items = query("get debugging-races debugging-races --active debugging-root-cause").unwrap();
    let items = items.as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].get("id"), Some(&"debugging-races".into()));
    assert!(
        query("get debugging-races --budget 100")
            .unwrap_err()
            .contains("budget")
    );
    assert!(query("validate software-rust --version 0.1.0").is_err());
    assert!(query("validate software-rust --version 1.1.0").is_ok());
    assert_eq!(
        query("references debugging-races")
            .unwrap()
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn drift_fails_only_when_a_document_is_requested() {
    let folder = engineering_intelligence::scratch::Scratch::new().unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::copy(root.join("catalog.json"), folder.join("catalog.json")).unwrap();
    let dir = folder.join("skills/software-rust");
    std::fs::create_dir_all(&dir).unwrap();
    let source = catalog::read(root, "skills/software-rust/SKILL.md").unwrap();
    std::fs::write(dir.join("SKILL.md"), source + "drift").unwrap();
    assert!(registry::run(&folder, &["discover".into()]).is_ok());
    assert!(registry::run(&folder, &["get".into(), "software-rust".into()]).is_err());
}

#[test]
fn change_domain_after_an_unhelpful_page() {
    let backend = query("discover --domain backend").unwrap();
    let contains_delivery = |page: &Value| {
        page.get("candidates")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v.get("id").and_then(Value::as_str) == Some("distributed-delivery"))
    };
    assert!(!contains_delivery(&backend));
    assert!(contains_delivery(
        &query("search --query delivery").unwrap()
    ));
    let bundle = query("get distributed-delivery").unwrap();
    assert!(
        bundle
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item.get("id").and_then(Value::as_str) == Some("distributed-delivery"))
    );
}

#[test]
fn shortlist_crosses_domains_without_selecting_or_repeating() {
    let page = query("shortlist --query outbox --query idempotency --query offline").unwrap();
    let entries = page.get("candidates").unwrap().as_object().unwrap();
    assert!(entries.iter().any(|(id, _)| id == "mobile-offline-sync"));
    assert!(entries.iter().any(|(id, _)| id == "distributed-delivery"));
    assert!(
        entries
            .iter()
            .all(|(_, summary)| summary.as_str().unwrap().len() < 350)
    );
    let again =
        query("shortlist --query OFFLINE --query outbox --query idempotency --query outbox")
            .unwrap();
    assert_eq!(page, again);
    let remaining = query("shortlist --query outbox --active distributed-delivery").unwrap();
    assert!(
        remaining
            .get("candidates")
            .unwrap()
            .get("distributed-delivery")
            .is_none()
    );
    assert!(
        query("shortlist --query missingnonsense")
            .unwrap()
            .get("candidates")
            .unwrap()
            .as_object()
            .unwrap()
            .is_empty()
    );
    assert!(query("shortlist --query outbox --active invalid").is_err());
    assert!(query("shortlist").is_err());
}

#[test]
fn budget_paging_is_lossless_and_title_collisions_do_not_promote_languages() {
    let all = query("shortlist --query graph --query traversal --query Rust --limit 12").unwrap();
    let expected = all.get("candidates").unwrap().as_object().unwrap();
    assert_eq!(expected[0].0, "software-graphs");
    let mut actual = Vec::new();
    let mut start = 1;
    loop {
        let page = query(&format!(
            "shortlist --query graph --query traversal --query Rust --budget 460 --start {start}"
        ))
        .unwrap();
        actual.extend_from_slice(page.get("candidates").unwrap().as_object().unwrap());
        let Some(next) = page.get("next").unwrap().as_i64() else {
            break;
        };
        assert!(next > start);
        start = next;
    }
    assert_eq!(actual, expected);
    assert!(query("shortlist --query graph --budget 120").is_err());
}

#[test]
fn deep_registry_preserves_order_and_first_failure() {
    std::thread::Builder::new()
        .stack_size(256 * 1024)
        .spawn(|| {
            let template = catalog::load(Path::new(env!("CARGO_MANIFEST_DIR")))
                .unwrap()
                .skills["software-graphs"]
                .clone();
            let mut skills = catalog::Skills::new();
            for n in 0..50000 {
                let mut skill = template.clone();
                skill.meta.triggers.clear();
                skill.meta.requires = if n == 49999 {
                    vec![]
                } else {
                    vec![(n + 1).to_string()]
                };
                skills.insert(n.to_string(), skill);
            }
            let roots = ["0".to_owned(), "42".to_owned()];
            let order = catalog::closure(&skills, &roots).unwrap();
            assert_eq!(order.len(), 50000);
            assert!(
                order
                    .iter()
                    .rev()
                    .enumerate()
                    .all(|(i, id)| *id == i.to_string())
            );
            skills.get_mut("1").unwrap().meta.requires = vec!["2".into(), "unknown".into()];
            skills.get_mut("2").unwrap().meta.requires = vec!["1".into()];
            assert_eq!(
                catalog::closure(&skills, &roots).unwrap_err(),
                "cycle: 0 -> 1 -> 2 -> 1"
            );
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn critical_path_is_discoverable_without_conflating_telemetry() {
    let page =
        query("shortlist --query critical --query path --query tracing --query spans").unwrap();
    assert_eq!(
        page.get("candidates").unwrap().as_object().unwrap()[0].0,
        "performance-profiling"
    );
    let telemetry = query("shortlist --query telemetry --query alerts --query objectives").unwrap();
    assert_eq!(
        telemetry.get("candidates").unwrap().as_object().unwrap()[0].0,
        "ops-observability"
    );
}
