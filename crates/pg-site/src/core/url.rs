use crate::core::error::SiteError;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct UrlResolver {
    pub origin: String,
    pub base_path: String,
    pub asset_versions: BTreeMap<String, String>,
}

impl UrlResolver {
    pub fn new(origin: &str, base_path: &str) -> Self {
        let clean_origin = origin.trim_end_matches('/').to_owned();
        let trimmed = base_path.trim().trim_matches('/');
        let clean_base = if trimmed.is_empty() {
            String::new()
        } else {
            format!("/{trimmed}")
        };
        Self {
            origin: clean_origin,
            base_path: clean_base,
            asset_versions: BTreeMap::new(),
        }
    }

    pub fn with_asset_versions(mut self, versions: BTreeMap<String, String>) -> Self {
        self.asset_versions = versions;
        self
    }

    pub fn href(&self, route: &str) -> String {
        if route.starts_with("http://") || route.starts_with("https://") {
            return route.to_owned();
        }
        let path = if route.starts_with('/') {
            route.to_owned()
        } else {
            format!("/{route}")
        };
        if self.base_path.is_empty() {
            path
        } else {
            format!("{}{path}", self.base_path)
        }
    }

    pub fn canonical(&self, route: &str) -> String {
        format!("{}{}", self.origin, self.href(route))
    }

    pub fn asset(&self, rel: &str) -> String {
        let clean = rel.trim_start_matches('/');
        let base = self.href(&format!("/assets/{clean}"));
        match self.asset_versions.get(clean) {
            Some(ver) => format!("{base}?v={ver}"),
            None => base,
        }
    }
}

pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

pub fn compute_asset_versions(assets_dir: &Path) -> Result<BTreeMap<String, String>, SiteError> {
    let mut out = BTreeMap::new();
    collect_asset_hashes(assets_dir, assets_dir, &mut out)?;
    Ok(out)
}

fn collect_asset_hashes(
    root: &Path,
    dir: &Path,
    out: &mut BTreeMap<String, String>,
) -> Result<(), SiteError> {
    if !dir.is_dir() {
        return Ok(());
    }
    let mut entries: Vec<_> = fs::read_dir(dir)?.filter_map(Result::ok).collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            collect_asset_hashes(root, &path, out)?;
        } else if path.is_file()
            && let Ok(rel) = path.strip_prefix(root)
        {
            let key = rel.to_string_lossy().replace('\\', "/");
            let bytes = fs::read(&path)?;
            let hash = fnv1a64(&bytes);
            let full = format!("{hash:016x}");
            out.insert(key, full.chars().take(12).collect());
        }
    }
    Ok(())
}
