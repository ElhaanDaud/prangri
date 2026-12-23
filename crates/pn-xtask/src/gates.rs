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

    println!(
        "OK: gates check passed ({} live + {} roadmap gates, all evidence paths valid).",
        report.live_ids.len(),
        report.roadmap_ids.len()
    );
    Ok(())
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
