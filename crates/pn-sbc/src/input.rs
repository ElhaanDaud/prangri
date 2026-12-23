//! Hostile-boundary input sanitizer, ANSI key decoder, and strongly connected `FocusRing`.

use core::fmt;

use crate::scene::{PaneId, SbcScene};

/// Maximum byte length accepted for one paste or key-stream payload (`64 KiB`).
pub const MAX_INPUT_BYTES: usize = 65_536;

/// Canonical pane traversal order inside the `W2` four-pane layout.
const CANONICAL_PANES: [PaneId; 4] = [PaneId::Rail, PaneId::Editor, PaneId::Diff, PaneId::Terminal];

/// Normalized keyboard event decoded from raw terminal or host bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyEvent {
    Char(char),
    Enter,
    Backspace,
    Tab,
    BackTab,
    Escape,
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
    PageUp,
    PageDown,
    Ctrl(u8),
}

/// Fail-closed validation errors returned by [`sanitize_paste_bytes`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputError {
    /// Payload exceeds [`MAX_INPUT_BYTES`].
    OversizedPayload { len: usize, max: usize },
    /// Payload is not valid UTF-8.
    InvalidUtf8,
    /// Payload holds bracketed-paste escape delimiters (`ESC[200~` or `ESC[201~`).
    BracketedPasteEscape,
    /// Payload holds disallowed escape, DEL, or C0 control bytes.
    ControlInjection,
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OversizedPayload { len, max } => {
                write!(f, "input payload length {len} exceeds maximum {max} bytes")
            }
            Self::InvalidUtf8 => f.write_str("input payload is not valid UTF-8"),
            Self::BracketedPasteEscape => {
                f.write_str("input payload contains bracketed-paste escape delimiters")
            }
            Self::ControlInjection => {
                f.write_str("input payload contains disallowed control or escape bytes")
            }
        }
    }
}

impl core::error::Error for InputError {}

/// Validates untrusted paste bytes fail-closed and normalizes CRLF and CR line endings to LF.
pub fn sanitize_paste_bytes(raw: &[u8]) -> Result<String, InputError> {
    if raw.len() > MAX_INPUT_BYTES {
        return Err(InputError::OversizedPayload {
            len: raw.len(),
            max: MAX_INPUT_BYTES,
        });
    }
    let text = core::str::from_utf8(raw).map_err(|_| InputError::InvalidUtf8)?;
    if text.contains("\x1b[200~") || text.contains("\x1b[201~") {
        return Err(InputError::BracketedPasteEscape);
    }

    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\x1b' | '\x7f' => return Err(InputError::ControlInjection),
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    let _ = chars.next();
                }
                out.push('\n');
            }
            '\n' | '\t' => out.push(ch),
            c if c.is_control() => return Err(InputError::ControlInjection),
            c => out.push(c),
        }
    }
    Ok(out)
}

/// Decodes up to [`MAX_INPUT_BYTES`] of raw ANSI input bytes into [`KeyEvent`] values.
///
/// Unknown or truncated escape sequences are skipped fail-closed without panicking.
#[must_use]
pub fn decode_ansi_keys(bytes: &[u8]) -> Vec<KeyEvent> {
    let limit = bytes.len().min(MAX_INPUT_BYTES);
    let input = &bytes[..limit];
    let mut events = Vec::new();
    let mut i = 0usize;

    while i < input.len() {
        let b = input[i];
        if b == 0x1b {
            if i + 1 >= input.len() {
                events.push(KeyEvent::Escape);
                break;
            }
            match input[i + 1] {
                b'[' => {
                    let (ev, next_idx) = decode_csi(input, i + 2);
                    if let Some(key) = ev {
                        events.push(key);
                    }
                    i = next_idx;
                }
                b'O' => {
                    // Skip SS3 sequence byte if present.
                    i = (i + 3).min(input.len());
                }
                _ => {
                    events.push(KeyEvent::Escape);
                    i += 1;
                }
            }
            continue;
        }

        match b {
            b'\r' | b'\n' => {
                if b == b'\r' && i + 1 < input.len() && input[i + 1] == b'\n' {
                    i += 2;
                } else {
                    i += 1;
                }
                events.push(KeyEvent::Enter);
            }
            b'\t' => {
                events.push(KeyEvent::Tab);
                i += 1;
            }
            0x7f | 0x08 => {
                events.push(KeyEvent::Backspace);
                i += 1;
            }
            0x01..=0x1a => {
                events.push(KeyEvent::Ctrl(b'a' + (b - 1)));
                i += 1;
            }
            0x00 | 0x1c..=0x1f => {
                i += 1;
            }
            _ => {
                let tail = &input[i..];
                if let Some(ch) = decode_one_utf8_char(tail) {
                    if !ch.is_control() {
                        events.push(KeyEvent::Char(ch));
                    }
                    i += ch.len_utf8();
                } else {
                    i += 1;
                }
            }
        }
    }

    events
}

fn decode_csi(input: &[u8], start: usize) -> (Option<KeyEvent>, usize) {
    if start >= input.len() {
        return (None, input.len());
    }
    let mut end = start;
    while end < input.len() && !(0x40..=0x7e).contains(&input[end]) {
        end += 1;
    }
    if end >= input.len() {
        return (None, input.len());
    }
    let params = &input[start..end];
    let final_byte = input[end];
    let event = match (params, final_byte) {
        (b"", b'A') => Some(KeyEvent::Up),
        (b"", b'B') => Some(KeyEvent::Down),
        (b"", b'C') => Some(KeyEvent::Right),
        (b"", b'D') => Some(KeyEvent::Left),
        (b"", b'H') => Some(KeyEvent::Home),
        (b"", b'F') => Some(KeyEvent::End),
        (b"", b'Z') => Some(KeyEvent::BackTab),
        (b"5", b'~') => Some(KeyEvent::PageUp),
        (b"6", b'~') => Some(KeyEvent::PageDown),
        _ => None,
    };
    (event, end + 1)
}

fn decode_one_utf8_char(bytes: &[u8]) -> Option<char> {
    let max_len = bytes.len().min(4);
    for len in 1..=max_len {
        if let Ok(s) = core::str::from_utf8(&bytes[..len]) {
            return s.chars().next();
        }
    }
    None
}

/// Cyclic keyboard focus ring over active panes in an [`SbcScene`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FocusRing {
    panes: Vec<PaneId>,
    index: usize,
}

impl FocusRing {
    /// Builds a focus ring from the visible panes of `scene` in canonical order.
    #[must_use]
    pub fn from_scene(scene: &SbcScene) -> Self {
        let mut panes = Vec::with_capacity(CANONICAL_PANES.len());
        for id in CANONICAL_PANES {
            if scene.pane(id).is_some() {
                panes.push(id);
            }
        }
        Self { panes, index: 0 }
    }

    /// Returns the currently focused pane, if any pane is visible.
    #[must_use]
    pub fn active(&self) -> Option<PaneId> {
        self.panes.get(self.index).copied()
    }

    /// Borrows the ordered slice of focusable panes.
    #[must_use]
    pub fn panes(&self) -> &[PaneId] {
        &self.panes
    }

    /// Advances focus forward by one pane with wrap-around.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<PaneId> {
        if self.panes.is_empty() {
            return None;
        }
        self.index = (self.index + 1) % self.panes.len();
        self.active()
    }

    /// Moves focus backward by one pane with wrap-around.
    pub fn prev(&mut self) -> Option<PaneId> {
        if self.panes.is_empty() {
            return None;
        }
        if self.index == 0 {
            self.index = self.panes.len() - 1;
        } else {
            self.index -= 1;
        }
        self.active()
    }

    /// Moves focus directly to `id` if it is present in the ring.
    pub fn focus(&mut self, id: PaneId) -> bool {
        if let Some(pos) = self.panes.iter().position(|&p| p == id) {
            self.index = pos;
            true
        } else {
            false
        }
    }

    /// Verifies that the ring is empty or every active pane is reachable in `<= len` steps
    /// via both forward (`next`) and backward (`prev`) traversal, with zero traps.
    #[must_use]
    pub fn verify_strongly_connected(&self) -> bool {
        let n = self.panes.len();
        if n == 0 {
            return true;
        }
        for &start in &self.panes {
            let mut probe = self.clone();
            if !probe.focus(start) {
                return false;
            }
            let mut fwd = vec![false; n];
            for _ in 0..n {
                if let Some(cur) = probe.next()
                    && let Some(pos) = self.panes.iter().position(|&p| p == cur)
                {
                    fwd[pos] = true;
                }
            }
            if !fwd.into_iter().all(|v| v) {
                return false;
            }

            if !probe.focus(start) {
                return false;
            }
            let mut rev = vec![false; n];
            for _ in 0..n {
                if let Some(cur) = probe.prev()
                    && let Some(pos) = self.panes.iter().position(|&p| p == cur)
                {
                    rev[pos] = true;
                }
            }
            if !rev.into_iter().all(|v| v) {
                return false;
            }
        }
        true
    }
}
