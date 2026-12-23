//! Hostile-boundary clipboard quarantine (`INV-GUI-02`).

use core::fmt;

/// Maximum text clipboard payload (`1 MiB`).
pub const MAX_CLIPBOARD_TEXT_BYTES: usize = 1_048_576;

/// Maximum binary image clipboard payload (`16 MiB`).
pub const MAX_CLIPBOARD_IMAGE_BYTES: usize = 16 * 1024 * 1024;

/// Untrusted clipboard payload supplied by the host OS.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClipboardPayload {
    PlainText(Vec<u8>),
    Html(Vec<u8>),
    Image { mime: String, bytes: Vec<u8> },
}

/// Sanitized clipboard payload cleared for editor or UI consumption.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SanitizedClipboard {
    Text(String),
    Image { mime: String, bytes: Vec<u8> },
}

/// Fail-closed validation errors returned by [`quarantine_clipboard`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuarantineError {
    /// Payload exceeds the configured byte limit or is empty.
    OversizedPayload { len: usize, max: usize },
    /// Text payload is not valid UTF-8.
    InvalidUtf8,
    /// Text payload holds bracketed-paste delimiters (`ESC[200~` or `ESC[201~`).
    BracketedPasteEscape,
    /// Text payload holds disallowed escape, DEL, or C0 control bytes.
    ControlInjection,
    /// Image MIME type is not on the strict raster allowlist.
    BlockedMime,
    /// Image header magic bytes do not match the declared MIME type.
    MagicBytesMismatch,
}

impl fmt::Display for QuarantineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OversizedPayload { len, max } => {
                write!(f, "clipboard payload length {len} exceeds limit {max}")
            }
            Self::InvalidUtf8 => f.write_str("clipboard payload is not valid UTF-8"),
            Self::BracketedPasteEscape => {
                f.write_str("clipboard payload contains bracketed-paste escape delimiters")
            }
            Self::ControlInjection => {
                f.write_str("clipboard payload contains disallowed control or escape bytes")
            }
            Self::BlockedMime => f.write_str("clipboard image MIME type is blocked"),
            Self::MagicBytesMismatch => {
                f.write_str("clipboard image magic bytes do not match declared MIME type")
            }
        }
    }
}

impl core::error::Error for QuarantineError {}

/// Sanitizes untrusted clipboard text, HTML, or raster image payloads fail-closed.
pub fn quarantine_clipboard(
    payload: ClipboardPayload,
) -> Result<SanitizedClipboard, QuarantineError> {
    match payload {
        ClipboardPayload::PlainText(raw) => {
            Ok(SanitizedClipboard::Text(sanitize_text_bytes(&raw)?))
        }
        ClipboardPayload::Html(raw) => {
            let checked = sanitize_text_bytes(&raw)?;
            let stripped = strip_html_to_text(&checked);
            let decoded = decode_basic_entities(&stripped);
            Ok(SanitizedClipboard::Text(sanitize_text_bytes(
                decoded.as_bytes(),
            )?))
        }
        ClipboardPayload::Image { mime, bytes } => {
            if bytes.is_empty() || bytes.len() > MAX_CLIPBOARD_IMAGE_BYTES {
                return Err(QuarantineError::OversizedPayload {
                    len: bytes.len(),
                    max: MAX_CLIPBOARD_IMAGE_BYTES,
                });
            }
            let normalized = mime.trim().to_ascii_lowercase();
            let valid_magic = match normalized.as_str() {
                "image/png" => bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
                "image/jpeg" => bytes.starts_with(&[0xFF, 0xD8, 0xFF]),
                "image/webp" => {
                    bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP"
                }
                _ => return Err(QuarantineError::BlockedMime),
            };
            if !valid_magic {
                return Err(QuarantineError::MagicBytesMismatch);
            }
            Ok(SanitizedClipboard::Image {
                mime: normalized,
                bytes,
            })
        }
    }
}

fn sanitize_text_bytes(raw: &[u8]) -> Result<String, QuarantineError> {
    if raw.len() > MAX_CLIPBOARD_TEXT_BYTES {
        return Err(QuarantineError::OversizedPayload {
            len: raw.len(),
            max: MAX_CLIPBOARD_TEXT_BYTES,
        });
    }
    let text = core::str::from_utf8(raw).map_err(|_| QuarantineError::InvalidUtf8)?;
    if text.contains("\x1b[200~") || text.contains("\x1b[201~") {
        return Err(QuarantineError::BracketedPasteEscape);
    }
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\x1b' | '\x7f' => return Err(QuarantineError::ControlInjection),
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    let _ = chars.next();
                }
                out.push('\n');
            }
            '\n' | '\t' => out.push(ch),
            c if c.is_control() => return Err(QuarantineError::ControlInjection),
            c => out.push(c),
        }
    }
    Ok(out)
}

fn strip_html_to_text(html: &str) -> String {
    let lower = html.to_ascii_lowercase();
    let bytes = html.as_bytes();
    let lower_bytes = lower.as_bytes();
    let mut out = String::with_capacity(html.len());
    let mut i = 0usize;

    while i < bytes.len() {
        if lower_bytes[i..].starts_with(b"<!--") {
            if let Some(end_off) = lower[i + 4..].find("-->") {
                i += 4 + end_off + 3;
            } else {
                break;
            }
            continue;
        }
        if lower_bytes[i..].starts_with(b"<script") {
            i = skip_block_element(&lower, i, "</script>");
            continue;
        }
        if lower_bytes[i..].starts_with(b"<style") {
            i = skip_block_element(&lower, i, "</style>");
            continue;
        }
        if bytes[i] == b'<' {
            if let Some(end_off) = html[i + 1..].find('>') {
                i += 1 + end_off + 1;
            } else {
                break;
            }
            continue;
        }
        if let Some(ch) = html[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

fn skip_block_element(lower: &str, start: usize, close_tag: &str) -> usize {
    if let Some(end_off) = lower[start..].find(close_tag) {
        start + end_off + close_tag.len()
    } else {
        lower.len()
    }
}

fn decode_basic_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut i = 0usize;
    while i < text.len() {
        let rest = &text[i..];
        if let Some(tail) = rest.strip_prefix("&amp;") {
            out.push('&');
            i = text.len() - tail.len();
        } else if let Some(tail) = rest.strip_prefix("&lt;") {
            out.push('<');
            i = text.len() - tail.len();
        } else if let Some(tail) = rest.strip_prefix("&gt;") {
            out.push('>');
            i = text.len() - tail.len();
        } else if let Some(tail) = rest.strip_prefix("&quot;") {
            out.push('"');
            i = text.len() - tail.len();
        } else if let Some(tail) = rest.strip_prefix("&#39;") {
            out.push('\'');
            i = text.len() - tail.len();
        } else if let Some(ch) = rest.chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}
