use crate::core::error::SiteError;
use crate::core::markdown::html_escape;
use crate::core::url::UrlResolver;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

pub const CLOUDFLARE_HEADERS: &str = "\
/*
  Content-Security-Policy: default-src 'none'; script-src 'none'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'
  X-Frame-Options: DENY
  X-Content-Type-Options: nosniff
  Referrer-Policy: strict-origin-when-cross-origin
  Cross-Origin-Opener-Policy: same-origin
  Strict-Transport-Security: max-age=31536000
  Permissions-Policy: camera=(), microphone=(), geolocation=()

/assets/*
  Cache-Control: public, max-age=300, must-revalidate

/build-manifest.json
  Cache-Control: no-cache, must-revalidate
";

pub const CLOUDFLARE_REDIRECTS: &str = "\
/design/* /docs/design/:splat 301
/specs/* /docs/specs/:splat 301
/adr/* /docs/adr/:splat 301
/gates/ /proofs/ 301
/gates /proofs/ 301
/benchmarks/ /proofs/ 301
/benchmarks /proofs/ 301
";

pub fn build_sitemap_xml(urls: &[String]) -> String {
    let mut sorted = urls.to_vec();
    sorted.sort();
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for u in &sorted {
        out.push_str(&format!("  <url><loc>{}</loc></url>\n", html_escape(u)));
    }
    out.push_str("</urlset>\n");
    out
}

pub fn build_robots_txt(resolver: &UrlResolver) -> String {
    format!(
        "User-agent: *\nAllow: /\nSitemap: {}\n",
        resolver.canonical("/sitemap.xml")
    )
}

pub fn xml_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn json_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn rfc2822_date(iso: &str) -> Option<String> {
    let mut parts = iso.trim().split('-');
    let year: i32 = parts.next()?.parse().ok()?;
    let month: usize = parts.next()?.parse().ok()?;
    let day: i32 = parts.next()?.parse().ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    const OFFSETS: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if month < 3 { year - 1 } else { year };
    let dow = (y + y / 4 - y / 100 + y / 400 + OFFSETS[month - 1] + day).rem_euclid(7) as usize;
    Some(format!(
        "{}, {:02} {} {:04} 00:00:00 +0000",
        DAYS[dow],
        day,
        MONTHS[month - 1],
        year
    ))
}

pub fn build_changelog_rss(
    title: &str,
    description: &str,
    changelog_md: &str,
    changelog_url: &str,
    resolver: &UrlResolver,
    version: &str,
    guid_prefix: &str,
) -> String {
    let mut sections: Vec<(String, Option<String>, String)> = Vec::new();
    let mut cur_title: Option<String> = None;
    let mut cur_date: Option<String> = None;
    let mut cur_body = String::new();
    for line in changelog_md.lines() {
        if let Some(heading) = line.strip_prefix("## [") {
            if let Some(t) = cur_title.take() {
                sections.push((t, cur_date.take(), std::mem::take(&mut cur_body)));
            }
            let item_title = format!("[{heading}");
            let date = heading
                .split_once("] - ")
                .map(|(_, d)| d.trim().to_owned())
                .filter(|d| d.len() == 10);
            cur_title = Some(item_title);
            cur_date = date;
        } else if cur_title.is_some() {
            cur_body.push_str(line);
            cur_body.push('\n');
        }
    }
    if let Some(t) = cur_title {
        sections.push((t, cur_date, cur_body));
    }

    let site_url = resolver.canonical("/");
    let mut xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<rss version=\"2.0\">\n\
  <channel>\n\
    <title>{} (v{})</title>\n\
    <link>{}</link>\n\
    <description>{}</description>\n",
        xml_escape(title),
        xml_escape(version),
        xml_escape(&site_url),
        xml_escape(description),
    );
    for (idx, (item_title, date_opt, body)) in sections.iter().enumerate() {
        let trimmed = body.trim();
        let desc: String = if trimmed.chars().count() > 1200 {
            let prefix: String = trimmed.chars().take(1197).collect();
            format!("{prefix}...")
        } else {
            trimmed.to_owned()
        };
        let guid = format!("{guid_prefix}-{idx}-{}", item_title.replace(' ', "-"));
        xml.push_str("    <item>\n");
        xml.push_str(&format!(
            "      <title>{}</title>\n",
            xml_escape(item_title)
        ));
        xml.push_str(&format!(
            "      <link>{}</link>\n",
            xml_escape(changelog_url)
        ));
        xml.push_str(&format!(
            "      <guid isPermaLink=\"false\">{}</guid>\n",
            xml_escape(&guid)
        ));
        if let Some(d) = date_opt.as_deref().and_then(rfc2822_date) {
            xml.push_str(&format!("      <pubDate>{d}</pubDate>\n"));
        }
        xml.push_str(&format!(
            "      <description>{}</description>\n",
            xml_escape(&desc)
        ));
        xml.push_str("    </item>\n");
    }
    xml.push_str("  </channel>\n</rss>\n");
    xml
}

#[derive(Debug, Clone)]
pub enum ManifestVal {
    Str(String),
    Int(u64),
    Bool(bool),
    Float(f64),
    RawJson(String),
}

#[derive(Debug, Clone)]
pub struct BuildManifest {
    pub git_sha: String,
    pub version: String,
    pub origin: String,
    pub base_path: String,
    pub route_count: usize,
    pub js_file_count: usize,
    pub wasm_file_count: usize,
    pub max_page_gzip_bytes: usize,
    pub total_bytes: u64,
    pub broken_link_count: usize,
    pub extras: BTreeMap<String, ManifestVal>,
}

impl BuildManifest {
    pub fn to_json_string(&self) -> String {
        let mut out = String::from("{\n");
        let push_kv = |buf: &mut String, key: &str, val: &str, comma: bool| {
            buf.push_str("  \"");
            buf.push_str(&json_escape(key));
            buf.push_str("\": ");
            buf.push_str(val);
            if comma {
                buf.push(',');
            }
            buf.push('\n');
        };
        push_kv(&mut out, "schema_version", "1", true);
        push_kv(
            &mut out,
            "git_sha",
            &format!("\"{}\"", json_escape(&self.git_sha)),
            true,
        );
        push_kv(
            &mut out,
            "version",
            &format!("\"{}\"", json_escape(&self.version)),
            true,
        );
        push_kv(
            &mut out,
            "origin",
            &format!("\"{}\"", json_escape(&self.origin)),
            true,
        );
        push_kv(
            &mut out,
            "base_path",
            &format!("\"{}\"", json_escape(&self.base_path)),
            true,
        );
        push_kv(&mut out, "route_count", &self.route_count.to_string(), true);
        push_kv(
            &mut out,
            "js_file_count",
            &self.js_file_count.to_string(),
            true,
        );
        push_kv(
            &mut out,
            "wasm_file_count",
            &self.wasm_file_count.to_string(),
            true,
        );
        push_kv(
            &mut out,
            "max_page_gzip_bytes",
            &self.max_page_gzip_bytes.to_string(),
            true,
        );
        push_kv(&mut out, "total_bytes", &self.total_bytes.to_string(), true);
        push_kv(
            &mut out,
            "broken_link_count",
            &self.broken_link_count.to_string(),
            !self.extras.is_empty(),
        );
        for (idx, (k, v)) in self.extras.iter().enumerate() {
            let formatted = match v {
                ManifestVal::Str(s) => format!("\"{}\"", json_escape(s)),
                ManifestVal::Int(n) => n.to_string(),
                ManifestVal::Bool(b) => b.to_string(),
                ManifestVal::Float(f) => format!("{f:.4}"),
                ManifestVal::RawJson(raw) => raw.clone(),
            };
            let more = idx + 1 < self.extras.len();
            push_kv(&mut out, k, &formatted, more);
        }
        out.push_str("}\n");
        out
    }

    pub fn write_to(&self, out_dir: &Path) -> Result<(), SiteError> {
        fs::write(out_dir.join("build-manifest.json"), self.to_json_string())?;
        Ok(())
    }
}

pub fn resolve_git_sha(repo_root: &Path) -> String {
    if let Ok(sha) = std::env::var("PG_GIT_SHA")
        && !sha.trim().is_empty()
    {
        return sha.trim().to_owned();
    }
    if let Ok(sha) = std::env::var("GITHUB_SHA")
        && !sha.trim().is_empty()
    {
        return sha.trim().to_owned();
    }
    if let Ok(output) = std::process::Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(repo_root)
        .output()
        && output.status.success()
        && let Ok(text) = String::from_utf8(output.stdout)
    {
        let trimmed = text.trim();
        if !trimmed.is_empty() {
            return trimmed.to_owned();
        }
    }
    "unknown".to_owned()
}
