//! Bounded non-reentrant `UiIntent` queue (`G11`).

use core::fmt;
use std::collections::VecDeque;

use pg_sbc::{BlitError, PaneId, RiskTier, WorkspaceKind};

/// Maximum queued intents retained before fail-closed backpressure.
pub const MAX_INTENT_QUEUE: usize = 256;

/// Errors returned by `pg-seam` queue, arena, and host operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeamError {
    /// Intent queue already holds [`MAX_INTENT_QUEUE`] entries.
    QueueFull,
    /// Re-entrant call into [`IntentQueue::drain_with`] was rejected.
    ReentrantDrain,
    /// `FrameArena` lacks sufficient bytes for the allocation.
    OutOfMemory,
    /// `AtlasSlab` requires a non-zero capacity.
    AtlasCapacityZero,
    /// Lower-level framebuffer or scene blitter failure.
    Blit(BlitError),
}

impl From<BlitError> for SeamError {
    fn from(err: BlitError) -> Self {
        Self::Blit(err)
    }
}

impl fmt::Display for SeamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueueFull => f.write_str("UiIntent queue is full"),
            Self::ReentrantDrain => f.write_str("re-entrant UiIntent queue drain rejected"),
            Self::OutOfMemory => f.write_str("frame arena out of memory"),
            Self::AtlasCapacityZero => f.write_str("atlas slab capacity must be non-zero"),
            Self::Blit(err) => err.fmt(f),
        }
    }
}

impl core::error::Error for SeamError {}

/// Headless semantic user-interface commands routed across `StranglerSeam`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiIntent {
    FocusPane(PaneId),
    InsertChar {
        pane: PaneId,
        col: u32,
        row: u32,
        ch: char,
    },
    ScrollUp {
        pane: PaneId,
        lines: u32,
    },
    MorphWorkspace(WorkspaceKind),
    SetSafetyTier {
        tier: RiskTier,
        cvd_safe: bool,
    },
    InvalidatePane(PaneId),
}

/// Bounded FIFO intent queue that rejects re-entrant drain calls fail-closed.
#[derive(Clone, Debug)]
pub struct IntentQueue {
    items: VecDeque<UiIntent>,
    draining: bool,
}

impl Default for IntentQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl IntentQueue {
    /// Creates an empty non-reentrant intent queue.
    #[must_use]
    pub fn new() -> Self {
        Self {
            items: VecDeque::new(),
            draining: false,
        }
    }

    /// Returns the number of queued intents.
    #[must_use]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Reports whether the queue holds zero intents.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Reports whether a batch drain is currently executing.
    #[must_use]
    pub const fn is_draining(&self) -> bool {
        self.draining
    }

    /// Enqueues one [`UiIntent`], failing closed at [`MAX_INTENT_QUEUE`].
    pub fn push(&mut self, intent: UiIntent) -> Result<(), SeamError> {
        if self.items.len() >= MAX_INTENT_QUEUE {
            return Err(SeamError::QueueFull);
        }
        self.items.push_back(intent);
        Ok(())
    }

    /// Drains the current batch iteratively while rejecting re-entrant calls.
    pub fn drain_with<F>(&mut self, mut f: F) -> Result<usize, SeamError>
    where
        F: FnMut(UiIntent) -> Result<(), SeamError>,
    {
        if self.draining {
            return Err(SeamError::ReentrantDrain);
        }
        self.draining = true;
        let batch_len = self.items.len();
        let mut applied = 0usize;
        let mut first_err = None;

        while applied < batch_len {
            let Some(intent) = self.items.pop_front() else {
                break;
            };
            if let Err(err) = f(intent) {
                first_err = Some(err);
                break;
            }
            applied += 1;
        }

        self.draining = false;
        match first_err {
            Some(err) => Err(err),
            None => Ok(applied),
        }
    }
}
