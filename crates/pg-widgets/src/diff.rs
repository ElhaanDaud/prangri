//! Virtualized unified diff widget with non-color CVD sigils (`+`, `-`, `@`).

use pg_core::{
    A11yNodeSpec, A11yRole, DisplayListError, DisplayOp, Rect, RenderBand, SrxDisplayList,
};
use pg_sbc::{GLYPH_HEIGHT, GLYPH_WIDTH, SbcThemeId, theme_swatches};

use crate::viewport::{SCROLLBAR_WIDTH_PX, VirtualViewport};

/// Classification of one row inside a unified diff.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffLineKind {
    Context,
    Added,
    Removed,
    HunkHeader,
}

impl DiffLineKind {
    /// Non-color sigil character ensuring CVD-safe distinction without hue reliance.
    #[must_use]
    pub const fn sigil(self) -> char {
        match self {
            Self::Context => ' ',
            Self::Added => '+',
            Self::Removed => '-',
            Self::HunkHeader => '@',
        }
    }
}

/// One row displayed by [`UnifiedDiffWidget`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffLine {
    pub kind: DiffLineKind,
    pub old_line: Option<u32>,
    pub new_line: Option<u32>,
    pub text: String,
}

/// Aggregate counts computed across all rows of a [`UnifiedDiffWidget`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DiffSummary {
    pub additions: usize,
    pub deletions: usize,
    pub hunks: usize,
}

/// Retained unified diff viewer backed by [`VirtualViewport`].
#[derive(Clone, Debug)]
pub struct UnifiedDiffWidget {
    a11y_id: u64,
    label: String,
    lines: Vec<DiffLine>,
    viewport: VirtualViewport,
}

impl UnifiedDiffWidget {
    /// Creates a unified diff viewer with uniform `16 px` rows.
    #[must_use]
    pub fn new(
        a11y_id: u64,
        label: impl Into<String>,
        lines: Vec<DiffLine>,
        viewport_h_px: u32,
    ) -> Self {
        let viewport = VirtualViewport::uniform(lines.len(), GLYPH_HEIGHT as u32, viewport_h_px);
        Self {
            a11y_id,
            label: label.into(),
            lines,
            viewport,
        }
    }

    /// Computes total additions, deletions, and hunk headers.
    #[must_use]
    pub fn summary(&self) -> DiffSummary {
        let mut out = DiffSummary::default();
        for line in &self.lines {
            match line.kind {
                DiffLineKind::Added => out.additions = out.additions.saturating_add(1),
                DiffLineKind::Removed => out.deletions = out.deletions.saturating_add(1),
                DiffLineKind::HunkHeader => out.hunks = out.hunks.saturating_add(1),
                DiffLineKind::Context => {}
            }
        }
        out
    }

    /// Borrows the virtual scroll viewport.
    #[must_use]
    pub const fn viewport(&self) -> &VirtualViewport {
        &self.viewport
    }

    /// Mutably borrows the virtual scroll viewport.
    pub fn viewport_mut(&mut self) -> &mut VirtualViewport {
        &mut self.viewport
    }

    /// Paints visible diff rows with tinted fills and non-color sigil `GlyphSlab` markers.
    pub fn paint(
        &self,
        bounds: Rect,
        theme: SbcThemeId,
        cvd_safe: bool,
        list: &mut SrxDisplayList,
    ) -> Result<usize, DisplayListError> {
        let swatches = theme_swatches(theme);
        let row_h = GLYPH_HEIGHT as u32;
        let content_w = bounds.width.saturating_sub(SCROLLBAR_WIDTH_PX);
        let added_bg = if cvd_safe { 0xFF14_2B3B } else { 0xFF14_3320 };
        let removed_bg = if cvd_safe { 0xFF3B_2414 } else { 0xFF3B_1418 };

        list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: bounds,
                color_argb: swatches.bg_canvas,
                radius_px: 0,
            },
        )?;
        list.push(
            RenderBand::GlyphGrid,
            DisplayOp::ClipPush {
                rect: bounds,
                radius_px: 0,
            },
        )?;

        let range = self.viewport.visible_range();
        let scroll_y = self.viewport.scroll_y_px();
        let mut painted = 0usize;
        let mut glyph_cursor = 0u32;

        for idx in range {
            let Some(line) = self.lines.get(idx) else {
                continue;
            };
            let Some(line_y_doc) = self.viewport.y_of_line(idx) else {
                continue;
            };
            let y_rel = i64::from(line_y_doc) - i64::from(scroll_y);
            let y = bounds.y.saturating_add(y_rel as i32);
            let row_rect = Rect::new(bounds.x, y, content_w, row_h);
            let row_bg = match line.kind {
                DiffLineKind::Context => swatches.bg_canvas,
                DiffLineKind::Added => added_bg,
                DiffLineKind::Removed => removed_bg,
                DiffLineKind::HunkHeader => swatches.bg_recessed,
            };

            list.push(
                RenderBand::Chrome,
                DisplayOp::FillRect {
                    rect: row_rect,
                    color_argb: row_bg,
                    radius_px: 0,
                },
            )?;

            let cols = (content_w / (GLYPH_WIDTH as u32))
                .max(1)
                .min(u16::MAX as u32) as u16;
            // Include the leading non-color sigil cell (`+`, `-`, `@`, or ` `).
            let char_len = line
                .text
                .chars()
                .count()
                .saturating_add(1)
                .min(u32::MAX as usize) as u32;
            list.push(
                RenderBand::GlyphGrid,
                DisplayOp::GlyphSlab {
                    rect: row_rect,
                    cols,
                    rows: 1,
                    cell_w: GLYPH_WIDTH as u16,
                    cell_h: row_h as u16,
                    fg_argb: swatches.fg_primary,
                    bg_argb: row_bg,
                    glyph_offset: glyph_cursor,
                    glyph_len: char_len,
                },
            )?;
            glyph_cursor = glyph_cursor.saturating_add(char_len);
            painted = painted.saturating_add(1);
        }

        list.push(RenderBand::GlyphGrid, DisplayOp::ClipPop)?;
        self.viewport
            .emit_scrollbar(bounds, swatches.bg_recessed, swatches.border, list)?;
        Ok(painted)
    }
}

impl A11yNodeSpec for UnifiedDiffWidget {
    fn a11y_id(&self) -> u64 {
        self.a11y_id
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::Pane
    }

    fn a11y_label(&self) -> &str {
        &self.label
    }
}
