use engineering_intelligence::args::{Args, Failure, usage};
use engineering_intelligence::json::{self, Value, object};
use engineering_intelligence::router::{self, Request};
use engineering_intelligence::{bench, catalog, date, install};
use std::io::{self, Write};
use std::process::ExitCode;

const VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), "\n");
const HELP: &str = concat!(
    "Engineering Intelligence ",
    env!("CARGO_PKG_VERSION"),
    "

Usage: ei COMMAND [OPTIONS]

Agent registry (JSON):
  master           print entrypoint, policy and master instructions
  mcp              serve read-only tools over stdio
  registry shortlist --query TERMS [--active ID] [--start N] [--limit N]
  registry stats | discover | search [--domain NAME] [--query TEXT] [--tag TAG]
      [--page N] [--limit N]
  registry metadata | resolve | get | references | validate ID ...
      [--active ID for get or references] [--version VERSION for validate]
  All registry operations accept --budget BYTES (default 8500, max 32768).

Legacy routing:
  load TASK        print the policy and the matching skills
  route TASK       preview the same selection
  list             list domains, or the skills of --domain NAME

  --skill ID       require this skill, repeatable
  --deep ID        require this skill and its worked guide, repeatable
  --domain NAME    restrict automatic matches
  --budget BYTES   largest UTF-8 output, default 8500
  --limit COUNT    most automatic matches, default 3
  --active ID      route only, a skill that is already loaded, repeatable
  --json           route only, print the full plan

Maintain the library:
  validate         check every source against catalog.json
  index            rebuild catalog.json from reviewed sources
  audit            list reviews older than --days COUNT, default 180,
                   counted from today or --as-of YYYY-MM-DD

Set up another project:
  install          --target PROJECT [--harness NAME] [--dry-run]
  verify           --target PROJECT
  uninstall        --target PROJECT [--dry-run]

Measure:
  bench            list, prepare, check, report or overhead, see benchmarks/README.md

Put -- before a task that starts with a dash.
Exit status: 0 done, 1 failed or something to act on, 2 wrong usage.
"
);

fn main() -> ExitCode {
    let raw: Result<Vec<String>, Failure> = std::env::args_os()
        .skip(1)
        .map(|item| {
            item.into_string()
                .map_err(|_| usage("arguments must be valid Unicode"))
        })
        .collect();
    match raw.and_then(|raw| run(&raw)) {
        Ok(status) => ExitCode::from(status),
        Err(Failure::Usage(message)) => {
            eprintln!("ei: {message}\nRun ei --help for the commands and options.");
            ExitCode::from(2)
        }
        Err(Failure::Runtime(message)) => {
            eprintln!("ei: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run(raw: &[String]) -> Result<u8, Failure> {
    let mut options = raw.iter().take_while(|item| *item != "--");
    if options.any(|item| item == "--help" || item == "-h") {
        return emit(HELP, 0);
    }
    let (command, rest) = raw.split_first().ok_or_else(|| usage("choose a command"))?;
    match command.as_str() {
        "master" if rest.is_empty() => {
            let root = catalog::root()?;
            emit(&catalog::master(&root, &catalog::load(&root)?)?, 0)
        }
        "mcp" if rest.is_empty() => {
            engineering_intelligence::mcp::serve(&catalog::root()?).map_err(|e| e.to_string())?;
            Ok(0)
        }
        "registry" => emit(
            &engineering_intelligence::registry::run(&catalog::root()?, rest)?,
            0,
        ),
        "--version" => emit(VERSION, 0),
        "load" | "route" => select(command, rest),
        "list" => list(rest),
        "validate" | "index" => maintain(command, rest),
        "audit" => audit(rest),
        "install" | "verify" | "uninstall" => {
            install::run(command, rest, &catalog::root()?)?;
            Ok(0)
        }
        "bench" => {
            let (output, status) = bench::run(rest, &catalog::root()?)?;
            emit(&output, status)
        }
        _ => Err(usage(format!("unknown command {command:?}"))),
    }
}

/// A closed pipe is an error here, not a panic.
fn emit(text: &str, status: u8) -> Result<u8, Failure> {
    let mut stdout = io::stdout().lock();
    stdout
        .write_all(text.as_bytes())
        .and_then(|()| stdout.flush())
        .map_err(|error| format!("cannot write the output: {error}"))?;
    Ok(status)
}

fn select(command: &str, raw: &[String]) -> Result<u8, Failure> {
    let route = command == "route";
    let mut values = vec!["skill", "deep", "domain", "budget", "limit"];
    if route {
        values.push("active");
    }
    let args = Args::parse(raw, &values, if route { &["json"] } else { &[] })?;
    args.at_most(1)?;
    let (include, deep, active) = (args.all("skill"), args.all("deep"), args.all("active"));
    let request = Request {
        task: args.positionals.first().map_or("", String::as_str),
        include: &include,
        deep: &deep,
        active: &active,
        domain: args.last("domain"),
        limit: args.positive("limit", Request::default().limit)?,
        budget: args.positive("budget", Request::default().budget)?,
    };
    if request.task.trim().is_empty() && include.is_empty() && deep.is_empty() {
        return Err(usage("supply a task, --skill or --deep"));
    }
    let root = catalog::root()?;
    let data = catalog::load(&root)?;
    let plan = router::select(&root, &data, &request)?;
    if !route {
        let content = router::render(&root, &data, &plan)?;
        let deferred: Vec<&str> = plan.deferred.iter().map(|(id, _)| id.as_str()).collect();
        if !deferred.is_empty() {
            eprintln!("Deferred: {}", deferred.join(", "));
        }
        return emit(&content, 0);
    }
    if args.has("json") {
        return emit(&(json::pretty(&plan.to_value()) + "\n"), 0);
    }
    let mut output = format!("{} ({} bytes)\n", plan.skills.join(" -> "), plan.bytes);
    for (id, reason) in &plan.deferred {
        output += &format!("Deferred {id} {reason}\n");
    }
    if !plan.release.is_empty() {
        output += &format!("Release {}\n", plan.release.join(" "));
    }
    emit(&output, 0)
}

fn list(raw: &[String]) -> Result<u8, Failure> {
    let args = Args::parse(raw, &["domain"], &[])?;
    args.at_most(0)?;
    let data = catalog::load(&catalog::root()?)?;
    let mut output = String::new();
    if let Some(domain) = args.last("domain") {
        if !data.domains.contains_key(domain) {
            return Err(usage(format!("unknown domain {domain:?}")));
        }
        for (name, skill) in &data.skills {
            if skill.meta.domain == domain {
                output += &format!("{name} - {}\n", skill.meta.description);
            }
        }
    } else {
        for (domain, skills) in &data.domains {
            output += &format!("{domain} {}\n", skills.len());
        }
    }
    emit(&output, 0)
}

fn maintain(command: &str, raw: &[String]) -> Result<u8, Failure> {
    Args::parse(raw, &[], &[])?.at_most(0)?;
    let root = catalog::root()?;
    if command == "index" {
        catalog::write_index(&root)?;
    }
    let data = catalog::validate(&root)?;
    let (skills, domains) = (data.skills.len(), data.domains.len());
    emit(
        &format!("Validated {skills} skills in {domains} domains.\n"),
        0,
    )
}

fn audit(raw: &[String]) -> Result<u8, Failure> {
    let args = Args::parse(raw, &["days", "as-of"], &[])?;
    args.at_most(0)?;
    let days = args.positive("days", 180)? as i64;
    let today = match args.last("as-of") {
        Some(value) => date::parse(value).map_err(usage)?,
        None => date::today_utc(),
    };
    let mut due = Vec::new();
    for (name, skill) in catalog::load(&catalog::root()?)?.skills {
        let age = today - date::parse(&skill.meta.reviewed)?;
        // A review date in the future is a mistake that must not hide a skill.
        if age < 0 || age >= days {
            let reviewed = Value::from(&skill.meta.reviewed);
            due.push((
                name,
                object([("age_days", Value::from(age)), ("reviewed", reviewed)]),
            ));
        }
    }
    let status = u8::from(!due.is_empty());
    emit(&(json::pretty(&Value::Object(due)) + "\n"), status)
}
