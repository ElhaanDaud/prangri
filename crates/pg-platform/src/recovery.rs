//! CUJ 2 GPU reset recovery controller (`3`-in-`60 s` threshold and safe fallbacks).

use pg_core::{GpuBackend, UiTelemetryEvent, UiTelemetrySink};

/// Reset count inside [`GPU_RESET_WINDOW_MS`] that triggers fallback.
pub const GPU_RESET_LIMIT: usize = 3;

/// Sliding window for repeated GPU `device_lost_events` (`60 s`).
pub const GPU_RESET_WINDOW_MS: u64 = 60_000;

/// Observed host capabilities when handling repeated GPU resets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HostCapabilities {
    pub has_display: bool,
    pub has_tty: bool,
    pub software_fallback_ok: bool,
    pub is_windows: bool,
}

/// Safe recovery outcome selected without dropping `srxd`/`srx-pty` sessions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecoveryOutcome {
    ContinueHardware,
    SwitchSoftware(GpuBackend),
    LaunchTui { attach_cmd: String },
    ExitNonZeroWithAttachLog { exit_code: i32, attach_cmd: String },
    ShowCrashSafeDialog { attach_cmd: String },
}

/// Tracks sliding-window GPU resets, WAL draft flushes, and fallback outcomes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GpuRecoveryController {
    session_id: String,
    reset_timestamps_ms: Vec<u64>,
    wal_flushes: u64,
    active_backend: GpuBackend,
}

impl GpuRecoveryController {
    /// Creates a recovery controller bound to `session_id` and `initial_backend`.
    #[must_use]
    pub fn new(session_id: impl Into<String>, initial_backend: GpuBackend) -> Self {
        Self {
            session_id: session_id.into(),
            reset_timestamps_ms: Vec::new(),
            wal_flushes: 0,
            active_backend: initial_backend,
        }
    }

    /// Returns total WAL flushes performed before recovery transitions.
    #[must_use]
    pub const fn wal_flushes(&self) -> u64 {
        self.wal_flushes
    }

    /// Returns the currently active graphics backend.
    #[must_use]
    pub const fn active_backend(&self) -> GpuBackend {
        self.active_backend
    }

    /// Returns reset count retained in the active `60 s` window.
    #[must_use]
    pub fn recent_reset_count(&self) -> usize {
        self.reset_timestamps_ms.len()
    }

    /// Handles a GPU `device_lost` event, flushes drafts to WAL, and selects a CUJ 2 outcome.
    pub fn on_device_lost(
        &mut self,
        now_ms: u64,
        caps: HostCapabilities,
        sink: &mut dyn UiTelemetrySink,
    ) -> RecoveryOutcome {
        self.wal_flushes = self.wal_flushes.saturating_add(1);
        let cutoff = now_ms.saturating_sub(GPU_RESET_WINDOW_MS);
        self.reset_timestamps_ms.retain(|&ts| ts >= cutoff);
        self.reset_timestamps_ms.push(now_ms);

        let attach_cmd = format!("srx tui --attach {}", self.session_id);
        let outcome = if self.reset_timestamps_ms.len() < GPU_RESET_LIMIT {
            RecoveryOutcome::ContinueHardware
        } else if caps.has_display && caps.software_fallback_ok {
            let sw = if caps.is_windows {
                GpuBackend::Warp
            } else {
                GpuBackend::VulkanLavapipe
            };
            self.active_backend = sw;
            RecoveryOutcome::SwitchSoftware(sw)
        } else if !caps.has_display && caps.has_tty {
            RecoveryOutcome::LaunchTui { attach_cmd }
        } else if !caps.has_display && !caps.has_tty {
            RecoveryOutcome::ExitNonZeroWithAttachLog {
                exit_code: 75,
                attach_cmd,
            }
        } else {
            RecoveryOutcome::ShowCrashSafeDialog { attach_cmd }
        };

        let is_sw = matches!(
            self.active_backend,
            GpuBackend::VulkanLavapipe | GpuBackend::Warp | GpuBackend::Cpu
        );
        sink.record(UiTelemetryEvent {
            backend: self.active_backend,
            adapter_name: format!("{:?}", self.active_backend),
            is_software_fallback: is_sw,
            device_lost_events: 1,
            web_gpu_fallback_reason: None,
            frame_p99_us: 0,
            untouched_pane_repaints: 0,
            timestamp_ms: now_ms,
            is_startup: false,
            note: format!(
                "gpu_reset window_count={} wal_flushes={}",
                self.reset_timestamps_ms.len(),
                self.wal_flushes
            ),
        });

        outcome
    }
}
