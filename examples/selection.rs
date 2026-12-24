//! Opt-in offline scoring of model selections, with a separate live collection mode.
mod common;
use engineering_intelligence::{
    json::{self, Value, object},
    registry,
    scratch::Scratch,
};
use std::{env, fs, path::Path};

fn main() {
    let args: Vec<_> = env::args().collect();
    assert_eq!(args.len(), 3, "selection MODEL|score DIRECTORY");
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = Path::new(&args[2]);
    let live = args[1] != "score";
    if live {
        fs::create_dir(dir).unwrap();
    }
    let rows: Vec<_> = include_str!("../benchmarks/selection.tsv")
        .lines()
        .map(|row| row.split_once('\t').unwrap())
        .collect();
    let project = Scratch::new().unwrap();
    let collect = |stage: &str, prompt: String| {
        let path = dir.join(format!("{stage}.txt"));
        if live {
            let response = common::model_call(
                &args[1],
                &project,
                &dir.join(format!("{stage}.jsonl")),
                &prompt,
            );
            fs::write(&path, response).unwrap();
        }
        let result: Vec<_> = fs::read_to_string(path)
            .unwrap()
            .lines()
            .map(|s| s.trim().to_string())
            .collect();
        result
    };
    let stats = registry::run(root, &["stats".into()]).unwrap();
    let tasks = rows
        .iter()
        .map(|(_, task)| *task)
        .collect::<Vec<_>>()
        .join("\n");
    let terms = collect(
        "scope",
        format!(
            "No tools. For each of the {} independent issues output a single line of domain|terms. Choose one exact domain from these stats: {stats} Then a literal pipe, then 3 to 6 search words for the specific decision. No numbering, blank lines or Markdown.\n{tasks}",
            rows.len()
        ),
    );
    assert_eq!(terms.len(), rows.len());
    let mut report = Vec::new();
    for arm in ["merged", "compact"] {
        let mut hits = 0;
        let mut first = 0;
        let mut correct = 0;
        let mut bytes = 0;
        for (batch, group) in rows.chunks(5).enumerate() {
            let mut prompt = format!(
                "No tools. Independently select one best candidate ID per issue, or NONE if no candidate fits. Output exactly {} lines in order, each just an ID or NONE, no numbering.\n",
                group.len()
            );
            let mut pages = Vec::new();
            for (i, (_, task)) in group.iter().enumerate() {
                let (domain, query) = terms[batch * 5 + i].split_once('|').unwrap();
                let flags = if arm == "merged" {
                    ["discover", "--domain", domain.trim()]
                } else {
                    ["shortlist", "--query", query.trim()]
                };
                let response = registry::run(root, &flags.map(String::from)).unwrap();
                let v = json::parse(&response).unwrap();
                let candidates = v.get("data").unwrap().get("candidates").unwrap();
                let ids: Vec<String> = match candidates {
                    Value::Array(a) => a
                        .iter()
                        .map(|v| v.get("id").unwrap().as_str().unwrap().into())
                        .collect(),
                    Value::Object(o) => o.iter().map(|(id, _)| id.clone()).collect(),
                    _ => unreachable!(),
                };
                let metadata = json::stringify(candidates);
                bytes += metadata.len();
                prompt += &format!("Issue: {task}\nCandidates: {metadata}\n");
                pages.push(ids);
            }
            let choices = collect(&format!("{arm}-{batch}"), prompt);
            assert_eq!(choices.len(), group.len());
            for (((expected, _), ids), choice) in group.iter().zip(pages).zip(choices) {
                assert!(choice == "NONE" || ids.contains(&choice), "{choice}");
                let rank = ids.iter().position(|s| s == expected).map(|n| n + 1);
                hits += usize::from(rank.is_some());
                first += usize::from(rank == Some(1));
                correct += usize::from(choice == *expected);
                report.push(object([
                    ("arm", arm.into()),
                    ("expected", (*expected).into()),
                    ("rank", rank.into()),
                    ("choice", choice.as_str().into()),
                ]));
            }
        }
        println!(
            "{arm}: first={first} offered={hits} chosen={correct} n={} candidate_bytes={bytes}",
            rows.len()
        );
    }
    if live {
        fs::write(dir.join("report.json"), json::pretty(&Value::Array(report))).unwrap();
    }
}
