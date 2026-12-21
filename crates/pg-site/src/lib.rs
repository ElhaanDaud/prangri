#![forbid(unsafe_code)]

pub mod core;
pub mod prangri;

use crate::core::edge::{BuildManifest, ManifestVal, resolve_git_sha};
use crate::core::error::SiteError;
use crate::core::url::{UrlResolver, compute_asset_versions};
use crate::core::verify::verify_site;
use crate::prangri::cli::{BuildOptions, CheckOptions};
use crate::prangri::ingest::ingest_repo;
use crate::prangri::proofs::generate_proofs;
use crate::prangri::routes::emit_site;
use crate::prangri::theme::{prune_unreferenced_brand_assets, write_theme_and_assets};
use std::collections::BTreeMap;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn build_site(opts: &BuildOptions) -> Result<BuildManifest, SiteError> {
    let data = ingest_repo(&opts.repo)?;

    if opts.out.exists() {
        fs::remove_dir_all(&opts.out)?;
    }
    fs::create_dir_all(&opts.out)?;

    write_theme_and_assets(&opts.repo, &opts.out, &data.themes)?;
    let proofs = generate_proofs(&opts.out)?;

    // Compute asset version hashes AFTER proofs and CSS are emitted so all <img>/?v= match.
    let asset_versions = compute_asset_versions(&opts.out.join("assets"))?;
    let resolver =
        UrlResolver::new(&opts.origin, &opts.base_path).with_asset_versions(asset_versions);
    let git_sha = resolve_git_sha(&opts.repo);

    let route_count = emit_site(&data, &proofs, &resolver, &git_sha, &opts.out)?;
    prune_unreferenced_brand_assets(&opts.out)?;

    let stats = verify_site(&opts.repo, &opts.out, &resolver.base_path)?;

    let gates_passed = proofs.gate_report.gates.iter().filter(|g| g.passed).count() as u64;
    let gates_total = proofs.gate_report.gates.len() as u64;

    let mut proof_digests = String::from("{");
    for (idx, p) in proofs.artifacts.iter().enumerate() {
        if idx > 0 {
            proof_digests.push_str(", ");
        }
        proof_digests.push_str(&format!(
            "\"{}\": {{\"width\": {}, \"height\": {}, \"bytes\": {}, \"fnv1a64\": \"{}\"}}",
            p.filename, p.width, p.height, p.bytes, p.fnv1a64
        ));
    }
    proof_digests.push('}');

    let mut extras = BTreeMap::new();
    extras.insert(
        "crate_count".to_owned(),
        ManifestVal::Int(data.crates.len() as u64),
    );
    extras.insert(
        "g13_states_checked".to_owned(),
        ManifestVal::Int(proofs.g13_audit.states_checked as u64),
    );
    extras.insert(
        "g13_min_fg_ratio".to_owned(),
        ManifestVal::Float(proofs.g13_audit.min_fg_canvas_ratio),
    );
    extras.insert(
        "g13_min_capsule_ratio".to_owned(),
        ManifestVal::Float(proofs.g13_audit.min_capsule_ratio),
    );
    extras.insert("gates_passed".to_owned(), ManifestVal::Int(gates_passed));
    extras.insert("gates_total".to_owned(), ManifestVal::Int(gates_total));
    extras.insert(
        "proof_artifacts".to_owned(),
        ManifestVal::RawJson(proof_digests),
    );

    let manifest = BuildManifest {
        git_sha,
        version: data.version,
        origin: resolver.origin,
        base_path: if resolver.base_path.is_empty() {
            "/".to_owned()
        } else {
            resolver.base_path
        },
        route_count,
        js_file_count: stats.js_file_count,
        wasm_file_count: stats.wasm_file_count,
        max_page_gzip_bytes: stats.max_page_gzip_bytes,
        total_bytes: stats.total_bytes,
        broken_link_count: stats.broken_link_count,
        extras,
    };
    manifest.write_to(&opts.out)?;
    Ok(manifest)
}

pub fn check_site(opts: &CheckOptions) -> Result<BuildManifest, SiteError> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let owned_temp;
    let out_dir = match &opts.out {
        Some(path) => path.clone(),
        None => {
            owned_temp =
                std::env::temp_dir().join(format!("pg-site-check-{}-{nanos}", std::process::id()));
            owned_temp
        }
    };
    let build_opts = BuildOptions {
        repo: opts.repo.clone(),
        out: out_dir.clone(),
        origin: opts.origin.clone(),
        base_path: opts.base_path.clone(),
    };
    let manifest = build_site(&build_opts)?;
    if opts.out.is_none() {
        let _ = fs::remove_dir_all(&out_dir);
    }
    Ok(manifest)
}
