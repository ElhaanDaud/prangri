//! Documentation, header, link, Mermaid, arXiv, banned-token, STE prose, and version checks.

use crate::{collect_files_with_ext, read_version, to_posix};
use std::fs;
use std::path::{Component, Path, PathBuf};

const DOC_DIRS: &[&str] = &[
    "design",
    "principles",
    "specs",
    "adr",
    "features",
    "brand",
    "dossiers",
    "research",
    "plan",
    "learn",
    "scripts",
    "CHANGELOG.d",
];

const ROOT_DOCS: &[&str] = &[
    "README.md",
    "AGENTS.md",
    "GEMINI.md",
    "CONTRIBUTING.md",
    "DEFERRED.md",
];

const BANNED_FILLER_VERBS: &[&str] = &[
    "utilize",
    "utilizes",
    "utilized",
    "leverage",
    "leverages",
    "leveraged",
    "ensure",
    "ensures",
    "ensured",
];

const BANNED_CONTRACTIONS: &[&str] = &[
    "don't",
    "can't",
    "won't",
    "isn't",
    "aren't",
    "doesn't",
    "haven't",
    "it's",
    "didn't",
    "wasn't",
    "weren't",
    "couldn't",
    "wouldn't",
    "shouldn't",
];

const BANNED_WORKFLOW_TOKENS: &[&str] = &[
    "goldfish",
    "egm-zoom-out",
    "egm-synthesizer",
    "reviewed via egm",
];

pub fn check(repo_root: &Path) -> Result<(), String> {
    let version = read_version(repo_root)?;
    let mut errors = Vec::new();

    check_crate_versions(repo_root, &version, &mut errors)?;
    check_no_shell_scripts(repo_root, &mut errors)?;
    check_wave2_abi_headers(repo_root, &mut errors)?;
    check_wave3_packages(repo_root, &mut errors)?;

    let mut files = Vec::new();
    for rel in ROOT_DOCS {
        let p = repo_root.join(rel);
        if p.is_file() {
            files.push(p);
        }
    }
    for dir in DOC_DIRS {
        let found = collect_files_with_ext(&repo_root.join(dir), "md")?;
        files.extend(found);
    }
    files.sort();
    files.dedup();

    for path in &files {
        let rel = path
            .strip_prefix(repo_root)
            .map(to_posix)
            .unwrap_or_else(|_| to_posix(path));
        let content = fs::read_to_string(path)
            .map_err(|e| format!("Failed reading '{}': {e}", path.display()))?;
        validate_markdown_doc(repo_root, path, &rel, &content, &version, &mut errors);
    }

    if repo_root.join("DEFERRED.md").is_file() {
        let deferred = fs::read_to_string(repo_root.join("DEFERRED.md"))
            .map_err(|e| format!("Failed reading DEFERRED.md: {e}"))?;
        if !deferred.contains("| ID |") {
            errors.push("DEFERRED.md missing register table header '| ID |'.".to_owned());
        }
    }

    if !errors.is_empty() {
        return Err(format!(
            "docs check failed with {} error(s):\n  - {}",
            errors.len(),
            errors.join("\n  - ")
        ));
    }
    println!(
        "OK: docs check passed ({} markdown files, VERSION={version}).",
        files.len()
    );
    Ok(())
}

pub fn validate_markdown_doc(
    repo_root: &Path,
    path: &Path,
    rel: &str,
    content: &str,
    version: &str,
    errors: &mut Vec<String>,
) {
    let skip_header = rel == "README.md"
        || rel.starts_with("plan/epics/")
        || rel.starts_with("plan/tasks/")
        || rel == ".agents/README.md";
    if !skip_header {
        let head = strip_front_matter(content);
        let header_window: String = head.lines().take(24).collect::<Vec<_>>().join("\n");
        let expected_ver = format!("`{version}`");
        if !header_window.contains("Author:") {
            errors.push(format!("{rel}: missing 'Author:' header field."));
        }
        if !header_window.contains("Version:") || !header_window.contains(&expected_ver) {
            errors.push(format!(
                "{rel}: missing 'Version:' header matching {expected_ver}."
            ));
        }
        if !header_window.contains("Status:") {
            errors.push(format!("{rel}: missing 'Status:' header field."));
        }
        if !header_window.contains("ASD-STE100 Issue 9") {
            errors.push(format!(
                "{rel}: missing 'Standard: ASD-STE100 Issue 9' header field."
            ));
        }
    }

    let mut in_fence = false;
    let mut in_mermaid = false;
    for (idx, line) in content.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            if !in_fence {
                in_fence = true;
                in_mermaid = trimmed.starts_with("```mermaid");
            } else {
                in_fence = false;
                in_mermaid = false;
            }
            continue;
        }
        if in_fence {
            if in_mermaid {
                check_mermaid_line(rel, line_no, line, errors);
            }
            continue;
        }

        let prose = strip_inline_code(line);
        check_ste_prose(rel, line_no, &prose, errors);
        if rel != "design/gui.md" {
            let token_prose = prose
                .replace(" (Reviewed via EGM Stages 5–9)", "")
                .replace(" (Reviewed via EGM Stages 5-9)", "");
            check_banned_tokens(rel, line_no, &token_prose, errors);
        }
        check_bare_arxiv(rel, line_no, &prose, errors);
        check_relative_links(repo_root, path, rel, line_no, &prose, errors);
    }

    if rel.starts_with("dossiers/") && rel != "dossiers/README.md" && rel.ends_with("/README.md") {
        check_dossier_frameworks(rel, content, errors);
    }
}

pub fn check_dossier_frameworks(rel: &str, content: &str, errors: &mut Vec<String>) {
    for heading in [
        "## How Prangri Surpasses or Uses This",
        "## SWOT Analysis",
        "## STRIDE Threat Model",
        "## Competitive Positioning and TCO",
        "## Jobs-to-be-Done, Personas, and Switching Costs",
        "## Failure-Mode and Effects Analysis (FMEA)",
        "## Go-to-Market (GTM) Strategy",
    ] {
        if !content.contains(heading) {
            errors.push(format!("{rel}: missing required section '{heading}'."));
        }
    }
}

fn strip_front_matter(content: &str) -> &str {
    if let Some(rest) = content.strip_prefix("---\n")
        && let Some(end) = rest.find("\n---\n")
    {
        return &rest[end + 5..];
    }
    content
}

fn strip_inline_code(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut in_code = false;
    for ch in line.chars() {
        if ch == '`' {
            in_code = !in_code;
            out.push(' ');
        } else if !in_code {
            out.push(ch);
        }
    }
    out
}

fn check_mermaid_line(rel: &str, line_no: usize, line: &str, errors: &mut Vec<String>) {
    let lower = line.to_ascii_lowercase();
    for bad_tag in [
        "<br>", "<br/>", "<br />", "<b>", "</b>", "<i>", "</i>", "<span>", "</div>",
    ] {
        if lower.contains(bad_tag) {
            errors.push(format!(
                "{rel}:{line_no}: HTML tag '{bad_tag}' is forbidden inside Mermaid diagram."
            ));
        }
    }
    for directive in ["%%{", "classdef ", "style "] {
        if lower.trim_start().starts_with(directive) {
            errors.push(format!(
                "{rel}:{line_no}: directive '{directive}' is forbidden inside Mermaid diagram."
            ));
        }
    }
}

fn check_ste_prose(rel: &str, line_no: usize, prose: &str, errors: &mut Vec<String>) {
    let stripped = strip_link_urls(prose);
    let lower = stripped.to_ascii_lowercase();
    for word in BANNED_FILLER_VERBS {
        if contains_word(&lower, word) {
            errors.push(format!(
                "{rel}:{line_no}: banned ASD-STE100 filler verb '{word}'."
            ));
        }
    }
    let normalized = lower.replace('\u{2019}', "'");
    for contraction in BANNED_CONTRACTIONS {
        if contains_word(&normalized, contraction) {
            errors.push(format!(
                "{rel}:{line_no}: banned ASD-STE100 contraction '{contraction}'."
            ));
        }
    }
}

fn check_banned_tokens(rel: &str, line_no: usize, prose: &str, errors: &mut Vec<String>) {
    let stripped = strip_link_urls(prose).to_ascii_lowercase();
    if contains_word(&stripped, "prx") {
        errors.push(format!(
            "{rel}:{line_no}: forbidden legacy prefix 'prx' detected."
        ));
    }
    for token in BANNED_WORKFLOW_TOKENS {
        if stripped.contains(token) {
            errors.push(format!(
                "{rel}:{line_no}: forbidden internal workflow token '{token}' detected."
            ));
        }
    }
}

fn strip_link_urls(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b']' && i + 1 < bytes.len() && bytes[i + 1] == b'(' {
            out.push(']');
            i += 2;
            let mut depth = 1usize;
            while i < bytes.len() && depth > 0 {
                if bytes[i] == b'(' {
                    depth += 1;
                } else if bytes[i] == b')' {
                    depth -= 1;
                }
                i += 1;
            }
            out.push(' ');
            continue;
        }
        if let Some(ch) = s[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

fn contains_word(haystack: &str, needle: &str) -> bool {
    let bytes = haystack.as_bytes();
    let mut start = 0usize;
    while let Some(pos) = haystack[start..].find(needle) {
        let abs = start + pos;
        let end = abs + needle.len();
        let left_ok =
            abs == 0 || (!bytes[abs - 1].is_ascii_alphanumeric() && bytes[abs - 1] != b'_');
        let right_ok =
            end >= bytes.len() || (!bytes[end].is_ascii_alphanumeric() && bytes[end] != b'_');
        if left_ok && right_ok {
            return true;
        }
        start = abs + 1;
    }
    false
}

fn check_bare_arxiv(rel: &str, line_no: usize, prose: &str, errors: &mut Vec<String>) {
    let lower = prose.to_ascii_lowercase();
    let mut start = 0usize;
    while let Some(pos) = lower[start..].find("arxiv:") {
        let abs = start + pos;
        let after = &lower[abs + 6..];
        let digits: String = after
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        if digits.len() >= 9 && digits.contains('.') {
            let line_prefix = &prose[..abs];
            if !line_prefix.ends_with('[') && !line_prefix.contains("https://arxiv.org/abs/") {
                errors.push(format!(
                    "{rel}:{line_no}: bare 'arXiv:{digits}' must be a clickable https://arxiv.org/abs/{digits} link."
                ));
            }
        }
        start = abs + 6;
    }
}

fn check_relative_links(
    repo_root: &Path,
    path: &Path,
    rel: &str,
    line_no: usize,
    prose: &str,
    errors: &mut Vec<String>,
) {
    let Some(parent) = path.parent() else {
        return;
    };
    let mut rest = prose;
    while let Some(open) = rest.find("](") {
        let after = &rest[open + 2..];
        let Some(close) = after.find(')') else {
            break;
        };
        let target = after[..close].trim();
        rest = &after[close + 1..];
        if target.is_empty()
            || target.starts_with('#')
            || target.starts_with("http://")
            || target.starts_with("https://")
            || target.starts_with("mailto:")
        {
            continue;
        }
        let target_no_frag = target.split('#').next().unwrap_or(target);
        if target_no_frag.is_empty() {
            continue;
        }
        let posix_target = target_no_frag.replace('\\', "/");
        let joined = if let Some(abs) = posix_target.strip_prefix('/') {
            repo_root.join(abs)
        } else {
            parent.join(&posix_target)
        };
        let normalized = normalize_path(&joined);
        if !normalized.exists() {
            errors.push(format!("{rel}:{line_no}: broken relative link '{target}'."));
        }
    }
}

fn normalize_path(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn check_crate_versions(
    repo_root: &Path,
    version: &str,
    errors: &mut Vec<String>,
) -> Result<(), String> {
    let root_cargo = repo_root.join("Cargo.toml");
    let root_text = fs::read_to_string(&root_cargo)
        .map_err(|e| format!("Failed reading root Cargo.toml: {e}"))?;
    let expected = format!("version = \"{version}\"");
    if !root_text.lines().any(|l| l.trim() == expected) {
        errors.push(format!(
            "Cargo.toml: missing workspace version matching {expected}."
        ));
    }

    let crates_dir = repo_root.join("crates");
    if !crates_dir.is_dir() {
        return Ok(());
    }
    let mut entries = fs::read_dir(&crates_dir)
        .map_err(|e| format!("Failed reading crates/: {e}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed iterating crates/: {e}"))?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let cargo = entry.path().join("Cargo.toml");
        if !cargo.is_file() {
            continue;
        }
        let rel = cargo
            .strip_prefix(repo_root)
            .map(to_posix)
            .unwrap_or_else(|_| to_posix(&cargo));
        let text =
            fs::read_to_string(&cargo).map_err(|e| format!("Failed reading '{rel}': {e}"))?;
        let inherits = text.lines().any(|l| l.trim() == "version.workspace = true");
        let literal = text.lines().any(|l| l.trim() == expected);
        if !inherits && !literal {
            errors.push(format!(
                "{rel}: crate version must match {expected} or version.workspace = true."
            ));
        }
    }
    Ok(())
}

fn check_no_shell_scripts(repo_root: &Path, errors: &mut Vec<String>) -> Result<(), String> {
    for dir_name in ["scripts", "benches"] {
        let dir = repo_root.join(dir_name);
        if !dir.is_dir() {
            continue;
        }
        for ext in ["sh", "bash", "ps1"] {
            for path in collect_files_with_ext(&dir, ext)? {
                let rel = path
                    .strip_prefix(repo_root)
                    .map(to_posix)
                    .unwrap_or_else(|_| to_posix(&path));
                errors.push(format!(
                    "{rel}: shell/PowerShell script is forbidden under {dir_name}/."
                ));
            }
        }
    }
    Ok(())
}

pub fn check_wave2_abi_headers(repo_root: &Path, errors: &mut Vec<String>) -> Result<(), String> {
    let wave2 = repo_root.join("wave2");
    if !wave2.is_dir() {
        return Ok(());
    }
    let mut entries = fs::read_dir(&wave2)
        .map_err(|e| format!("Failed reading wave2/: {e}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed iterating wave2/: {e}"))?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let mod_dir = entry.path();
        if !mod_dir.is_dir() {
            continue;
        }
        let Some(mod_name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        let sn_file = mod_dir.join(format!("{mod_name}.sn"));
        if !sn_file.is_file() {
            continue;
        }
        let header_path = mod_dir.join("abi").join(format!("{mod_name}.h"));
        let rel = format!("wave2/{mod_name}/abi/{mod_name}.h");
        if !header_path.is_file() {
            errors.push(format!(
                "{rel}: missing tracked C11 ABI header for wave2/{mod_name}/{mod_name}.sn."
            ));
            continue;
        }
        let header =
            fs::read_to_string(&header_path).map_err(|e| format!("Failed reading '{rel}': {e}"))?;
        if !header.contains("#define SRX_ABI_VERSION 1u") {
            errors.push(format!("{rel}: missing '#define SRX_ABI_VERSION 1u'."));
        }
    }
    Ok(())
}

pub fn check_wave3_packages(repo_root: &Path, errors: &mut Vec<String>) -> Result<(), String> {
    let wave3 = repo_root.join("wave3");
    if !wave3.is_dir() {
        return Ok(());
    }
    let mut entries = fs::read_dir(&wave3)
        .map_err(|e| format!("Failed reading wave3/: {e}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed iterating wave3/: {e}"))?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let pkg_dir = entry.path();
        if !pkg_dir.is_dir() {
            continue;
        }
        let Some(pkg_name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        for required in ["sn.toml", "sn.lock", "src/lib.sn"] {
            if !pkg_dir.join(required).is_file() {
                errors.push(format!(
                    "wave3/{pkg_name}/{required}: missing required Wave 3 package file."
                ));
            }
        }
        let header_path = pkg_dir.join("abi").join(format!("{pkg_name}.h"));
        let rel = format!("wave3/{pkg_name}/abi/{pkg_name}.h");
        if !header_path.is_file() {
            errors.push(format!(
                "{rel}: missing tracked C11 ABI header for wave3/{pkg_name}."
            ));
            continue;
        }
        let header =
            fs::read_to_string(&header_path).map_err(|e| format!("Failed reading '{rel}': {e}"))?;
        if !header.contains("#define SRX_ABI_VERSION 1u") {
            errors.push(format!("{rel}: missing '#define SRX_ABI_VERSION 1u'."));
        }
    }
    Ok(())
}
