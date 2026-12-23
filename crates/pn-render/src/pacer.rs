//! Adaptive demand-driven [`FramePacer`] honoring `0 Hz` dormant idle.

/// Target frame pacing modes from `design/renderer.md`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PacingMode {
    /// Interactive editing and scrolling (`120 Hz`, `8,333 us`).
    Interactive120Hz,
    /// Background PTY or telemetry stream (`15 Hz`, `66,667 us`).
    Stream15Hz,
    /// Read-only `10-foot` TV wallboard (`2 Hz`, `500,000 us`).
    TvWallboard2Hz,
    /// Dormant or minimized surface (`0 Hz`, zero periodic timers).
    Dormant0Hz,
}

/// Event-driven frame scheduler that emits no wakeup deadlines when idle or dormant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FramePacer {
    mode: PacingMode,
    last_present_us: Option<u64>,
}

impl FramePacer {
    /// Creates a frame pacer starting in `mode` with zero prior presents.
    #[must_use]
    pub const fn new(mode: PacingMode) -> Self {
        Self {
            mode,
            last_present_us: None,
        }
    }

    /// Returns the active pacing mode.
    #[must_use]
    pub const fn mode(&self) -> PacingMode {
        self.mode
    }

    /// Updates the active pacing mode.
    pub const fn set_mode(&mut self, mode: PacingMode) {
        self.mode = mode;
    }

    /// Returns the target frame interval in microseconds, or `None` in `Dormant0Hz`.
    #[must_use]
    pub const fn interval_us(&self) -> Option<u64> {
        match self.mode {
            PacingMode::Interactive120Hz => Some(8_333),
            PacingMode::Stream15Hz => Some(66_667),
            PacingMode::TvWallboard2Hz => Some(500_000),
            PacingMode::Dormant0Hz => None,
        }
    }

    /// Returns the next frame deadline in microseconds, or `None` when clean or dormant.
    #[must_use]
    pub const fn next_deadline_us(&self, now_us: u64, dirty: bool) -> Option<u64> {
        if !dirty {
            return None;
        }
        let Some(interval) = self.interval_us() else {
            return None;
        };
        let Some(last) = self.last_present_us else {
            return Some(now_us);
        };
        let earliest = last.saturating_add(interval);
        if now_us >= earliest {
            Some(now_us)
        } else {
            Some(earliest)
        }
    }

    /// Records the timestamp of a completed frame presentation.
    pub const fn record_present(&mut self, now_us: u64) {
        self.last_present_us = Some(now_us);
    }

    /// Always returns `0` to enforce tickless dormant idle.
    #[must_use]
    pub const fn idle_timers(&self) -> u32 {
        0
    }
}
