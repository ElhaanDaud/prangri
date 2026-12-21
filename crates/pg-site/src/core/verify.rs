use crate::core::error::SiteError;
use crate::core::png::{PNG_SIGNATURE, probe_image_dimensions, probe_png_dims};
use flate2::{Compression, GzBuilder};
use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

pub const PAGE_GZIP_HARD_CAP: usize = 153_600;
pub const PROOF_PNG_HARD_CAP: u64 = 102_400;
pub const SITE_TOTAL_HARD_CAP: u64 = 12 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct VerifyStats {
    pub js_file_count: usize,
    pub wasm_file_count: usize,
    pub max_page_gzip_bytes: usize,
    pub total_bytes: u64,
    pub broken_link_count: usize,
}

pub fn deterministic_gzip_len(bytes: &[u8]) -> Result<usize, SiteError> {
    let mut encoder = GzBuilder::new()
        .mtime(0)
        .operating_system(0)
        .write(Vec::new(), Compression::best());
    encoder.write_all(bytes)?;
    Ok(encoder.finish()?.len())
}

pub fn verify_site(
    repo_root: &Path,
    out_dir: &Path,
    base_path: &str,
) -> Result<VerifyStats, SiteError> {
    let repo_js = count_repo_js_files(repo_root)?;
    if repo_js > 0 {
        return Err(SiteError::SecurityViolation(format!(
            "Repository contains {repo_js} tracked/source .js file(s)."
        )));
    }

    let mut js_count = 0usize;
    let mut wasm_count = 0usize;
    let mut total_bytes = 0u64;
    let mut html_files = Vec::new();
    let mut all_rel_paths = Vec::new();
    walk_out(
        out_dir,
        out_dir,
        &mut js_count,
        &mut wasm_count,
        &mut total_bytes,
        &mut html_files,
        &mut all_rel_paths,
    )?;

    if js_count > 0 || wasm_count > 0 {
        return Err(SiteError::SecurityViolation(format!(
            "Static output contains {js_count} .js and {wasm_count} .wasm file(s); expected 0."
        )));
    }

    for rel in &all_rel_paths {
        if rel.contains("brand/drafts/") || rel.contains("brand/social/") {
            return Err(SiteError::SecurityViolation(format!(
                "Forbidden archive asset leaked into output: {rel}"
            )));
        }
        if rel.starts_with("assets/proofs/") && rel.ends_with(".png") {
            let full = out_dir.join(rel);
            let bytes = fs::read(&full)?;
            if bytes.len() as u64 > PROOF_PNG_HARD_CAP {
                return Err(SiteError::BudgetExceeded(format!(
                    "Proof PNG {rel} ({} B) exceeds {PROOF_PNG_HARD_CAP} B cap.",
                    bytes.len()
                )));
            }
            if !bytes.starts_with(PNG_SIGNATURE) || probe_png_dims(&bytes).is_none() {
                return Err(SiteError::InvalidInput(format!(
                    "Proof PNG {rel} has invalid PNG header."
                )));
            }
        }
    }

    if total_bytes > SITE_TOTAL_HARD_CAP {
        return Err(SiteError::BudgetExceeded(format!(
            "Output size {total_bytes} B exceeds {SITE_TOTAL_HARD_CAP} B cap."
        )));
    }

    let headers_path = out_dir.join("_headers");
    if !headers_path.is_file() {
        return Err(SiteError::SecurityViolation(
            "Output missing Cloudflare _headers file.".to_owned(),
        ));
    }
    let headers = fs::read_to_string(&headers_path)?;
    for required in [
        "script-src 'none'",
        "frame-ancestors 'none'",
        "form-action 'none'",
        "X-Frame-Options: DENY",
    ] {
        if !headers.contains(required) {
            return Err(SiteError::SecurityViolation(format!(
                "_headers missing required directive '{required}'."
            )));
        }
    }

    let css_path = out_dir.join("assets/site.css");
    if css_path.is_file() {
        let css = fs::read_to_string(&css_path)?;
        check_duplicate_keyframes(&css_path, &css)?;
    }

    let mut broken = 0usize;
    let mut max_gzip = 0usize;
    let mut seen_titles: BTreeSet<String> = BTreeSet::new();

    for path in &html_files {
        let bytes = fs::read(path)?;
        let html = String::from_utf8_lossy(&bytes).into_owned();
        let lower = html.to_ascii_lowercase();
        let rel_out = path
            .strip_prefix(out_dir)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");

        for banned in [
            "<script",
            "href=\"javascript:",
            "src=\"javascript:",
            "action=\"javascript:",
            "formaction=\"javascript:",
            "<iframe",
            "<object",
            "<embed",
            "<applet",
            "style=\"",
            "assets/brand/drafts/",
            "assets/brand/social/",
        ] {
            if lower.contains(banned) {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel_out}: forbidden token '{banned}' detected."
                )));
            }
        }
        if let Some(attr) = find_inline_event_handler(&lower) {
            return Err(SiteError::SecurityViolation(format!(
                "{rel_out}: forbidden inline event handler '{attr}' detected."
            )));
        }

        check_external_assets(&rel_out, &html)?;
        check_img_dimensions(&rel_out, out_dir, &html, base_path)?;
        check_internal_links(out_dir, &rel_out, &html, base_path, &mut broken)?;
        check_unguarded_emails(&rel_out, &html)?;

        let visible = strip_style_and_svg(&html).to_ascii_lowercase();
        if contains_word_token(&visible, "prx") {
            return Err(SiteError::SecurityViolation(format!(
                "{rel_out}: forbidden legacy prefix 'prx' detected in visible text."
            )));
        }
        for banned_jargon in [
            "goldfish",
            "egm-zoom-out",
            "egm-synthesizer",
            "reviewed via egm",
        ] {
            if visible.contains(banned_jargon) {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel_out}: forbidden internal workflow jargon '{banned_jargon}' detected."
                )));
            }
        }

        let gz_len = deterministic_gzip_len(&bytes)?;
        if gz_len > max_gzip {
            max_gzip = gz_len;
        }
        if gz_len > PAGE_GZIP_HARD_CAP {
            return Err(SiteError::BudgetExceeded(format!(
                "{rel_out} gzip size {gz_len} B exceeds {PAGE_GZIP_HARD_CAP} B cap."
            )));
        }

        if rel_out != "404.html"
            && let Some(title) = extract_title(&html)
            && !seen_titles.insert(title.clone())
        {
            return Err(SiteError::InvalidInput(format!(
                "Duplicate <title> '{title}' detected in '{rel_out}'."
            )));
        }
    }

    if broken > 0 {
        return Err(SiteError::BrokenLink(format!(
            "Found {broken} broken internal link(s)."
        )));
    }

    Ok(VerifyStats {
        js_file_count: repo_js + js_count,
        wasm_file_count: wasm_count,
        max_page_gzip_bytes: max_gzip,
        total_bytes,
        broken_link_count: broken,
    })
}

fn count_repo_js_files(repo_root: &Path) -> Result<usize, SiteError> {
    let mut count = 0usize;
    walk_repo_for_js(repo_root, &mut count)?;
    Ok(count)
}

fn walk_repo_for_js(dir: &Path, count: &mut usize) -> Result<(), SiteError> {
    if !dir.is_dir() {
        return Ok(());
    }
    let mut entries: Vec<_> = fs::read_dir(dir)?.filter_map(Result::ok).collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let name = entry.file_name();
        let name_s = name.to_string_lossy();
        if matches!(name_s.as_ref(), ".git" | "target" | "dist" | "node_modules") {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            walk_repo_for_js(&path, count)?;
        } else if path.is_file()
            && matches!(
                path.extension().and_then(|e| e.to_str()),
                Some("js") | Some("mjs")
            )
        {
            *count += 1;
        }
    }
    Ok(())
}

fn walk_out(
    root: &Path,
    dir: &Path,
    js_count: &mut usize,
    wasm_count: &mut usize,
    total_bytes: &mut u64,
    html_files: &mut Vec<PathBuf>,
    all_rel_paths: &mut Vec<String>,
) -> Result<(), SiteError> {
    let mut entries: Vec<_> = fs::read_dir(dir)?.filter_map(Result::ok).collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        let meta = entry.metadata()?;
        if meta.is_dir() {
            walk_out(
                root,
                &path,
                js_count,
                wasm_count,
                total_bytes,
                html_files,
                all_rel_paths,
            )?;
        } else if meta.is_file() {
            *total_bytes += meta.len();
            if let Ok(rel) = path.strip_prefix(root) {
                all_rel_paths.push(rel.to_string_lossy().replace('\\', "/"));
            }
            match path.extension().and_then(|e| e.to_str()) {
                Some("js") | Some("mjs") => *js_count += 1,
                Some("wasm") => *wasm_count += 1,
                Some("html") => html_files.push(path),
                _ => {}
            }
        }
    }
    Ok(())
}

fn find_inline_event_handler(lower_html: &str) -> Option<String> {
    let bytes = lower_html.as_bytes();
    let mut i = 0usize;
    let mut in_tag = false;
    while i < bytes.len() {
        if bytes[i] == b'<' {
            // Skip HTML comments
            if lower_html[i..].starts_with("<!--")
                && let Some(end) = lower_html[i + 4..].find("-->")
            {
                i += 4 + end + 3;
                continue;
            }
            in_tag = true;
            i += 1;
            continue;
        }
        if bytes[i] == b'>' {
            in_tag = false;
            i += 1;
            continue;
        }
        if in_tag
            && bytes[i].is_ascii_whitespace()
            && i + 3 < bytes.len()
            && bytes[i + 1] == b'o'
            && bytes[i + 2] == b'n'
        {
            let mut j = i + 3;
            while j < bytes.len() && bytes[j].is_ascii_alphabetic() {
                j += 1;
            }
            if j > i + 3 && j < bytes.len() && bytes[j] == b'=' {
                return Some(lower_html[i + 1..=j].to_owned());
            }
        }
        i += 1;
    }
    None
}

fn check_external_assets(rel_out: &str, html: &str) -> Result<(), SiteError> {
    for attr in ["src=\"", "srcset=\""] {
        let mut rest = html;
        while let Some(pos) = rest.find(attr) {
            let after = &rest[pos + attr.len()..];
            let Some(end) = after.find('"') else { break };
            let val = &after[..end];
            let lower = val.to_ascii_lowercase();
            if lower.starts_with("http://") || lower.starts_with("https://") {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel_out}: external asset reference '{val}'."
                )));
            }
            rest = &after[end + 1..];
        }
    }
    Ok(())
}

fn check_img_dimensions(
    rel_out: &str,
    out_dir: &Path,
    html: &str,
    base_path: &str,
) -> Result<(), SiteError> {
    let bp = base_path.trim_end_matches('/');
    let mut rest = html;
    while let Some(pos) = rest.find("<img ") {
        let after = &rest[pos + 5..];
        let Some(gt) = after.find('>') else { break };
        let attrs = &after[..gt];
        let Some(w) = parse_integer_attr(attrs, "width=\"") else {
            return Err(SiteError::InvalidInput(format!(
                "{rel_out}: <img> missing integer width: <img {attrs}>"
            )));
        };
        let Some(h) = parse_integer_attr(attrs, "height=\"") else {
            return Err(SiteError::InvalidInput(format!(
                "{rel_out}: <img> missing integer height: <img {attrs}>"
            )));
        };
        if let Some(src) = parse_str_attr(attrs, "src=\"") {
            let path_part = src.split(['#', '?']).next().unwrap_or(src);
            let stripped = if !bp.is_empty() {
                path_part.strip_prefix(bp).unwrap_or(path_part)
            } else {
                path_part
            };
            let target = out_dir.join(stripped.trim_start_matches('/'));
            if target.is_file()
                && let Some((iw, ih)) = probe_image_dimensions(&target)
            {
                let expected_ratio = iw as f64 / ih as f64;
                let actual_ratio = w as f64 / h as f64;
                if (expected_ratio - actual_ratio).abs() > 0.05 {
                    return Err(SiteError::InvalidInput(format!(
                        "{rel_out}: <img> '{src}' ratio {w}x{h} mismatches intrinsic {iw}x{ih}."
                    )));
                }
            }
        }
        rest = &after[gt + 1..];
    }
    Ok(())
}

fn check_internal_links(
    out_dir: &Path,
    rel_out: &str,
    html: &str,
    base_path: &str,
    broken: &mut usize,
) -> Result<(), SiteError> {
    let bp = base_path.trim_end_matches('/');
    let mut checked: BTreeSet<String> = BTreeSet::new();
    for attr in ["href=\"", "src=\""] {
        let mut rest = html;
        while let Some(pos) = rest.find(attr) {
            let after = &rest[pos + attr.len()..];
            let Some(end) = after.find('"') else { break };
            let raw = &after[..end];
            rest = &after[end + 1..];
            if raw.is_empty()
                || raw.starts_with('#')
                || raw.starts_with("http://")
                || raw.starts_with("https://")
                || raw.starts_with("mailto:")
            {
                continue;
            }
            let path_part = raw.split(['#', '?']).next().unwrap_or(raw);
            if !checked.insert(path_part.to_owned()) {
                continue;
            }
            let stripped = if !bp.is_empty() {
                path_part.strip_prefix(bp).unwrap_or(path_part)
            } else {
                path_part
            };
            let rel = stripped.trim_start_matches('/');
            let exists = if rel.is_empty() {
                out_dir.join("index.html").is_file()
            } else if rel == "build-manifest.json" {
                // Emitted immediately after verify_site completes.
                true
            } else if rel.ends_with('/') {
                out_dir.join(rel).join("index.html").is_file()
            } else {
                out_dir.join(rel).is_file() || out_dir.join(rel).join("index.html").is_file()
            };
            if !exists {
                eprintln!("BROKEN LINK in {rel_out}: '{raw}'");
                *broken += 1;
            }
        }
    }
    Ok(())
}

fn check_unguarded_emails(rel_out: &str, html: &str) -> Result<(), SiteError> {
    let Some(body_idx) = html.find("<body") else {
        return Ok(());
    };
    let mut rest = &html[body_idx..];
    while !rest.is_empty() {
        if let Some(off_start) = rest.find("<!--email_off-->") {
            let before = strip_tags(&rest[..off_start]);
            if before.contains('@') {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel_out}: unguarded '@' found outside <!--email_off-->."
                )));
            }
            let after_start = &rest[off_start + 16..];
            if let Some(off_end) = after_start.find("<!--/email_off-->") {
                rest = &after_start[off_end + 17..];
            } else {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel_out}: unclosed <!--email_off--> marker."
                )));
            }
        } else {
            let tail = strip_tags(rest);
            if tail.contains('@') {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel_out}: unguarded '@' found outside <!--email_off-->."
                )));
            }
            break;
        }
    }
    Ok(())
}

fn strip_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for ch in s.chars() {
        if ch == '<' {
            in_tag = true;
        } else if ch == '>' {
            in_tag = false;
        } else if !in_tag {
            out.push(ch);
        }
    }
    out
}

fn strip_style_and_svg(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while !rest.is_empty() {
        let next_style = rest.find("<style");
        let next_svg = rest.find("<svg");
        let cut = match (next_style, next_svg) {
            (Some(a), Some(b)) => Some((a.min(b), if a <= b { "</style>" } else { "</svg>" })),
            (Some(a), None) => Some((a, "</style>")),
            (None, Some(b)) => Some((b, "</svg>")),
            (None, None) => None,
        };
        if let Some((start, end_tag)) = cut {
            out.push_str(&rest[..start]);
            if let Some(end_pos) = rest[start..].find(end_tag) {
                rest = &rest[start + end_pos + end_tag.len()..];
            } else {
                break;
            }
        } else {
            out.push_str(rest);
            break;
        }
    }
    out
}

fn check_duplicate_keyframes(path: &Path, css: &str) -> Result<(), SiteError> {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut rest = css;
    while let Some(pos) = rest.find("@keyframes ") {
        let after = &rest[pos + 11..];
        let name: String = after
            .trim_start()
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        if !name.is_empty() && !seen.insert(name.clone()) {
            return Err(SiteError::InvalidInput(format!(
                "{}: duplicate @keyframes '{name}'.",
                path.display()
            )));
        }
        rest = after;
    }
    Ok(())
}

fn parse_str_attr<'a>(attrs: &'a str, needle: &str) -> Option<&'a str> {
    let pos = attrs.find(needle)?;
    let rest = &attrs[pos + needle.len()..];
    let end = rest.find('"')?;
    Some(&rest[..end])
}

fn parse_integer_attr(attrs: &str, needle: &str) -> Option<u32> {
    let val = parse_str_attr(attrs, needle)?;
    if !val.is_empty() && val.bytes().all(|b| b.is_ascii_digit()) {
        val.parse::<u32>().ok().filter(|&n| n > 0)
    } else {
        None
    }
}

fn extract_title(html: &str) -> Option<String> {
    let start = html.find("<title>")? + 7;
    let end = html[start..].find("</title>")?;
    Some(html[start..start + end].trim().to_owned())
}

fn contains_word_token(haystack: &str, token: &str) -> bool {
    let bytes = haystack.as_bytes();
    let mut i = 0usize;
    while let Some(pos) = haystack[i..].find(token) {
        let abs = i + pos;
        let prev_ok = abs == 0 || !bytes[abs - 1].is_ascii_alphanumeric();
        let next = abs + token.len();
        let next_ok = next >= bytes.len() || !bytes[next].is_ascii_alphanumeric();
        if prev_ok && next_ok {
            return true;
        }
        i = abs + token.len();
    }
    false
}
