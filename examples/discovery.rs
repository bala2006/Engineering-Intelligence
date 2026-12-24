//! Fixed probes. No training data or model calls. Query facets are supplied by the evaluator.
use engineering_intelligence::{
    catalog, json, registry,
    router::{self, Request},
};
use std::{path::Path, time::Instant};

const CASES: [(&str, &str, &str); 12] = [
    (
        "QUIC peers stall with unfinished payloads",
        "backpressure",
        "networking-transport",
    ),
    (
        "A C++ wrapper throws while adding a listener",
        "ownership",
        "software-cpp",
    ),
    (
        "Rust worker retains a parsed field across reuse",
        "trait",
        "software-rust",
    ),
    (
        "A compiler optimization changed evaluation order",
        "intermediate",
        "software-compilers",
    ),
    (
        "ETL resumed after a partition swap",
        "backfill",
        "data-pipelines",
    ),
    (
        "DMA returns a page while a task still consumes it",
        "interrupt",
        "systems-embedded",
    ),
    (
        "A late reply overwrote a newer selection",
        "async",
        "frontend-async-state",
    ),
    (
        "An order is shipped twice after lost acknowledgment",
        "delivery",
        "distributed-delivery",
    ),
    (
        "The diagnostic sink records private attributes",
        "redaction",
        "security-logging",
    ),
    (
        "Find the slow stage in the cold path",
        "profiling",
        "performance-profiling",
    ),
    (
        "Versioned events cross two independently deployed APIs",
        "contract",
        "testing-contracts",
    ),
    (
        "The third render submission references a freed mesh",
        "lifetime",
        "game-cpp-lifetime",
    ),
];

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let data = catalog::validate(root).unwrap();
    let mut route = 0;
    let mut ranked = 0;
    let mut first = 0;
    let mut candidate_bytes = Vec::new();
    let mut found = 0;
    let mut times = vec![];
    let mut sizes = vec![];
    for (task, query, id) in CASES {
        let plan = router::select(
            root,
            &data,
            &Request {
                task,
                ..Default::default()
            },
        )
        .unwrap();
        let hit = plan.skills.iter().any(|s| s == id);
        route += usize::from(hit);
        let compact = registry::run(
            root,
            &[
                "shortlist".into(),
                "--query".into(),
                format!("{task} {query}"),
            ],
        )
        .unwrap();
        candidate_bytes.push(compact.len());
        let result = json::parse(&compact).unwrap();
        let items = result
            .get("data")
            .unwrap()
            .get("candidates")
            .unwrap()
            .as_object()
            .unwrap();
        let rank = items.iter().position(|(name, _)| name == id).map(|n| n + 1);
        ranked += usize::from(rank.is_some());
        first += usize::from(rank == Some(1));
        let domain = &data.skills[id].meta.domain;
        let discovery = registry::run(
            root,
            &[
                "discover".into(),
                "--domain".into(),
                domain.clone(),
                "--query".into(),
                query.into(),
            ],
        )
        .unwrap();
        let page = json::parse(&discovery).unwrap();
        let candidates = page
            .get("data")
            .unwrap()
            .get("candidates")
            .unwrap()
            .as_array()
            .unwrap();
        let present = candidates
            .iter()
            .any(|item| item.get("id").unwrap().as_str() == Some(id));
        found += usize::from(present);
        println!(
            "{id} legacy={hit} shortlist={rank:?} discover={present} candidates={}",
            candidates.len()
        );
        for _ in 0..10 {
            let start = Instant::now();
            let response = registry::run(root, &["get".into(), id.into()]).unwrap();
            times.push(start.elapsed().as_micros());
            sizes.push(response.len());
        }
    }
    candidate_bytes.sort();
    println!(
        "Without gold domain, task plus supplied facet: shortlist {ranked}/12 first {first}/12, median {} bytes",
        (candidate_bytes[5] + candidate_bytes[6]) / 2
    );
    times.sort();
    sizes.sort();
    println!(
        "legacy {route}/12 candidate recall {found}/12. {} retrievals p50 {} us p95 {} us median {} bytes",
        times.len(),
        times[59],
        times[113],
        sizes[59]
    );
}
