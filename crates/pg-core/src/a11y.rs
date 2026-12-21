//! `A11yNodeSpec` validation and `AccessKit` update coalescer (`VER-SURF-06`).

/// Minimum interval between coalesced stream updates (`67 ms`, `~14.9 Hz`).
pub const MIN_STREAM_INTERVAL_MS: u64 = 67;

/// Semantic accessibility roles shared across Sharbh visual surfaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum A11yRole {
    Window,
    Pane,
    TextInput,
    Terminal,
    Button,
    SafetyBanner,
    ModalDialog,
    Tile,
}

/// Compile-time contract requiring an ID, role, and non-empty label on accessible widgets.
pub trait A11yNodeSpec {
    fn a11y_id(&self) -> u64;
    fn a11y_role(&self) -> A11yRole;
    fn a11y_label(&self) -> &str;
}

/// Verifies that an [`A11yNodeSpec`] carries a non-zero ID and non-blank label.
#[must_use]
pub fn validate_node_spec<T: A11yNodeSpec>(node: &T) -> bool {
    node.a11y_id() != 0 && !node.a11y_label().trim().is_empty()
}

/// Accessibility tree commit emitted by [`A11yCoalescer`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct A11yCommit {
    pub node_id: u64,
    pub role: A11yRole,
    pub label: String,
    pub text: String,
    pub timestamp_ms: u64,
    pub immediate: bool,
}

/// Coalesces high-frequency stream updates to `<= 15 Hz` while flushing user input at `0 ms`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct A11yCoalescer {
    last_stream_flush_ms: Option<u64>,
    pending_stream: Option<A11yCommit>,
}

impl A11yCoalescer {
    /// Creates an empty accessibility coalescer.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            last_stream_flush_ms: None,
            pending_stream: None,
        }
    }

    /// Emits a user-input update immediately (`0 ms` delay) per `VER-SURF-06`.
    pub fn push_input_update(
        &mut self,
        node_id: u64,
        role: A11yRole,
        label: String,
        text: String,
        now_ms: u64,
    ) -> A11yCommit {
        A11yCommit {
            node_id,
            role,
            label,
            text,
            timestamp_ms: now_ms,
            immediate: true,
        }
    }

    /// Throttles high-frequency stream output to at most one commit per [`MIN_STREAM_INTERVAL_MS`].
    pub fn push_stream_update(
        &mut self,
        node_id: u64,
        role: A11yRole,
        label: String,
        text: String,
        now_ms: u64,
    ) -> Option<A11yCommit> {
        let candidate = A11yCommit {
            node_id,
            role,
            label,
            text,
            timestamp_ms: now_ms,
            immediate: false,
        };
        let due = match self.last_stream_flush_ms {
            None => true,
            Some(last) => now_ms >= last.saturating_add(MIN_STREAM_INTERVAL_MS),
        };
        if due {
            self.last_stream_flush_ms = Some(now_ms);
            self.pending_stream = None;
            Some(candidate)
        } else {
            self.pending_stream = Some(candidate);
            None
        }
    }

    /// Flushes a retained pending stream commit once [`MIN_STREAM_INTERVAL_MS`] elapses.
    pub fn poll_stream(&mut self, now_ms: u64) -> Option<A11yCommit> {
        let last = self.last_stream_flush_ms?;
        if now_ms < last.saturating_add(MIN_STREAM_INTERVAL_MS) {
            return None;
        }
        let mut commit = self.pending_stream.take()?;
        commit.timestamp_ms = now_ms;
        self.last_stream_flush_ms = Some(now_ms);
        Some(commit)
    }

    /// Checks `BufferRev` compare-and-swap equality for editable `AccessKit` actions.
    #[must_use]
    pub const fn check_buffer_rev(expected_rev: u64, current_rev: u64) -> bool {
        expected_rev == current_rev
    }
}
