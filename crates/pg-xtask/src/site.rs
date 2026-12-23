//! Static site check delegator for `crates/pg-site`.

use std::path::Path;
use std::process::Command;

pub fn check(repo_root: &Path) -> Result<(), String> {
    let status = Command::new("cargo")
        .current_dir(repo_root)
        .args([
            "run",
            "--release",
            "--manifest-path",
            "crates/pg-site/Cargo.toml",
            "--",
            "check",
            "--repo",
            ".",
        ])
        .status()
        .map_err(|e| format!("Failed running pg-site check: {e}"))?;
    if !status.success() {
        return Err(format!("pg-site check exited with {status}."));
    }
    Ok(())
}
