//! Validates `CHANGELOG.md` and flat fragment files under `CHANGELOG.d/`.

use crate::{collect_files_with_ext, read_version};
use std::fs;
use std::path::Path;

const ALLOWED_HEADINGS: &[&str] = &[
    "### Added",
    "### Changed",
    "### Fixed",
    "### Removed",
    "### Security",
];

pub fn check(repo_root: &Path) -> Result<(), String> {
    let version = read_version(repo_root)?;
    let changelog_raw = fs::read_to_string(repo_root.join("CHANGELOG.md"))
        .map_err(|e| format!("Failed reading CHANGELOG.md: {e}"))?;
    let expected_ver = format!("## [{version}]");
    if !changelog_raw.contains(&expected_ver) {
        return Err(format!(
            "CHANGELOG.md missing version section '{expected_ver}'."
        ));
    }

    let dir = repo_root.join("CHANGELOG.d");
    if !dir.is_dir() {
        return Err("Missing CHANGELOG.d/ directory.".to_owned());
    }
    let files = collect_files_with_ext(&dir, "md")?;
    let mut fragments = 0usize;
    let mut errors = Vec::new();
    for path in files {
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if name == "README.md" {
            continue;
        }
        fragments += 1;
        let text = fs::read_to_string(&path)
            .map_err(|e| format!("Failed reading 'CHANGELOG.d/{name}': {e}"))?;
        validate_fragment(name, &text, &mut errors);
    }

    if !errors.is_empty() {
        return Err(format!(
            "changelog check failed with {} error(s):\n  - {}",
            errors.len(),
            errors.join("\n  - ")
        ));
    }
    println!("OK: changelog check passed (VERSION={version}, {fragments} fragment(s)).");
    Ok(())
}

pub fn validate_fragment(name: &str, text: &str, errors: &mut Vec<String>) {
    if !is_valid_fragment_name(name) {
        errors.push(format!(
            "CHANGELOG.d/{name}: name must match YYYYMMDD-<slug>.md (lowercase ASCII, digits, hyphens)."
        ));
    }
    let mut saw_heading = false;
    for (idx, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("<<<<<<<")
            || trimmed.starts_with("=======")
            || trimmed.starts_with(">>>>>>>")
        {
            errors.push(format!(
                "CHANGELOG.d/{name}:{}: merge conflict marker found.",
                idx + 1
            ));
        }
        if trimmed.starts_with("### ") {
            if ALLOWED_HEADINGS.contains(&trimmed) {
                saw_heading = true;
            } else {
                errors.push(format!(
                    "CHANGELOG.d/{name}:{}: disallowed heading '{trimmed}'.",
                    idx + 1
                ));
            }
        }
    }
    if !saw_heading {
        errors.push(format!(
            "CHANGELOG.d/{name}: missing allowed section heading (e.g. '### Added')."
        ));
    }
}

fn is_valid_fragment_name(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".md") else {
        return false;
    };
    let bytes = stem.as_bytes();
    if bytes.len() < 10 || bytes[8] != b'-' {
        return false;
    }
    bytes[..8].iter().all(u8::is_ascii_digit)
        && bytes[9..]
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
}
