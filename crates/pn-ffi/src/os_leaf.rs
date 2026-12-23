//! Pure-Rust zero-dependency `ADR-0006` OS leaf contract for CJK IME,
//! UTF-16 surrogate validation, `1x`-DPI grid fitting, and editable `AccessKit` throttling.
//!
//! This module contains zero `unsafe` code and mirrors `probes/os-leaf/protocol_spike.c`
//! so live OS backends (macOS AppKit/CoreText, Linux Wayland, Windows TSF) plug into
//! one audited contract inside `pn-ffi`.

/// Minimum vertical stem luminance peak accepted for `1x`-DPI grid-fitted glyphs.
pub const MIN_1X_STEM_PEAK: u8 = 200;

/// Minimum interval in milliseconds between coalesced stream `AccessKit` updates (`<= 15 Hz`).
pub const MIN_STREAM_INTERVAL_MS: u64 = 67;

/// Headless state machine matching Wayland `zwp_text_input_v3` double-buffered commit rules.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WaylandTextInputV3 {
    enabled: bool,
    active_serial: u32,
    buffer_rev: u64,
    preedit: String,
    committed: String,
    pending_preedit: Option<String>,
    pending_commit: Option<String>,
}

impl WaylandTextInputV3 {
    /// Creates an input state machine with an initial serial and enabled flag.
    #[must_use]
    pub const fn new(enabled: bool, active_serial: u32) -> Self {
        Self {
            enabled,
            active_serial,
            buffer_rev: 0,
            preedit: String::new(),
            committed: String::new(),
            pending_preedit: None,
            pending_commit: None,
        }
    }

    /// Returns whether IME input is active (`false` in Vim Normal mode).
    #[must_use]
    pub const fn enabled(&self) -> bool {
        self.enabled
    }

    /// Returns the last accepted Wayland serial.
    #[must_use]
    pub const fn active_serial(&self) -> u32 {
        self.active_serial
    }

    /// Returns the document revision (never incremented during `preedit`).
    #[must_use]
    pub const fn buffer_rev(&self) -> u64 {
        self.buffer_rev
    }

    /// Returns the active uncommitted `preedit` text.
    #[must_use]
    pub fn preedit(&self) -> &str {
        &self.preedit
    }

    /// Returns all committed UTF-8 text.
    #[must_use]
    pub fn committed(&self) -> &str {
        &self.committed
    }

    /// Enables or disables IME composition (clearing active `preedit` when disabled).
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.preedit.clear();
            self.pending_preedit = None;
            self.pending_commit = None;
        }
    }

    /// Stages a pending `preedit_string` event until `done(serial)`.
    pub fn set_preedit(&mut self, text: impl Into<String>) {
        self.pending_preedit = Some(text.into());
    }

    /// Stages a pending `commit_string` event until `done(serial)`.
    pub fn set_commit(&mut self, text: impl Into<String>) {
        self.pending_commit = Some(text.into());
    }

    /// Commits pending double-buffered state on `done(serial)`.
    ///
    /// Returns `false` and clears pending state if the serial is stale or IME is disabled.
    pub fn done(&mut self, serial: u32) -> bool {
        if serial <= self.active_serial {
            self.pending_preedit = None;
            self.pending_commit = None;
            return false;
        }
        self.active_serial = serial;
        if !self.enabled {
            self.preedit.clear();
            self.pending_preedit = None;
            self.pending_commit = None;
            return false;
        }
        if let Some(pending) = self.pending_preedit.take() {
            self.preedit = pending;
        }
        if let Some(commit) = self.pending_commit.take() {
            self.committed.push_str(&commit);
            self.buffer_rev = self.buffer_rev.saturating_add(1);
            self.preedit.clear();
        }
        true
    }
}

/// Integer OS caret rectangle returned for `NSTextInputClient` / `TSF` geometry queries.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OsCaretRect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl OsCaretRect {
    /// Returns the empty zero rectangle (`NSZeroRect`) used on fail-closed rejection.
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            x: 0,
            y: 0,
            w: 0,
            h: 0,
        }
    }
}

/// Converts a UTF-16 code-unit offset inside `text` to a UTF-8 byte offset.
///
/// Fails closed with `None` if `target_utf16` lands inside a surrogate pair or out of bounds.
#[must_use]
pub fn utf16_to_utf8_offset(text: &str, target_utf16: usize) -> Option<usize> {
    let mut u16_pos = 0usize;
    for (byte_idx, ch) in text.char_indices() {
        if u16_pos == target_utf16 {
            return Some(byte_idx);
        }
        let step = ch.len_utf16();
        if target_utf16 > u16_pos && target_utf16 < u16_pos + step {
            return None;
        }
        u16_pos = u16_pos.saturating_add(step);
    }
    if target_utf16 == u16_pos {
        Some(text.len())
    } else {
        None
    }
}

/// Computes `NSTextInputClient::firstRectForCharacterRange` geometry with surrogate guarding.
///
/// Returns [`OsCaretRect::empty`] if either range endpoint splits a surrogate pair or overflows.
#[must_use]
pub fn nstext_first_rect(
    text: &str,
    loc_utf16: usize,
    len_utf16: usize,
    cell_w: i32,
    cell_h: i32,
) -> OsCaretRect {
    if cell_w <= 0 || cell_h <= 0 {
        return OsCaretRect::empty();
    }
    let Some(end_utf16) = loc_utf16.checked_add(len_utf16) else {
        return OsCaretRect::empty();
    };
    let (Some(b0), Some(b1)) = (
        utf16_to_utf8_offset(text, loc_utf16),
        utf16_to_utf8_offset(text, end_utf16),
    ) else {
        return OsCaretRect::empty();
    };
    if b1 < b0 {
        return OsCaretRect::empty();
    }
    let x = i32::try_from(loc_utf16)
        .unwrap_or(i32::MAX)
        .saturating_mul(cell_w);
    let w = if len_utf16 == 0 {
        2
    } else {
        i32::try_from(len_utf16)
            .unwrap_or(i32::MAX)
            .saturating_mul(cell_w)
    };
    OsCaretRect {
        x,
        y: 0,
        w,
        h: cell_h,
    }
}

/// `1x`-DPI integer grid-fitting policy from `ADR-0006`.
pub struct Dpi1xGridHint;

impl Dpi1xGridHint {
    /// Minimum vertical stem luminance peak (`200/255`).
    pub const MIN_STEM_PEAK: u8 = MIN_1X_STEM_PEAK;

    /// Disables subpixel font smoothing at `<= 1.0x` display scale.
    #[must_use]
    pub fn should_smooth_fonts(scale_factor: f32) -> bool {
        scale_factor > 1.0
    }

    /// Snaps a baseline coordinate to the nearest integer pixel at `1x` scale.
    #[must_use]
    pub fn snap_baseline_1x(baseline: f32) -> i32 {
        baseline.round() as i32
    }

    /// Returns `true` when the vertical stem peak satisfies the `ADR-0006` crispness floor.
    #[must_use]
    pub const fn validate_stem_peak(peak: u8) -> bool {
        peak >= MIN_1X_STEM_PEAK
    }
}

/// Editable `AccessKit` update coalescer (`0 ms` direct input, `>= 67 ms` stream updates).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditableA11yThrottle {
    node_id: u64,
    label: String,
    has_stream: bool,
    last_stream_ms: u64,
    commits: u32,
}

impl EditableA11yThrottle {
    /// Creates an editable accessibility throttle for one node.
    #[must_use]
    pub fn new(node_id: u64, label: impl Into<String>) -> Self {
        Self {
            node_id,
            label: label.into(),
            has_stream: false,
            last_stream_ms: 0,
            commits: 0,
        }
    }

    /// Returns total flushed `AccessKit` commits.
    #[must_use]
    pub const fn commits(&self) -> u32 {
        self.commits
    }

    /// Flushes direct user input at `0 ms` when `node_id != 0` and `label` is non-empty.
    pub fn push_interactive_input(&mut self, _now_ms: u64) -> bool {
        if self.node_id == 0 || self.label.is_empty() {
            return false;
        }
        self.commits = self.commits.saturating_add(1);
        true
    }

    /// Coalesces streaming updates so consecutive flushes stay at least `67 ms` apart (`<= 15 Hz`).
    pub fn push_stream_update(&mut self, now_ms: u64) -> bool {
        if self.node_id == 0 || self.label.is_empty() {
            return false;
        }
        if !self.has_stream || now_ms >= self.last_stream_ms.saturating_add(MIN_STREAM_INTERVAL_MS)
        {
            self.has_stream = true;
            self.last_stream_ms = now_ms;
            self.commits = self.commits.saturating_add(1);
            return true;
        }
        false
    }
}
