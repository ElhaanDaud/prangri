use pn_xtask::{agents, changelog, docs, gates, plan};
use std::collections::BTreeMap;
use std::path::Path;

#[test]
fn detects_dependency_cycles_in_plan() {
    let mut adj: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    adj.insert("a", vec!["b"]);
    adj.insert("b", vec!["c"]);
    adj.insert("c", vec!["a"]);
    let err = plan::detect_cycles(&adj);
    assert!(err.is_err());
}

#[test]
fn accepts_acyclic_plan_dag() {
    let mut adj: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    adj.insert("a", vec![]);
    adj.insert("b", vec!["a"]);
    adj.insert("c", vec!["a", "b"]);
    assert!(plan::detect_cycles(&adj).is_ok());
}

#[test]
fn rejects_ste_filler_verbs_and_contractions() {
    let mut errors = Vec::new();
    let doc = "# Sample\n\n* **Author:** A\n* **Version:** `0.0.1`\n* **Status:** Active\n* **Standard:** ASD-STE100 Issue 9\n\nWe utilize this so it don't break.\n";
    docs::validate_markdown_doc(
        Path::new("."),
        Path::new("design/sample.md"),
        "design/sample.md",
        doc,
        "0.0.1",
        &mut errors,
    );
    assert!(errors.iter().any(|e| e.contains("utilize")));
    assert!(errors.iter().any(|e| e.contains("don't")));
}

#[test]
fn rejects_bare_arxiv_and_banned_tokens() {
    let mut errors = Vec::new();
    let doc = "# Sample\n\n* **Author:** A\n* **Version:** `0.0.1`\n* **Status:** Active\n* **Standard:** ASD-STE100 Issue 9\n\nSee arXiv:2301.00001 and avoid goldfish jargon.\n";
    docs::validate_markdown_doc(
        Path::new("."),
        Path::new("research/sample.md"),
        "research/sample.md",
        doc,
        "0.0.1",
        &mut errors,
    );
    assert!(errors.iter().any(|e| e.contains("https://arxiv.org/abs/")));
    assert!(errors.iter().any(|e| e.contains("goldfish")));
}

#[test]
fn parses_door_front_matter() {
    let raw = "---\ndescription: Run checks.\n---\n\nExecute cargo xtask.\n";
    let (desc, body) = agents::parse_front_matter(raw);
    assert_eq!(desc, "Run checks.");
    assert!(body.contains("Execute cargo xtask."));
}

#[test]
fn inspects_gates_yaml_sections() {
    let sample = "schema_version: 1\nlive_gates:\n  - id: \"W1-dormant-0hz\"\n    status: \"pass\"\n    evidence: \"Cargo.toml\"\nroadmap_gates:\n  - id: \"G14-HW-PI-ZERO\"\n    status: \"bad\"\n    evidence: \"missing/path.rs\"\n";
    let rep = gates::inspect_gates(sample, Path::new(env!("CARGO_MANIFEST_DIR")));
    assert_eq!(rep.live_ids, vec!["W1-dormant-0hz"]);
    assert_eq!(rep.roadmap_ids, vec!["G14-HW-PI-ZERO"]);
    assert_eq!(rep.bad_statuses, vec!["bad"]);
    assert_eq!(rep.missing_evidence, vec!["missing/path.rs"]);
}

#[test]
fn validates_changelog_fragments() {
    let mut ok_errs = Vec::new();
    changelog::validate_fragment(
        "20261223-add-fuzz.md",
        "### Added\n\n* Add fuzz targets.\n",
        &mut ok_errs,
    );
    assert!(ok_errs.is_empty());

    let mut bad_errs = Vec::new();
    changelog::validate_fragment("bad_name.md", "### Unknown\n<<<<<<< HEAD\n", &mut bad_errs);
    assert!(bad_errs.len() >= 3);
}

#[test]
fn checks_six_dossier_frameworks() {
    let mut errs = Vec::new();
    docs::check_dossier_frameworks("dossiers/demo/README.md", "## SWOT Analysis\n", &mut errs);
    assert!(
        errs.iter()
            .any(|e| e.contains("Go-to-Market (GTM) Strategy"))
    );
}
