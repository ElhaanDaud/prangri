use crate::core::error::SiteError;
use crate::core::theme_toml::{ParsedTheme, parse_theme_toml};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct DocPage {
    pub rel_path: String,
    pub source_dir: String,
    pub slug: String,
    pub title: String,
    pub summary: String,
    pub status: String,
    pub is_superseded: bool,
    pub body_md: String,
}

#[derive(Debug, Clone)]
pub struct CrateInfo {
    pub name: String,
    pub description: String,
    pub path: String,
    pub external_deps: usize,
    pub forbids_unsafe: bool,
}

#[derive(Debug, Clone)]
pub struct SiteData {
    pub repo_root: PathBuf,
    pub version: String,
    pub changelog_md: String,
    pub crates: Vec<CrateInfo>,
    pub probe_c_loc: usize,
    pub abi_version: String,
    pub abi_struct_count: usize,
    pub themes: BTreeMap<String, ParsedTheme>,
    pub guide_docs: Vec<DocPage>,
    pub design_docs: Vec<DocPage>,
    pub spec_docs: Vec<DocPage>,
    pub adr_docs: Vec<DocPage>,
}

pub fn ingest_repo(repo_root: &Path) -> Result<SiteData, SiteError> {
    let version = fs::read_to_string(repo_root.join("VERSION"))?
        .trim()
        .to_owned();
    let changelog_md = fs::read_to_string(repo_root.join("CHANGELOG.md")).unwrap_or_default();
    let themes_raw = fs::read_to_string(repo_root.join("brand/themes/prangri.toml"))?;
    let themes = parse_theme_toml(&themes_raw)?;

    let crates = ingest_workspace_crates(repo_root)?;

    let probe_c = fs::read_to_string(repo_root.join("probes/sbc/main.c")).unwrap_or_default();
    let probe_c_loc = probe_c.lines().count();

    let sbc_h = fs::read_to_string(repo_root.join("wave2/sbc/abi/sbc.h")).unwrap_or_default();
    let abi_version = sbc_h
        .lines()
        .find_map(|l| {
            l.trim()
                .strip_prefix("#define SRX_ABI_VERSION")
                .map(|v| v.trim().to_owned())
        })
        .unwrap_or_else(|| "1u".to_owned());
    let abi_struct_count = sbc_h
        .lines()
        .filter(|l| l.trim_start().starts_with("typedef struct"))
        .count();

    let guide_specs = [
        ("README.md", "overview"),
        ("AGENTS.md", "agents"),
        ("CONTRIBUTING.md", "contributing"),
        ("SECURITY.md", "security"),
        ("GOVERNANCE.md", "governance"),
    ];
    let mut guide_docs = Vec::new();
    for (rel, slug) in guide_specs {
        let path = repo_root.join(rel);
        if path.is_file() {
            guide_docs.push(parse_doc(repo_root, rel, slug)?);
        }
    }

    let design_docs = ingest_dir_docs(repo_root, "design")?;
    let spec_docs = ingest_dir_docs(repo_root, "specs")?;
    let adr_docs = ingest_dir_docs(repo_root, "adr")?;

    Ok(SiteData {
        repo_root: repo_root.to_path_buf(),
        version,
        changelog_md,
        crates,
        probe_c_loc,
        abi_version,
        abi_struct_count,
        themes,
        guide_docs,
        design_docs,
        spec_docs,
        adr_docs,
    })
}

fn ingest_workspace_crates(repo_root: &Path) -> Result<Vec<CrateInfo>, SiteError> {
    let root_toml = fs::read_to_string(repo_root.join("Cargo.toml"))?;
    let mut members = Vec::new();
    let mut in_members = false;
    for line in root_toml.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("members") && trimmed.contains('[') {
            in_members = true;
            continue;
        }
        if in_members {
            if trimmed.starts_with(']') {
                break;
            }
            let cleaned = trimmed.trim_end_matches(',').trim().trim_matches('"');
            if !cleaned.is_empty() {
                members.push(cleaned.to_owned());
            }
        }
    }
    members.sort();

    let mut out = Vec::new();
    for rel in members {
        let cargo_path = repo_root.join(&rel).join("Cargo.toml");
        if !cargo_path.is_file() {
            continue;
        }
        let raw = fs::read_to_string(&cargo_path)?;
        let mut name = rel.clone();
        let mut description = String::new();
        let mut in_pkg = false;
        let mut in_deps = false;
        let mut external_deps = 0usize;

        for line in raw.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with('[') && trimmed.ends_with(']') {
                in_pkg = trimmed == "[package]";
                in_deps = trimmed == "[dependencies]";
                continue;
            }
            if in_pkg {
                if let Some(v) = trimmed.strip_prefix("name =") {
                    name = v.trim().trim_matches('"').to_owned();
                } else if let Some(v) = trimmed.strip_prefix("description =") {
                    description = v.trim().trim_matches('"').to_owned();
                }
            } else if in_deps
                && !trimmed.is_empty()
                && !trimmed.starts_with('#')
                && !trimmed.contains("path =")
            {
                external_deps += 1;
            }
        }

        let lib_rs =
            fs::read_to_string(repo_root.join(&rel).join("src/lib.rs")).unwrap_or_default();
        let forbids_unsafe = lib_rs.contains("#![forbid(unsafe_code)]");

        out.push(CrateInfo {
            name,
            description,
            path: rel,
            external_deps,
            forbids_unsafe,
        });
    }
    Ok(out)
}

fn ingest_dir_docs(repo_root: &Path, dir_rel: &str) -> Result<Vec<DocPage>, SiteError> {
    let dir = repo_root.join(dir_rel);
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut entries: Vec<_> = fs::read_dir(&dir)?.filter_map(Result::ok).collect();
    entries.sort_by_key(|e| e.file_name());

    let mut out = Vec::new();
    for entry in entries {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(fname) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if !fname.ends_with(".md") || fname.eq_ignore_ascii_case("README.md") {
            continue;
        }
        let slug = fname.trim_end_matches(".md").to_owned();
        let rel = format!("{dir_rel}/{fname}");
        out.push(parse_doc(repo_root, &rel, &slug)?);
    }
    Ok(out)
}

fn parse_doc(repo_root: &Path, rel_path: &str, slug: &str) -> Result<DocPage, SiteError> {
    let md = fs::read_to_string(repo_root.join(rel_path))?;
    let title = md
        .lines()
        .find_map(|l| l.strip_prefix("# ").map(|t| t.trim().to_owned()))
        .unwrap_or_else(|| slug.to_owned())
        .replace('`', "");

    let status = md
        .lines()
        .take(24)
        .find_map(|l| {
            let t = l.trim();
            t.strip_prefix("* **Status:**")
                .or_else(|| t.strip_prefix("**Status:**"))
                .map(|v| {
                    v.trim()
                        .replace(" (Reviewed via EGM Stages 5–9)", "")
                        .replace(" (Reviewed via EGM Stages 5-9)", "")
                })
        })
        .unwrap_or_else(|| "Active".to_owned());

    let is_superseded = status.to_ascii_lowercase().starts_with("superseded");

    let cleaned_for_summary = crate::core::markdown::strip_internal_review_sections(&md);
    let summary = extract_summary(&cleaned_for_summary, &title);
    let source_dir = Path::new(rel_path)
        .parent()
        .and_then(Path::to_str)
        .unwrap_or("")
        .replace('\\', "/");

    Ok(DocPage {
        rel_path: rel_path.to_owned(),
        source_dir,
        slug: slug.to_owned(),
        title,
        summary,
        status,
        is_superseded,
        body_md: md,
    })
}

fn extract_summary(md: &str, fallback: &str) -> String {
    for line in md.lines() {
        let t = line.trim();
        if t.is_empty()
            || t.starts_with('#')
            || t.starts_with('*')
            || t.starts_with('-')
            || t.starts_with('|')
            || t.starts_with('>')
            || t.starts_with('<')
            || t.starts_with("```")
        {
            continue;
        }
        let cleaned = t
            .replace("**", "")
            .replace('`', "")
            .replace("*(", "(")
            .replace(")*", ")");
        if cleaned.chars().count() > 28 {
            if cleaned.chars().count() > 165 {
                let prefix: String = cleaned.chars().take(162).collect();
                return format!("{prefix}...");
            }
            return cleaned;
        }
    }
    fallback.to_owned()
}
