//! Pure-Rust `StranglerSeam` headless host, retained arenas, and non-reentrant `UiIntent` queue.

#![forbid(unsafe_code)]

pub mod arena;
pub mod host;
pub mod intent;

pub use arena::{AtlasSlab, AtlasStats, FrameArena, ObserverHandle, PaneEpochArena};
pub use host::{RenderGuard, SeamHost, StepReport};
pub use intent::{IntentQueue, MAX_INTENT_QUEUE, SeamError, UiIntent};
