//! Static site check delegator for `crates/pn-site`.

use std::path::Path;
use std::process::Command;

pub fn check(repo_root: &Path) -> Result<(), String> {
    let status = Command::new("cargo")
        .current_dir(repo_root)
        .args([
            "run",
            "--release",
            "--manifest-path",
            "crates/pn-site/Cargo.toml",
            "--",
            "check",
            "--repo",
            ".",
        ])
        .status()
        .map_err(|e| format!("Failed running pn-site check: {e}"))?;
    if !status.success() {
        return Err(format!("pn-site check exited with {status}."));
    }
    Ok(())
}
