//! Pure-Rust Prangri retained ADE widget primitives: virtual viewport, code editor,
//! unified diff viewer, command palette, sealed `SafetyCapsuleCard`, and TV tile wallboard.

#![forbid(unsafe_code)]

pub mod diff;
pub mod editor;
pub mod palette;
pub mod safety;
pub mod viewport;

pub use diff::{DiffLine, DiffLineKind, DiffSummary, UnifiedDiffWidget};
pub use editor::{CaretPos, CodeEditorWidget, EditorPaintStats};
pub use palette::{CommandPaletteWidget, PaletteItem, ScoredMatch, fuzzy_score};
pub use safety::{SafetyCapsuleCard, TV_OVERSCAN_PERCENT, TileWallboardWidget, risk_tier_tag};
pub use viewport::{MIN_THUMB_HEIGHT_PX, SCROLLBAR_WIDTH_PX, VirtualViewport};
