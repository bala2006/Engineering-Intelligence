//! Trusted runner, compiled together with one reviewed submission and its checks.

use std::panic;
use std::time::Instant;

pub fn run(checks: &[(&str, fn())], workload: Option<fn()>) {
    panic::set_hook(Box::new(|_| {}));
    let mut passed = true;
    for (name, check) in checks {
        // The leading newline keeps results parseable after unterminated submission output.
        match panic::catch_unwind(*check) {
            Ok(()) => println!("\n{name} PASS"),
            Err(payload) => {
                passed = false;
                let reason = payload
                    .downcast_ref::<String>()
                    .map(String::as_str)
                    .or_else(|| payload.downcast_ref::<&str>().copied())
                    .unwrap_or("panicked");
                let line = reason.split_whitespace().collect::<Vec<_>>().join(" ");
                println!("\n{name} FAIL {line}");
            }
        }
    }
    let Some(workload) = workload.filter(|_| passed) else {
        return;
    };
    workload();
    let mut samples = [0.0; 7];
    for sample in &mut samples {
        let start = Instant::now();
        workload();
        *sample = start.elapsed().as_secs_f64() * 1e3;
    }
    samples.sort_by(f64::total_cmp);
    println!("\nworkload_ms {}", samples[samples.len() / 2]);
}
