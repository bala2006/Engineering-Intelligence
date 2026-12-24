use crate::app::{Metadata, Skill, Skills, closure};
fn node(names: &[&str]) -> Skill {
    Skill {
        meta: Metadata {
            requires: names.iter().map(|s| s.to_string()).collect(),
        },
    }
}
fn graph() -> Skills {
    [
        ("a", node(&["c", "b"])),
        ("b", node(&["d"])),
        ("c", node(&["d", "d"])),
        ("d", node(&[])),
        ("x", node(&["missing"])),
        ("y", node(&["z"])),
        ("z", node(&["y"])),
    ]
    .into_iter()
    .map(|(n, s)| (n.to_string(), s))
    .collect()
}
fn run(g: &Skills, ids: &[&str]) -> Result<Vec<String>, String> {
    let roots: Vec<_> = ids.iter().map(|s| s.to_string()).collect();
    closure(g, &roots)
}
pub fn preserve_shared_and_unreachable() {
    assert_eq!(
        run(&graph(), &["a", "a", "b"]).unwrap(),
        ["d", "c", "b", "a"]
    );
    assert!(run(&graph(), &[]).unwrap().is_empty());
}
pub fn preserve_roots() {
    assert_eq!(run(&graph(), &["b", "a"]).unwrap(), ["d", "b", "c", "a"]);
}
pub fn feature_failure_order() {
    let mut g = graph();
    g.insert("r".into(), node(&["a", "y", "missing"]));
    assert_eq!(
        run(&g, &["b", "r", "x"]).unwrap_err(),
        "cycle: r -> y -> z -> y"
    );
    assert_eq!(run(&g, &["x", "r"]).unwrap_err(), "unknown skill: missing");
    assert_eq!(
        run(&g, &["a", "ghost"]).unwrap_err(),
        "unknown skill: ghost"
    );
}
pub fn feature_pending_siblings() {
    let mut g = graph();
    g.insert("c".into(), node(&["b", "d"]));
    assert_eq!(run(&g, &["a"]).unwrap(), ["d", "b", "c", "a"]);
    g.insert("c".into(), node(&["c"]));
    assert_eq!(run(&g, &["a"]).unwrap_err(), "cycle: a -> c -> c");
}
pub fn feature_dense() {
    let mut g = Skills::new();
    for i in 0..600 {
        g.insert(
            i.to_string(),
            Skill {
                meta: Metadata {
                    requires: (0..i).rev().map(|n| n.to_string()).collect(),
                },
            },
        );
    }
    let expected: Vec<_> = (0..600).map(|n| n.to_string()).collect();
    assert_eq!(run(&g, &["599"]).unwrap(), expected);
}
pub fn feature_deep() {
    std::thread::Builder::new()
        .stack_size(256 * 1024)
        .spawn(|| {
            let mut g = Skills::new();
            for i in 0..50000 {
                g.insert(i.to_string(), node(&[&(i + 1).to_string()]));
            }
            g.insert("50000".into(), node(&[]));
            let result = run(&g, &["0"]).unwrap();
            assert_eq!(result.len(), 50001);
            assert!(
                result
                    .iter()
                    .rev()
                    .enumerate()
                    .all(|(i, v)| *v == i.to_string())
            );
        })
        .unwrap()
        .join()
        .unwrap();
}
