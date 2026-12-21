//! Bounded retained-mode arenas: `FrameArena`, `PaneEpochArena`, and LRU `AtlasSlab`.

use pg_sbc::{GLYPH_HEIGHT, PaneId, WorkspaceKind, glyph_8x16};

use crate::intent::SeamError;

/// Per-frame scratch arena reset to cursor `0` at the end of every frame.
#[derive(Clone, Debug)]
pub struct FrameArena {
    buf: Vec<u8>,
    cursor: usize,
}

impl FrameArena {
    /// Allocates a fixed-capacity per-frame scratch buffer.
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        Self {
            buf: vec![0u8; capacity],
            cursor: 0,
        }
    }

    /// Returns the total byte capacity.
    #[must_use]
    pub fn capacity(&self) -> usize {
        self.buf.len()
    }

    /// Returns bytes consumed since creation or the last reset.
    #[must_use]
    pub const fn used(&self) -> usize {
        self.cursor
    }

    /// Resets the allocation cursor to `0`.
    pub const fn reset(&mut self) {
        self.cursor = 0;
    }

    /// Copies `data` into the arena scratch buffer, failing closed when full.
    pub fn alloc_bytes(&mut self, data: &[u8]) -> Result<&[u8], SeamError> {
        let end = self
            .cursor
            .checked_add(data.len())
            .ok_or(SeamError::OutOfMemory)?;
        if end > self.buf.len() {
            return Err(SeamError::OutOfMemory);
        }
        let start = self.cursor;
        self.buf[start..end].copy_from_slice(data);
        self.cursor = end;
        Ok(&self.buf[start..end])
    }
}

/// Epoch-stamped observer handle bound to one pane inside [`PaneEpochArena`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObserverHandle {
    pub id: u64,
    pub pane: PaneId,
    pub epoch: u64,
}

/// Swap-reclaimed observer arena preventing leaks across pane invalidations and morphs (`VER-SURF-26`).
#[derive(Clone, Debug)]
pub struct PaneEpochArena {
    pane_epochs: [u64; 4],
    workspace: WorkspaceKind,
    next_id: u64,
    observers: Vec<ObserverHandle>,
    total_reclaimed: u64,
}

impl PaneEpochArena {
    /// Creates a new epoch arena with all pane epochs starting at `1`.
    #[must_use]
    pub fn new(workspace: WorkspaceKind) -> Self {
        Self {
            pane_epochs: [1u64; 4],
            workspace,
            next_id: 1,
            observers: Vec::new(),
            total_reclaimed: 0,
        }
    }

    /// Returns the active workspace mode.
    #[must_use]
    pub const fn workspace(&self) -> WorkspaceKind {
        self.workspace
    }

    /// Returns the current epoch counter for `pane`.
    #[must_use]
    pub const fn pane_epoch(&self, pane: PaneId) -> u64 {
        self.pane_epochs[pane as usize]
    }

    /// Returns the count of currently live observers.
    #[must_use]
    pub fn active_observer_count(&self) -> usize {
        self.observers.len()
    }

    /// Returns cumulative observers swap-reclaimed since creation.
    #[must_use]
    pub const fn total_reclaimed(&self) -> u64 {
        self.total_reclaimed
    }

    /// Registers a new observer stamped with `pane`'s current epoch.
    pub fn register_observer(&mut self, pane: PaneId) -> ObserverHandle {
        let handle = ObserverHandle {
            id: self.next_id,
            pane,
            epoch: self.pane_epochs[pane as usize],
        };
        self.next_id = self.next_id.saturating_add(1);
        self.observers.push(handle);
        handle
    }

    /// Reports whether `handle` matches the current pane epoch and remains registered.
    #[must_use]
    pub fn is_live(&self, handle: ObserverHandle) -> bool {
        handle.epoch == self.pane_epochs[handle.pane as usize] && self.observers.contains(&handle)
    }

    /// Advances `pane`'s epoch and swap-reclaims all observers bound to `pane`.
    pub fn invalidate_pane(&mut self, pane: PaneId) -> usize {
        let idx = pane as usize;
        self.pane_epochs[idx] = self.pane_epochs[idx].saturating_add(1);
        let before = self.observers.len();
        self.observers.retain(|obs| obs.pane != pane);
        let reclaimed = before.saturating_sub(self.observers.len());
        self.total_reclaimed = self.total_reclaimed.saturating_add(reclaimed as u64);
        reclaimed
    }

    /// Transitions workspace mode and swap-reclaims all observers cleanly with zero leaks.
    pub fn morph_workspace(&mut self, next: WorkspaceKind) -> usize {
        self.workspace = next;
        let mut reclaimed = 0usize;
        for pane in [PaneId::Rail, PaneId::Editor, PaneId::Diff, PaneId::Terminal] {
            reclaimed = reclaimed.saturating_add(self.invalidate_pane(pane));
        }
        reclaimed
    }
}

/// Runtime hit/miss/eviction statistics for [`AtlasSlab`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AtlasStats {
    pub len: usize,
    pub capacity: usize,
    pub hits: u64,
    pub misses: u64,
    pub evictions: u64,
}

#[derive(Clone, Copy, Debug)]
struct AtlasEntry {
    key: (char, u16),
    bitmap: [u8; GLYPH_HEIGHT],
    last_used_tick: u64,
}

/// Fixed-capacity LRU monochrome glyph cache (`W4` bounded memory).
#[derive(Clone, Debug)]
pub struct AtlasSlab {
    cap: usize,
    entries: Vec<AtlasEntry>,
    tick: u64,
    hits: u64,
    misses: u64,
    evictions: u64,
}

impl AtlasSlab {
    /// Creates an empty LRU glyph cache holding at most `capacity` entries (`> 0`).
    pub fn new(capacity: usize) -> Result<Self, SeamError> {
        if capacity == 0 {
            return Err(SeamError::AtlasCapacityZero);
        }
        Ok(Self {
            cap: capacity,
            entries: Vec::with_capacity(capacity),
            tick: 0,
            hits: 0,
            misses: 0,
            evictions: 0,
        })
    }

    /// Returns a cached `8 x 16` glyph or rasterizes and inserts it with LRU eviction.
    pub fn get_or_rasterize(&mut self, ch: char, dpi_key: u16) -> [u8; GLYPH_HEIGHT] {
        self.tick = self.tick.saturating_add(1);
        let key = (ch, dpi_key);
        for entry in &mut self.entries {
            if entry.key == key {
                entry.last_used_tick = self.tick;
                self.hits = self.hits.saturating_add(1);
                return entry.bitmap;
            }
        }

        self.misses = self.misses.saturating_add(1);
        let bitmap = glyph_8x16(ch);
        let new_entry = AtlasEntry {
            key,
            bitmap,
            last_used_tick: self.tick,
        };
        if self.entries.len() == self.cap {
            let mut lru_idx = 0usize;
            let mut lru_tick = self.entries[0].last_used_tick;
            for (idx, entry) in self.entries.iter().enumerate().skip(1) {
                if entry.last_used_tick < lru_tick {
                    lru_tick = entry.last_used_tick;
                    lru_idx = idx;
                }
            }
            self.entries[lru_idx] = new_entry;
            self.evictions = self.evictions.saturating_add(1);
        } else {
            self.entries.push(new_entry);
        }
        bitmap
    }

    /// Returns current occupancy and cache counters.
    #[must_use]
    pub fn stats(&self) -> AtlasStats {
        AtlasStats {
            len: self.entries.len(),
            capacity: self.cap,
            hits: self.hits,
            misses: self.misses,
            evictions: self.evictions,
        }
    }
}
