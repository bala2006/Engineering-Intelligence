//! Live, mediated Rust repair trials. Scoring is a separate explicit operation.
mod common;
use engineering_intelligence::{
    bench::{Exercise, Suite},
    catalog, json,
    scratch::Scratch,
};
use std::{env, fs, path::Path, process::Command, time::Instant};

fn main() {
    let args: Vec<_> = env::args().collect();
    assert_eq!(
        args.len(),
        6,
        "field MODEL|score DIRECTORY CASE ARM EI_BINARY"
    );
    let case = match args[3].as_str() {
        "build-plan" => "build-plan",
        "replay" => "replay",
        _ => panic!("unknown case"),
    };
    let arm = args[4].as_str();
    assert!(matches!(arm, "control" | "merged" | "compact"));
    let dir = Path::new(&args[2]).join(format!("{case}-{arm}"));
    let binary = Path::new(&args[5]).canonicalize().unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let suite = Suite::new(root, &binary).unwrap();
    let ex = Exercise {
        name: case,
        file: "service.rs",
    };
    let file = dir.join("service.rs");
    if args[1] == "score" {
        let out = suite.execute(&ex, &file).unwrap();
        println!("{case} {arm} {:?}", out.tests);
        if !out.passed() {
            std::process::exit(1)
        }
        return;
    }
    fs::create_dir_all(&args[2]).unwrap();
    fs::create_dir(&dir).unwrap();
    let project = Scratch::new().unwrap();
    let call = |stage: &str, prompt: &str| {
        println!("{case} {arm} {stage} input_bytes={}", prompt.len());
        common::model_call(
            &args[1],
            &project,
            &dir.join(format!("{stage}.jsonl")),
            prompt,
        )
    };
    let run = |stage: &str, flags: Vec<&str>| {
        let start = Instant::now();
        let result = Command::new(&binary).args(flags).output().unwrap();
        println!(
            "{stage} {} bytes {} us",
            result.stdout.len(),
            start.elapsed().as_micros()
        );
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        fs::write(dir.join(stage), &result.stdout).unwrap();
        String::from_utf8(result.stdout).unwrap()
    };
    let task = suite.task(&ex).unwrap();
    let base = format!(
        "No tools or external access. All inputs are supplied inline. Rust 2024, stable, std only.\n{task}"
    );
    let mut brief = base.clone();
    let mut final_prompt = base.clone();
    if arm == "control" {
        let domain = call(
            "scope",
            &format!("{base}\nName the relevant engineering disciplines only, up to six words."),
        );
        brief += &format!("\n{domain}");
        let risks = call(
            "choose",
            &format!(
                "{brief}\nName the two most important acceptance checks in one sentence only."
            ),
        );
        final_prompt += &format!("\n{domain}\n{risks}");
    } else {
        let master = run("master", vec!["master"]);
        brief += &master;
        final_prompt += &master;
        let mut remaining = 8500usize;
        let page = if arm == "merged" {
            let stats = run("stats", vec!["registry", "stats"]);
            brief += &stats;
            let domain = call(
                "scope",
                &format!(
                    "{brief}\nChoose the most relevant domain from stats. Output only one exact domain name."
                ),
            );
            run(
                "candidates",
                vec!["registry", "discover", "--domain", domain.trim()],
            )
        } else {
            let terms = call(
                "scope",
                &format!(
                    "{brief}\nSupply 3 to 6 concrete search terms about the decisions, separated by spaces. Output only terms."
                ),
            );
            run(
                "candidates",
                vec!["registry", "shortlist", "--query", terms.trim()],
            )
        };
        remaining = remaining.checked_sub(page.len()).unwrap();
        brief += &page;
        let ids = call(
            "choose",
            &format!(
                "{brief}\nSelect only the one or two most useful candidate IDs. Output space-separated IDs only or NONE."
            ),
        );
        if arm == "merged" {
            final_prompt = brief;
        }
        if ids.trim() != "NONE" {
            let value = json::parse(&page).unwrap();
            let candidates = value.get("data").unwrap().get("candidates").unwrap();
            let budget = remaining.to_string();
            let mut flags = vec!["registry", "get", "--budget", &budget];
            for id in ids.split_whitespace() {
                assert!(catalog::valid_id(id));
                assert!(
                    candidates.get(id).is_some()
                        || candidates.as_array().is_some_and(|a| a
                            .iter()
                            .any(|v| v.get("id").and_then(|v| v.as_str()) == Some(id))),
                    "unlisted selection: {id}"
                );
                flags.push(id)
            }
            assert!(flags.len() <= 6);
            final_prompt += &run("bundle", flags);
        }
    }
    let source = fs::read_to_string(suite.starter(&ex)).unwrap();
    let answer = call(
        "solve",
        &format!(
            "{final_prompt}\nComplete starter service.rs:\n{source}\nReturn ONLY the complete replacement Rust source, without Markdown fences. Include the requested comments. No external tools."
        ),
    );
    fs::write(file, answer).unwrap();
}
