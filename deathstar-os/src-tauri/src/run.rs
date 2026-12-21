//! Runs system tools off the UI thread, with a timeout, so a slow or stuck
//! tool can never freeze the window.

use std::path::Path;
use std::time::Duration;
use tokio::process::Command;

/// Default limit for one system tool call.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(4);

/// Runs `program args...` and returns trimmed stdout, or a readable error.
pub async fn run(program: &str, args: &[&str]) -> Result<String, String> {
    run_with_timeout(program, args, DEFAULT_TIMEOUT).await
}

pub async fn run_with_timeout(
    program: &str,
    args: &[&str],
    limit: Duration,
) -> Result<String, String> {
    let child = Command::new(program)
        .args(args)
        .kill_on_drop(true)
        .output();

    let output = tokio::time::timeout(limit, child)
        .await
        .map_err(|_| format!("{program} took longer than {}s", limit.as_secs()))?
        .map_err(|e| format!("couldn't start {program}: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            format!("{program} failed ({})", output.status)
        } else {
            format!("{program}: {stderr}")
        });
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// Runs one AppleScript line.
pub async fn osascript(script: &str) -> Result<String, String> {
    run("/usr/bin/osascript", &["-e", script]).await
}

/// Finds a Homebrew tool. Apps opened from Finder get a minimal PATH that
/// doesn't include Homebrew, so look in the usual places directly.
pub fn find_tool(name: &str) -> Option<String> {
    ["/opt/homebrew/bin", "/usr/local/bin"]
        .iter()
        .map(|dir| format!("{dir}/{name}"))
        .find(|p| Path::new(p).exists())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn returns_trimmed_stdout() {
        assert_eq!(run("echo", &["  hi  "]).await.unwrap(), "hi");
    }

    #[tokio::test]
    async fn reports_failure_with_stderr() {
        let err = run("sh", &["-c", "echo nope >&2; exit 3"]).await.unwrap_err();
        assert_eq!(err, "sh: nope");
    }

    #[tokio::test]
    async fn times_out() {
        let err = run_with_timeout("sleep", &["5"], Duration::from_millis(200))
            .await
            .unwrap_err();
        assert!(err.contains("took longer"), "{err}");
    }

    #[tokio::test]
    async fn missing_program_is_an_error() {
        let err = run("definitely-not-a-real-tool", &[]).await.unwrap_err();
        assert!(err.starts_with("couldn't start"), "{err}");
    }
}
