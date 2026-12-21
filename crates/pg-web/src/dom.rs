//! Headless DOM IME textarea overlay, ARIA live region, and virtualized `Cmd+F` search bridge.

use pg_layout::{ByteOffset, Utf16UnitOffset, byte_to_utf16_offset};

/// Screen-space geometry for the synchronized hidden IME textarea overlay.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CaretOverlayRect {
    pub x_px: i32,
    pub y_px: i32,
    pub height_px: u32,
}

/// Synchronized state of the hidden DOM textarea used for IME placement and paste.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImeTextareaState {
    pub focused: bool,
    pub preedit_active: bool,
    pub caret: CaretOverlayRect,
    pub selection_utf16_start: Utf16UnitOffset,
    pub selection_utf16_end: Utf16UnitOffset,
}

/// Match location returned by [`virtualized_find`] over the text model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SearchMatch {
    pub line_idx: usize,
    pub byte_start: ByteOffset,
    pub byte_end: ByteOffset,
    pub utf16_start: Utf16UnitOffset,
    pub utf16_end: Utf16UnitOffset,
}

/// Counter-keyed ARIA live announcement so repeated identical text still notifies readers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AriaLiveAnnouncement {
    pub seq: u64,
    pub text: String,
}

/// Headless semantic DOM bridge decoupled from browser APIs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebDomBridge {
    ime: ImeTextareaState,
    aria_seq: u64,
    last_announcement: Option<AriaLiveAnnouncement>,
}

impl Default for WebDomBridge {
    fn default() -> Self {
        Self::new()
    }
}

impl WebDomBridge {
    /// Creates a new DOM bridge with unfocused IME state and sequence `0`.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            ime: ImeTextareaState {
                focused: false,
                preedit_active: false,
                caret: CaretOverlayRect {
                    x_px: 0,
                    y_px: 0,
                    height_px: 0,
                },
                selection_utf16_start: Utf16UnitOffset(0),
                selection_utf16_end: Utf16UnitOffset(0),
            },
            aria_seq: 0,
            last_announcement: None,
        }
    }

    /// Returns the current hidden textarea IME state.
    #[must_use]
    pub const fn ime_state(&self) -> ImeTextareaState {
        self.ime
    }

    /// Returns the last emitted ARIA live announcement, if any.
    #[must_use]
    pub fn last_announcement(&self) -> Option<&AriaLiveAnnouncement> {
        self.last_announcement.as_ref()
    }

    /// Returns the monotonic ARIA announcement counter.
    #[must_use]
    pub const fn aria_seq(&self) -> u64 {
        self.aria_seq
    }

    /// Synchronizes hidden textarea caret geometry and UTF-16 selection bounds from byte offsets.
    ///
    /// Returns `None` if `start` or `end` is out of bounds or splits a UTF-8 character boundary.
    pub fn sync_caret_selection(
        &mut self,
        line: &str,
        start: ByteOffset,
        end: ByteOffset,
        caret: CaretOverlayRect,
    ) -> Option<ImeTextareaState> {
        let u_start = byte_to_utf16_offset(line, start)?;
        let u_end = byte_to_utf16_offset(line, end)?;
        let (lo, hi) = if u_start.0 <= u_end.0 {
            (u_start, u_end)
        } else {
            (u_end, u_start)
        };
        self.ime.caret = caret;
        self.ime.selection_utf16_start = lo;
        self.ime.selection_utf16_end = hi;
        Some(self.ime)
    }

    /// Updates IME preedit composition state.
    pub fn set_preedit(&mut self, active: bool) {
        self.ime.preedit_active = active;
    }

    /// Updates focus ownership of the hidden IME textarea.
    pub fn set_focus(&mut self, focused: bool) {
        self.ime.focused = focused;
    }

    /// Emits a counter-keyed ARIA live announcement.
    pub fn announce_live(&mut self, text: impl Into<String>) -> AriaLiveAnnouncement {
        self.aria_seq = self.aria_seq.saturating_add(1);
        let entry = AriaLiveAnnouncement {
            seq: self.aria_seq,
            text: text.into(),
        };
        self.last_announcement = Some(entry.clone());
        entry
    }
}

/// Searches the text model directly (`Cmd+F`), returning bounded UTF-8 and UTF-16 match spans.
///
/// Returns an empty vector if `query` is empty or `max_matches == 0`.
#[must_use]
pub fn virtualized_find(lines: &[&str], query: &str, max_matches: usize) -> Vec<SearchMatch> {
    if query.is_empty() || max_matches == 0 {
        return Vec::new();
    }
    let mut matches = Vec::new();
    for (line_idx, line) in lines.iter().enumerate() {
        let mut cursor = 0usize;
        while cursor <= line.len() {
            let Some(rel) = line[cursor..].find(query) else {
                break;
            };
            let byte_start_raw = cursor + rel;
            let byte_end_raw = byte_start_raw + query.len();
            if let (Some(utf16_start), Some(utf16_end)) = (
                byte_to_utf16_offset(line, ByteOffset(byte_start_raw)),
                byte_to_utf16_offset(line, ByteOffset(byte_end_raw)),
            ) {
                matches.push(SearchMatch {
                    line_idx,
                    byte_start: ByteOffset(byte_start_raw),
                    byte_end: ByteOffset(byte_end_raw),
                    utf16_start,
                    utf16_end,
                });
                if matches.len() >= max_matches {
                    return matches;
                }
            }
            cursor = byte_end_raw;
        }
    }
    matches
}
