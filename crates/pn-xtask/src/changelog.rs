//! Validates `CHANGELOG.md`, `CHANGELOG.d/` fragments, and folds fragments into `## [Unreleased]`.

use crate::{collect_files_with_ext, read_version};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

const ALLOWED_SECTIONS: &[&str] = &["Added", "Changed", "Fixed", "Removed", "Security"];

pub fn check(repo_root: &Path) -> Result<(), String> {
    let version = read_version(repo_root)?;
    let changelog_raw = fs::read_to_string(repo_root.join("CHANGELOG.md"))
        .map_err(|e| format!("Failed reading CHANGELOG.md: {e}"))?;
    let expected_ver = format!("## [{version}]");
    let dir = repo_root.join("CHANGELOG.d");
    let mut errors = Vec::new();

    if !dir.is_dir() {
        return Err("Missing CHANGELOG.d/ directory.".to_owned());
    }
    if !dir.join("README.md").is_file() {
        errors.push("Missing CHANGELOG.d/README.md.".to_owned());
    }
    if !changelog_raw.contains(&expected_ver) && !changelog_raw.contains("## [Unreleased]") {
        errors.push(format!(
            "CHANGELOG.md missing version section '{expected_ver}' or '## [Unreleased]'."
        ));
    }

    let files = collect_files_with_ext(&dir, "md")?;
    let mut fragments = 0usize;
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

pub fn fold(repo_root: &Path) -> Result<(), String> {
    let dir = repo_root.join("CHANGELOG.d");
    if !dir.is_dir() {
        return Err("Missing CHANGELOG.d/ directory.".to_owned());
    }
    let mut fragments = collect_files_with_ext(&dir, "md")?;
    fragments.retain(|p| p.file_name().and_then(|n| n.to_str()) != Some("README.md"));
    if fragments.is_empty() {
        println!("OK: changelog fold found 0 fragments (no-op).");
        return Ok(());
    }

    let mut grouped: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for path in &fragments {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown.md");
        if !is_valid_fragment_name(name) {
            return Err(format!(
                "CHANGELOG.d/{name}: invalid fragment filename; expected YYYYMMDD-<slug>.md."
            ));
        }
        let body = fs::read_to_string(path)
            .map_err(|e| format!("Failed reading 'CHANGELOG.d/{name}': {e}"))?;
        let sections =
            parse_fragment_sections(&body).map_err(|msg| format!("CHANGELOG.d/{name}: {msg}"))?;
        for (sec, items) in sections {
            grouped.entry(sec).or_default().extend(items);
        }
    }

    let changelog_path = repo_root.join("CHANGELOG.md");
    let existing = fs::read_to_string(&changelog_path)
        .map_err(|e| format!("Failed reading CHANGELOG.md: {e}"))?;

    let mut block = String::from("## [Unreleased]\n");
    for sec in ALLOWED_SECTIONS {
        if let Some(items) = grouped.get(*sec) {
            block.push_str(&format!("\n### {sec}\n\n"));
            for item in items {
                block.push_str(item);
                block.push('\n');
            }
        }
    }
    block.push('\n');

    let updated = if existing.contains("## [Unreleased]") {
        let mut out = String::new();
        let mut inserted = false;
        for line in existing.lines() {
            out.push_str(line);
            out.push('\n');
            if !inserted && line.trim() == "## [Unreleased]" {
                out.push('\n');
                for sec in ALLOWED_SECTIONS {
                    if let Some(items) = grouped.get(*sec) {
                        out.push_str(&format!("### {sec}\n\n"));
                        for item in items {
                            out.push_str(item);
                            out.push('\n');
                        }
                        out.push('\n');
                    }
                }
                inserted = true;
            }
        }
        out
    } else if let Some(pos) = existing.find("\n## [") {
        format!("{}\n{}{}", &existing[..pos], block, &existing[pos + 1..])
    } else {
        format!("{}\n\n{block}", existing.trim_end())
    };

    fs::write(&changelog_path, updated).map_err(|e| format!("Failed writing CHANGELOG.md: {e}"))?;
    for path in &fragments {
        fs::remove_file(path)
            .map_err(|e| format!("Failed removing folded fragment '{}': {e}", path.display()))?;
    }
    println!(
        "OK: changelog fold merged {} fragment(s) into CHANGELOG.md.",
        fragments.len()
    );
    Ok(())
}

pub fn validate_fragment(name: &str, text: &str, errors: &mut Vec<String>) {
    if !is_valid_fragment_name(name) {
        errors.push(format!(
            "CHANGELOG.d/{name}: name must match YYYYMMDD-<slug>.md (lowercase ASCII, digits, hyphens)."
        ));
    }
    if let Err(msg) = parse_fragment_sections(text) {
        errors.push(format!("CHANGELOG.d/{name}: {msg}"));
    }
}

pub fn parse_fragment_sections(body: &str) -> Result<BTreeMap<String, Vec<String>>, String> {
    for (idx, line) in body.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("<<<<<<<")
            || trimmed.starts_with("=======")
            || trimmed.starts_with(">>>>>>>")
        {
            return Err(format!("line {}: merge conflict marker found.", idx + 1));
        }
    }

    let mut current: Option<&str> = None;
    let mut sections: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for line in body.lines() {
        let trimmed = line.trim();
        if let Some(heading) = trimmed.strip_prefix("### ") {
            let name = heading.trim();
            if let Some(&allowed) = ALLOWED_SECTIONS.iter().find(|s| **s == name) {
                current = Some(allowed);
            } else {
                return Err(format!(
                    "unsupported section '### {name}'; allowed: {}.",
                    ALLOWED_SECTIONS.join(", ")
                ));
            }
        } else if trimmed.starts_with("* ") || trimmed.starts_with("- ") {
            let Some(sec) = current else {
                return Err("bullet line appears before a '### <Section>' heading.".to_owned());
            };
            sections
                .entry(sec.to_owned())
                .or_default()
                .push(trimmed.to_owned());
        }
    }
    if sections.is_empty() {
        return Err("missing at least one '### <Section>' with a bullet item.".to_owned());
    }
    Ok(sections)
}

fn is_valid_fragment_name(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".md") else {
        return false;
    };
    let bytes = stem.as_bytes();
    if bytes.len() < 10 || bytes[8] != b'-' {
        return false;
    }
    if !bytes[..8].iter().all(u8::is_ascii_digit) {
        return false;
    }
    let slug = &bytes[9..];
    !slug.is_empty()
        && !slug.starts_with(b"-")
        && !slug.ends_with(b"-")
        && slug
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
}
