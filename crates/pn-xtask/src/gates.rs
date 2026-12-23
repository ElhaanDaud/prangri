//! Validates `.srx/gates.yaml` against `crates/pn-shell/src/gates.rs` and local evidence paths.

use std::fs;
use std::path::Path;

const EXPECTED_LIVE_GATES: usize = 20;
const EXPECTED_ROADMAP_GATES: usize = 8;
const VALID_STATUSES: &[&str] = &["planned", "scaffold", "harness_ready", "pass", "blocked"];

#[derive(Debug, Default)]
pub struct GateReport {
    pub live_ids: Vec<String>,
    pub roadmap_ids: Vec<String>,
    pub bad_statuses: Vec<String>,
    pub missing_evidence: Vec<String>,
}

pub fn check(repo_root: &Path) -> Result<(), String> {
    let gates_raw = fs::read_to_string(repo_root.join(".srx/gates.yaml"))
        .map_err(|e| format!("Failed reading .srx/gates.yaml: {e}"))?;
    let report = inspect_gates(&gates_raw, repo_root);
    if report.live_ids.len() != EXPECTED_LIVE_GATES
        || report.roadmap_ids.len() != EXPECTED_ROADMAP_GATES
    {
        return Err(format!(
            ".srx/gates.yaml expected {EXPECTED_LIVE_GATES} live + {EXPECTED_ROADMAP_GATES} roadmap gates, got {} + {}.",
            report.live_ids.len(),
            report.roadmap_ids.len()
        ));
    }
    if !report.bad_statuses.is_empty() {
        return Err(format!(
            ".srx/gates.yaml has invalid status value(s): {}",
            report.bad_statuses.join(", ")
        ));
    }
    if !report.missing_evidence.is_empty() {
        return Err(format!(
            ".srx/gates.yaml references missing local evidence path(s): {}",
            report.missing_evidence.join(", ")
        ));
    }

    let shell_gates_path = repo_root.join("crates/pn-shell/src/gates.rs");
    let shell_gates = fs::read_to_string(&shell_gates_path)
        .map_err(|e| format!("Failed reading crates/pn-shell/src/gates.rs: {e}"))?;
    let mut missing_in_code = Vec::new();
    for id in &report.live_ids {
        let needle = format!("\"{id}\"");
        if !shell_gates.contains(&needle) {
            missing_in_code.push(id.clone());
        }
    }
    if !missing_in_code.is_empty() {
        return Err(format!(
            "Live gate ID(s) in .srx/gates.yaml missing from crates/pn-shell/src/gates.rs: {}",
            missing_in_code.join(", ")
        ));
    }

    check_zero_entitlement_boundary(repo_root)?;

    println!(
        "OK: gates check passed ({} live + {} roadmap gates, all evidence paths valid, zero-entitlement boundary).",
        report.live_ids.len(),
        report.roadmap_ids.len()
    );
    Ok(())
}

const MAX_WALK_DEPTH: usize = 64;

const PROHIBITED_ENTITLEMENT_TOKENS: &[&str] = &[
    "sharbh-enterprise",
    "check_entitlement",
    "license_expiry",
    "license_key_expired",
    "LicenseEnforcer",
    "MeterUsage",
    "RegisterUsage",
];

pub fn check_zero_entitlement_boundary(repo_root: &Path) -> Result<(), String> {
    let mut errors = Vec::new();
    let root_manifest = repo_root.join("Cargo.toml");
    if root_manifest.is_file()
        && let Ok(text) = fs::read_to_string(&root_manifest)
        && text.contains("sharbh-enterprise")
    {
        errors.push("Prohibited reference to 'sharbh-enterprise' in Cargo.toml.".to_owned());
    }

    let crates_dir = repo_root.join("crates");
    if crates_dir.is_dir() {
        for manifest in read_crate_manifests(&crates_dir) {
            if let Ok(text) = fs::read_to_string(&manifest)
                && text.contains("sharbh-enterprise")
            {
                let rel = manifest
                    .strip_prefix(repo_root)
                    .unwrap_or(&manifest)
                    .display();
                errors.push(format!(
                    "Prohibited reference to 'sharbh-enterprise' in {rel}."
                ));
            }
        }
        walk_zero_entitlement_rs(repo_root, &crates_dir, 0, &mut errors);
    }

    if !errors.is_empty() {
        return Err(errors.join("\n"));
    }
    Ok(())
}

fn read_crate_manifests(crates_dir: &Path) -> Vec<std::path::PathBuf> {
    let mut manifests = Vec::new();
    let Ok(entries) = fs::read_dir(crates_dir) else {
        return manifests;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let manifest = path.join("Cargo.toml");
            if manifest.is_file() {
                manifests.push(manifest);
            }
        }
    }
    manifests.sort();
    manifests
}

fn walk_zero_entitlement_rs(repo_root: &Path, dir: &Path, depth: usize, errors: &mut Vec<String>) {
    if depth > MAX_WALK_DEPTH {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();

    let self_validator = repo_root.join("crates/pn-xtask/src/gates.rs");
    let crates_dir = repo_root.join("crates");

    for path in paths {
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            if path.file_name().and_then(|n| n.to_str()) == Some("target") {
                continue;
            }
            walk_zero_entitlement_rs(repo_root, &path, depth + 1, errors);
            continue;
        }
        if !meta.is_file() || path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        if path == self_validator {
            continue;
        }
        let Ok(rel) = path.strip_prefix(&crates_dir) else {
            continue;
        };
        if !rel.components().any(|c| c.as_os_str() == "src") {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        for token in PROHIBITED_ENTITLEMENT_TOKENS {
            if text.contains(token) {
                let display = path.strip_prefix(repo_root).unwrap_or(&path).display();
                errors.push(format!(
                    "Prohibited commercial entitlement token '{token}' in {display}."
                ));
            }
        }
    }
}

pub fn inspect_gates(raw: &str, repo_root: &Path) -> GateReport {
    let mut section = "";
    let mut report = GateReport::default();

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed == "live_gates:" {
            section = "live";
            continue;
        }
        if trimmed == "roadmap_gates:" {
            section = "roadmap";
            continue;
        }
        if let Some(val) = trimmed.strip_prefix("- id:") {
            let id = val.trim().trim_matches('"').trim_matches('\'').to_owned();
            if section == "live" {
                report.live_ids.push(id);
            } else if section == "roadmap" {
                report.roadmap_ids.push(id);
            }
        } else if let Some(val) = trimmed.strip_prefix("status:") {
            let st = val.trim().trim_matches('"').trim_matches('\'');
            if !VALID_STATUSES.contains(&st) {
                report.bad_statuses.push(st.to_owned());
            }
        } else if let Some(val) = trimmed.strip_prefix("evidence:") {
            let ev = val.trim().trim_matches('"').trim_matches('\'');
            if !ev.starts_with("http://") && !ev.starts_with("https://") {
                let rel = ev.split(" (").next().unwrap_or(ev).trim();
                if !rel.is_empty() && !repo_root.join(rel).exists() {
                    report.missing_evidence.push(rel.to_owned());
                }
            }
        }
    }
    report
}

#[cfg(test)]
mod zero_entitlement_tests {
    use super::check_zero_entitlement_boundary;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn enforces_zero_entitlement_boundary() -> Result<(), Box<dyn std::error::Error>> {
        let dir = std::env::temp_dir().join(format!(
            "pn-ze-test-{}-{}",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
        ));
        let clean_src = dir.join("crates/pn-clean/src");
        let self_src = dir.join("crates/pn-xtask/src");
        fs::create_dir_all(&clean_src)?;
        fs::create_dir_all(&self_src)?;
        fs::write(dir.join("Cargo.toml"), "[workspace]\nmembers = []\n")?;
        fs::write(
            dir.join("crates/pn-clean/Cargo.toml"),
            "[package]\nname = \"pn-clean\"\n",
        )?;
        fs::write(clean_src.join("lib.rs"), "pub fn ok() -> bool { true }\n")?;
        fs::write(
            self_src.join("gates.rs"),
            "const X: &str = \"sharbh-enterprise check_entitlement MeterUsage\";\n",
        )?;

        assert!(check_zero_entitlement_boundary(&dir).is_ok());

        let foo_src = dir.join("crates/pn-foo/src");
        fs::create_dir_all(&foo_src)?;
        fs::write(
            dir.join("crates/pn-foo/Cargo.toml"),
            "[dependencies]\nsharbh-enterprise = \"0.1\"\n",
        )?;
        fs::write(
            foo_src.join("lib.rs"),
            "pub fn check_entitlement() {}\npub struct MeterUsage;\n",
        )?;

        let err = match check_zero_entitlement_boundary(&dir) {
            Ok(()) => return Err("expected zero-entitlement check to fail".into()),
            Err(e) => e,
        };
        assert_eq!(err.lines().count(), 3, "unexpected errors:\n{err}");

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }
}
