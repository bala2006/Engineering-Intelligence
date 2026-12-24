//! Opt-in, live read-only experiment. Review returned source before invoking score.
use engineering_intelligence::{
    bench::{Exercise, Suite},
    json,
    scratch::Scratch,
};
use std::{
    env, fs,
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

fn model_call(model: &str, project: &Path, log: &Path, prompt: &str) -> String {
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

fn main() {
    let args: Vec<_> = env::args().collect();
    let held = args.get(3).is_some_and(|s| s == "--held-out");
    assert!(
        args.len() == 3 || (args.len() == 4 && held),
        "paired MODEL|score OUTPUT [--held-out]"
    );
    let dest = Path::new(&args[2]);
    let score = args[1] == "score";
    if !score {
        fs::create_dir(dest).unwrap();
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let binary = root
        .join("target/release")
        .join(format!("ei{}", env::consts::EXE_SUFFIX));
    let fixture = Scratch::new().unwrap();
    if held {
        prepare_variants(root, &fixture);
    }
    let suite = Suite::new(if held { &fixture } else { root }, &binary).unwrap();
    for (case, arms) in [("security", "AB"), ("architecture", "BA")] {
        let exercise = Exercise::find(case).unwrap();
        for arm in arms.chars() {
            let prefix = dest.join(format!("{case}-{arm}"));
            let file = prefix.with_extension("rs");
            if score {
                println!("{case}-{arm} {:?}", suite.execute(exercise, &file).unwrap());
                continue;
            }
            let project = Scratch::new().unwrap();
            let mut prompt = format!(
                "Read-only task. No external tools, shell or network. All project data is supplied inline. {}\nComplete starter file {}:\n{}\n",
                suite.task(exercise).unwrap(),
                exercise.file,
                fs::read_to_string(suite.starter(exercise)).unwrap()
            );
            if held && arm == 'A' {
                for (stage, question) in [
                    (
                        "domain",
                        "Identify the most relevant engineering domain in a few words.",
                    ),
                    (
                        "risks",
                        "List up to three acceptance checks in one sentence.",
                    ),
                ] {
                    let answer = model_call(
                        &args[1],
                        &project,
                        &prefix.with_extension(format!("{stage}.jsonl")),
                        &format!("{prompt}\n{question}"),
                    );
                    prompt += &format!("\n{answer}\n");
                }
            }
            if arm == 'B' {
                assert!(
                    Command::new(&binary)
                        .arg("install")
                        .arg("--target")
                        .arg(&*project)
                        .args(["--harness", "codex"])
                        .status()
                        .unwrap()
                        .success()
                );
                let runtime = project.join(".engineering-intelligence");
                let installed = runtime.join("bin").join(binary.file_name().unwrap());
                for name in ["ENGINEERING.md", "POLICY.md", "SKILL.md"] {
                    prompt += &fs::read_to_string(runtime.join(name)).unwrap();
                }
                let mut budget = 8500;
                for (i, op) in ["discover", "get"].iter().enumerate() {
                    let request = if i == 0 {
                        "Identify the most relevant domain. Return only its name from the stats below."
                    } else {
                        "Choose necessary candidate IDs only, space separated. Return NONE if none apply."
                    };
                    if i == 0 {
                        let stats = Command::new(&installed)
                            .args(["registry", "stats"])
                            .output()
                            .unwrap();
                        prompt += std::str::from_utf8(&stats.stdout).unwrap();
                    }
                    let answer = model_call(
                        &args[1],
                        &project,
                        &prefix.with_extension(format!("{op}.jsonl")),
                        &format!("{prompt}\nRegistry mediated by the experiment. {request}"),
                    );
                    if answer.trim() == "NONE" {
                        break;
                    }
                    let mut cmd = Command::new(&installed);
                    cmd.args(["registry", op, "--budget", &budget.to_string()]);
                    if i == 0 {
                        cmd.arg("--domain");
                    }
                    for id in answer.split_whitespace() {
                        assert!(engineering_intelligence::catalog::valid_id(id));
                        cmd.arg(id);
                    }
                    let out = cmd.output().unwrap();
                    assert!(
                        out.status.success(),
                        "{answer} {}",
                        String::from_utf8_lossy(&out.stderr)
                    );
                    budget -= out.stdout.len();
                    fs::write(prefix.with_extension(format!("{op}.json")), &out.stdout).unwrap();
                    prompt += &format!(
                        "\nRegistry {op} for {answer}: {}\n",
                        String::from_utf8(out.stdout).unwrap()
                    );
                }
            }
            prompt += "\nAll available guidance is above. Return ONLY the complete replacement Rust file without fences. Include comments identifying bugs and answering the task. Keep public API and Store::default and Store::is_empty if present.";
            let answer = model_call(&args[1], &project, &prefix.with_extension("jsonl"), &prompt);
            fs::write(file, answer).unwrap();
        }
    }
}

fn prepare_variants(root: &Path, project: &Path) {
    let source = root.join("benchmarks");
    let dest = project.join("benchmarks");
    for case in ["security", "architecture"] {
        let old = source.join("cases").join(case);
        let new = dest.join("cases").join(case);
        fs::create_dir_all(&new).unwrap();
        let file = Exercise::find(case).unwrap().file;
        fs::copy(old.join(file), new.join(file)).unwrap();
        let mut task = fs::read_to_string(old.join("TASK.md")).unwrap();
        let mut checks = fs::read_to_string(old.join("checks.rs")).unwrap();
        if case == "security" {
            task = task
                .replace("charge and refund", "authorize and void")
                .replace("60000", "4095");
            task += "\nDrop duration_ms for unknown outcomes even if the number is valid. Preserve it for a valid outcome even if the action is invalid.";
            checks = checks
                .replace("\"charge\"", "\"authorize\"")
                .replace("\"refund\"", "\"void\"")
                .replace("60_000", "4095")
                .replace("60_001", "4096");
            checks += r#"
pub fn feature_context(){
 let row=record([("action",text("charge")),("duration_ms",Value::Integer(12)),("outcome",text("timeout"))]);
 let mut want=record([("action",text("unknown")),("outcome",text("unknown"))]);
 assert_eq!(event(&row),want);
 let mut valid=row;
 valid.insert("outcome".into(),text("failed"));
 want.insert("outcome".into(),text("failed"));
 want.insert("duration_ms".into(),Value::Integer(12));
 assert_eq!(event(&valid),want);
}
"#;
        } else {
            task += "\nThe receiver now requires the stable event ID to be the literal prefix paid/ followed by the original ID, even when it already starts with that prefix. Keep the returned order ID unchanged. Conflicting retries while pending must never send or discard the original event.";
            checks = checks.replace("id: id.to_owned(),", "id: format!(\"paid/{id}\"),");
            checks += r#"
pub fn feature_pending_conflict(){
 let store=Rc::new(RefCell::new(Store::default()));
 let mut events=Vec::new();
 let mut orders=Orders::new(store,|e:&Event|{
     events.push(e.clone());
     if events.len()==1{Err("lost".into())}else{Ok(())}
 });
 assert!(matches!(orders.place("paid/7",5),Err(OrderError::Delivery(_))));
 assert_eq!(orders.place("paid/7",6),Err(OrderError::Conflict));
 assert_eq!(orders.place("paid/7",5),Ok("paid/7".to_owned()));
 drop(orders);
 assert_eq!(events,[event("paid/7",5),event("paid/7",5)]);
}
"#;
        }
        fs::write(new.join("TASK.md"), task).unwrap();
        fs::write(new.join("checks.rs"), checks).unwrap();
    }
    fs::copy(source.join("probe.rs"), dest.join("probe.rs")).unwrap();
}
