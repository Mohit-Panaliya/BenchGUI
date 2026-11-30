use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tokio::process::Command as TokioCommand;

/// Resolved bench root directory.
pub fn bench_root() -> PathBuf {
    std::env::var("BENCH_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/home/giris/bench"))
}

pub fn bench_bin() -> String {
    std::env::var("BENCH_BIN").unwrap_or_else(|_| "bench".to_string())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandResult {
    pub success: bool,
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
    pub command: String,
}

/// Run a bench command synchronously (collects full output).
pub async fn run_bench(args: &[&str]) -> CommandResult {
    let cmd_str = format!("{} {}", bench_bin(), args.join(" "));
    let output = TokioCommand::new(bench_bin())
        .args(args)
        .current_dir(bench_root())
        .output()
        .await;

    match output {
        Ok(o) => CommandResult {
            success: o.status.success(),
            exit_code: o.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&o.stdout).to_string(),
            stderr: String::from_utf8_lossy(&o.stderr).to_string(),
            command: cmd_str,
        },
        Err(e) => CommandResult {
            success: false,
            exit_code: -1,
            stdout: String::new(),
            stderr: format!("failed to spawn bench: {}", e),
            command: cmd_str,
        },
    }
}

/// Run bench with a specific site context (bench --site <site> <cmd>).
pub async fn run_site(site: &str, args: &[&str]) -> CommandResult {
    let mut full: Vec<&str> = vec!["--site", site];
    full.extend_from_slice(args);
    run_bench(&full).await
}

/// List sites in the bench.
pub async fn list_sites() -> CommandResult {
    run_bench(&["list-sites"]).await
}

/// List apps (bench-level).
pub async fn list_apps() -> CommandResult {
    run_bench(&["version"]).await
}

/// Get bench version info.
pub async fn bench_version() -> CommandResult {
    run_bench(&["--version"]).await
}

/// Check if a path is a valid bench root.
pub fn is_bench_root(p: &Path) -> bool {
    p.join("sites").is_dir() && p.join("apps").is_dir()
}
