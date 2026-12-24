//! Run a child process with captured output and a hard time limit.

use std::io::{self, ErrorKind, Read};
use std::process::{Child, Command, Output, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

/// Enough for every legitimate report, small enough to survive a runaway printer.
const MAX_STREAM_BYTES: u64 = 16 * 1024 * 1024;

/// Errors of kind `TimedOut` mean that the process was killed.
pub fn output(command: &mut Command, limit: Duration) -> io::Result<Output> {
    let deadline = Instant::now() + limit;
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = spawn(command)?;
    let stdout = read_in_background(child.stdout.take().expect("piped stdout"));
    let stderr = read_in_background(child.stderr.take().expect("piped stderr"));
    let result = collect(&mut child, &stdout, &stderr, deadline);
    if result.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    result
}

/// Linux refuses to start a new executable while a concurrent fork still holds it open.
fn spawn(command: &mut Command) -> io::Result<Child> {
    for _ in 0..100 {
        match command.spawn() {
            Err(error) if error.kind() == ErrorKind::ExecutableFileBusy => {
                thread::sleep(Duration::from_millis(10));
            }
            result => return result,
        }
    }
    command.spawn()
}

fn read_in_background(stream: impl Read + Send + 'static) -> Receiver<io::Result<Vec<u8>>> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut bytes = Vec::new();
        let result = stream.take(MAX_STREAM_BYTES).read_to_end(&mut bytes);
        let _ = sender.send(result.map(|_| bytes));
    });
    receiver
}

/// Closed pipes signal the exit without polling, so callers can time short processes.
fn collect(
    child: &mut Child,
    stdout: &Receiver<io::Result<Vec<u8>>>,
    stderr: &Receiver<io::Result<Vec<u8>>>,
    deadline: Instant,
) -> io::Result<Output> {
    let expired = || io::Error::new(ErrorKind::TimedOut, "process timed out");
    let receive = |stream: &Receiver<io::Result<Vec<u8>>>| {
        let remaining = deadline.saturating_duration_since(Instant::now());
        stream.recv_timeout(remaining).map_err(|_| expired())?
    };
    let (stdout, stderr) = (receive(stdout)?, receive(stderr)?);
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(Output {
                status,
                stdout,
                stderr,
            });
        }
        if Instant::now() >= deadline {
            return Err(expired());
        }
        thread::sleep(Duration::from_millis(1));
    }
}

#[cfg(test)]
mod tests {
    use super::output;
    use std::io::ErrorKind;
    use std::process::Command;
    use std::time::{Duration, Instant};

    fn shell(windows: &str, unix: &str) -> Command {
        let (program, flag, script) = if cfg!(windows) {
            ("cmd", "/C", windows)
        } else {
            ("sh", "-c", unix)
        };
        let mut command = Command::new(program);
        command.args([flag, script]);
        command
    }

    #[test]
    fn captures_both_streams_and_the_exit_status() {
        let mut command = shell(
            "echo out& echo err 1>&2& exit 3",
            "echo out; echo err >&2; exit 3",
        );
        let result = output(&mut command, Duration::from_secs(20)).unwrap();
        assert_eq!(result.status.code(), Some(3));
        assert_eq!(String::from_utf8_lossy(&result.stdout).trim(), "out");
        assert_eq!(String::from_utf8_lossy(&result.stderr).trim(), "err");
    }

    #[test]
    fn kills_a_process_that_exceeds_its_limit() {
        let mut command = if cfg!(windows) {
            let mut command = Command::new("ping");
            command.args(["-n", "30", "127.0.0.1"]);
            command
        } else {
            let mut command = Command::new("sleep");
            command.arg("30");
            command
        };
        let start = Instant::now();
        let error = output(&mut command, Duration::from_millis(200)).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::TimedOut);
        assert!(start.elapsed() < Duration::from_secs(20));
    }
}
