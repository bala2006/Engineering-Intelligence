use engineering_intelligence::json;
use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Stdio},
};
pub fn model_call(model: &str, project: &Path, log: &Path, prompt: &str) -> String {
    let mut child = Command::new("codex")
        .current_dir(project)
        .args([
            "exec",
            "--ephemeral",
            "--no-read-memories",
            "--no-subagents",
            "--web-search",
            "disabled",
            "--skip-git-repo-check",
            "--sandbox",
            "read-only",
            "--model",
            model,
            "--effort",
            "medium",
            "--json",
            "-",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(prompt.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    fs::write(log, &out.stdout).unwrap();
    assert!(out.status.success(), "inspect {}", log.display());
    let mut answer = None;
    for line in std::str::from_utf8(&out.stdout).unwrap().lines() {
        let e = json::parse(line).unwrap();
        if let Some(usage) = e.get("usage") {
            println!("{} {}", log.display(), json::stringify(usage));
        }
        if let Some(item) = e.get("item") {
            if item.get("type").and_then(|v| v.as_str()) == Some("agent_message") {
                answer = item.get("text").and_then(|v| v.as_str()).map(String::from);
            }
        }
    }
    answer.expect("no agent response")
}
