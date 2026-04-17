use std::io::Write;
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

pub struct ExecResult {
    pub output: String,
    pub elapsed: Duration,
    pub timed_out: bool,
}

pub fn execute_with_input(
    executable_name: &str,
    input_data: &str,
    timeout_secs: u64,
) -> Result<ExecResult, String> {
    let mut child = Command::new(executable_name)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| format!("Failed to run executable: {}", executable_name))?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(input_data.as_bytes())
            .map_err(|e| format!("Failed to write to stdin: {}", e))?;
    }

    let start_time = Instant::now();
    let timeout = Duration::from_secs(timeout_secs);

    loop {
        if let Ok(Some(_)) = child.try_wait() {
            break;
        }
        if start_time.elapsed() > timeout {
            let _ = child.kill();
            return Ok(ExecResult {
                output: String::new(),
                elapsed: start_time.elapsed(),
                timed_out: true,
            });
        }
        sleep(Duration::from_millis(10));
    }

    let output = child
        .wait_with_output()
        .map_err(|e| format!("Failed to read stdout: {}", e))?;

    Ok(ExecResult {
        output: String::from_utf8_lossy(&output.stdout).to_string(),
        elapsed: start_time.elapsed(),
        timed_out: false,
    })
}
