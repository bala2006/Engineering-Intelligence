//! Replay observed agent queries and selections. No model, network or tracing needed.
use engineering_intelligence::json;
use std::{env, process::Command, time::Instant};

fn main() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let bin = root
        .join("target/release")
        .join(format!("ei{}", env::consts::EXE_SUFFIX));
    let cases: [(&str, &[&str]); 4] = [
        (
            "graph shortlist",
            &[
                "shortlist",
                "--query",
                "iterative-DFS stack-frames postorder cycle-path BTreeMap",
            ],
        ),
        ("graph get", &["get", "software-graphs"]),
        (
            "replay shortlist",
            &[
                "shortlist",
                "--query",
                "Rust HashMap transactional staging idempotency iterator-unwind",
            ],
        ),
        (
            "replay get",
            &["get", "distributed-delivery", "software-rust"],
        ),
    ];
    let mut samples = vec![vec![]; cases.len()];
    for round in 0..=50 {
        for offset in 0..cases.len() {
            let i = (round + offset) % cases.len();
            let (_, args) = cases[i];
            let start = Instant::now();
            let out = Command::new(&bin)
                .arg("registry")
                .args(args)
                .output()
                .unwrap();
            let wall = start.elapsed().as_micros();
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
            let parsed = json::parse(std::str::from_utf8(&out.stdout).unwrap()).unwrap();
            let data = parsed.get("data").unwrap();
            if args[0] == "get" {
                let items = data.as_array().unwrap();
                for id in &args[1..] {
                    assert!(
                        items
                            .iter()
                            .any(|row| row.get("id").unwrap().as_str() == Some(id))
                    );
                }
            } else {
                assert!(
                    !data
                        .get("candidates")
                        .unwrap()
                        .as_object()
                        .unwrap()
                        .is_empty()
                );
            }
            let internal = parsed.get("elapsed_us").unwrap().as_i64().unwrap();
            if round > 0 {
                samples[i].push((wall, internal));
            }
        }
    }
    for ((label, _), mut row) in cases.into_iter().zip(samples) {
        row.sort_unstable_by_key(|r| r.0);
        let wall = (row[24].0, row[47].0);
        row.sort_unstable_by_key(|r| r.1);
        println!(
            "{label} n=50 CLI us p50={} p95={} registry us p50={} p95={}",
            wall.0, wall.1, row[24].1, row[47].1
        );
    }
}
