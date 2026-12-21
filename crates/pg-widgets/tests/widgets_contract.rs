//! Integration contract tests for `crates/pg-widgets`.

use pg_core::{
    DisplayListError, DisplayOp, NormalizedTileGrid, Rect, RenderBand, SrxDisplayList, TileSlot,
    validate_node_spec,
};
use pg_layout::ByteOffset;
use pg_sbc::{RiskTier, SbcThemeId};
use pg_widgets::{
    CodeEditorWidget, CommandPaletteWidget, DiffLine, DiffLineKind, PaletteItem, SafetyCapsuleCard,
    TileWallboardWidget, UnifiedDiffWidget, VirtualViewport, fuzzy_score, risk_tier_tag,
};

#[test]
fn virtual_viewport_100k_lines_scrolls_clamps_and_emits_scrollbar() -> Result<(), DisplayListError>
{
    let mut vp = VirtualViewport::uniform(100_000, 16, 320);
    assert_eq!(vp.line_count(), 100_000);
    assert_eq!(vp.total_height_px(), 1_600_000);
    assert_eq!(vp.visible_range(), 0..20);

    vp.set_scroll_y(u32::MAX);
    assert_eq!(vp.scroll_y_px(), vp.max_scroll_y_px());

    vp.set_scroll_y(0);
    vp.ensure_line_visible(500);
    assert!(vp.visible_range().contains(&500));

    vp.scroll_by(-16);
    assert!(vp.scroll_y_px() < 500 * 16);

    let mut list = SrxDisplayList::new();
    vp.emit_scrollbar(
        Rect::new(0, 0, 400, 320),
        0xFF10_141C,
        0xFF55_6677,
        &mut list,
    )?;
    list.finalize()?;
    assert_eq!(list.len(), 2);
    Ok(())
}

#[test]
fn code_editor_50k_lines_paints_only_visible_rows_and_promotes_complex_scripts()
-> Result<(), DisplayListError> {
    let mut lines: Vec<String> = (0..50_000).map(|i| format!("let x = {i};")).collect();
    lines[1] = "日本語テスト".to_owned();
    lines[2] = "👩‍💻 emoji".to_owned();

    let mut editor = CodeEditorWidget::new(10, "Main Editor", lines, 320);
    assert!(validate_node_spec(&editor));
    assert!(!editor.set_caret(1, ByteOffset(1))); // splits UTF-8 CJK char
    assert!(editor.set_caret(1, ByteOffset(3)));
    editor.set_ime_preedit(true);
    editor.set_buffer_rev(7);
    assert_eq!(editor.buffer_rev(), 7);

    let mut list = SrxDisplayList::new();
    let stats = editor.paint(
        Rect::new(0, 0, 640, 320),
        SbcThemeId::PrangriDark,
        &mut list,
    )?;
    list.finalize()?;

    assert_eq!(stats.visible_lines, 20);
    assert_eq!(stats.shaped_run_lines, 2);
    assert_eq!(stats.glyph_slab_lines, 18);
    assert!(stats.ime_underline_emitted);
    assert!(
        list.ops()
            .iter()
            .any(|t| matches!(t.op, DisplayOp::ShapedRun { .. }))
    );
    Ok(())
}

#[test]
fn unified_diff_widget_computes_summary_and_paints_bounded_rows() -> Result<(), DisplayListError> {
    assert_eq!(DiffLineKind::Added.sigil(), '+');
    assert_eq!(DiffLineKind::Removed.sigil(), '-');
    assert_eq!(DiffLineKind::HunkHeader.sigil(), '@');

    let lines = vec![
        DiffLine {
            kind: DiffLineKind::HunkHeader,
            old_line: None,
            new_line: None,
            text: "@@ -1,2 +1,3 @@".to_owned(),
        },
        DiffLine {
            kind: DiffLineKind::Removed,
            old_line: Some(1),
            new_line: None,
            text: "old()".to_owned(),
        },
        DiffLine {
            kind: DiffLineKind::Added,
            old_line: None,
            new_line: Some(1),
            text: "new_a()".to_owned(),
        },
        DiffLine {
            kind: DiffLineKind::Added,
            old_line: None,
            new_line: Some(2),
            text: "new_b()".to_owned(),
        },
    ];
    let diff = UnifiedDiffWidget::new(20, "Diff Viewer", lines, 32);
    assert!(validate_node_spec(&diff));
    let summary = diff.summary();
    assert_eq!(summary.hunks, 1);
    assert_eq!(summary.deletions, 1);
    assert_eq!(summary.additions, 2);

    let mut list = SrxDisplayList::new();
    let painted = diff.paint(
        Rect::new(0, 0, 480, 32),
        SbcThemeId::PrangriDark,
        true,
        &mut list,
    )?;
    list.finalize()?;
    assert_eq!(painted, 2);
    Ok(())
}

#[test]
fn command_palette_fuzzy_ranking_roving_wrap_and_overlay_paint() -> Result<(), DisplayListError> {
    assert_eq!(fuzzy_score("", "Anything"), Some(0));
    assert!(
        fuzzy_score("op", "Open Project").unwrap_or(0)
            > fuzzy_score("op", "Foo Bar Plan").unwrap_or(0)
    );
    assert_eq!(fuzzy_score("zzz", "Open Project"), None);

    let items = vec![
        PaletteItem {
            id: 1,
            label: "Show Logs".to_owned(),
            shortcut: "Ctrl+L".to_owned(),
            category: "View".to_owned(),
        },
        PaletteItem {
            id: 2,
            label: "Save File".to_owned(),
            shortcut: "Ctrl+S".to_owned(),
            category: "File".to_owned(),
        },
        PaletteItem {
            id: 3,
            label: "Open File".to_owned(),
            shortcut: "Ctrl+O".to_owned(),
            category: "File".to_owned(),
        },
    ];
    let mut palette = CommandPaletteWidget::new(30, "Command Palette", items, 2);
    assert!(validate_node_spec(&palette));
    palette.set_query("sf");
    assert_eq!(palette.matches().len(), 1);
    assert_eq!(palette.selected_item().map(|i| i.id), Some(2));

    palette.set_query("");
    assert_eq!(palette.selected_item().map(|i| i.id), Some(1));
    palette.move_up();
    assert_eq!(palette.selected_item().map(|i| i.id), Some(3));
    palette.move_down();
    assert_eq!(palette.selected_item().map(|i| i.id), Some(1));

    let mut list = SrxDisplayList::new();
    let painted = palette.paint(
        Rect::new(40, 40, 320, 120),
        SbcThemeId::PrangriDark,
        &mut list,
    )?;
    list.finalize()?;
    assert_eq!(painted, 2);
    assert!(list.band_counts()[RenderBand::Overlay as usize] >= 4);
    Ok(())
}

#[test]
fn safety_capsule_and_tv_tile_wallboard_enforce_sealed_badge_and_overscan()
-> Result<(), Box<dyn core::error::Error>> {
    assert_eq!(risk_tier_tag(RiskTier::Blocked), "[BLKD]");
    let card = SafetyCapsuleCard::new(
        40,
        "Cedar Approval",
        "Non-reversible command",
        RiskTier::Blocked,
        true,
    );
    assert!(validate_node_spec(&card));
    assert_eq!(card.badge().sealed, 1);

    let mut list = SrxDisplayList::new();
    card.paint(
        Rect::new(100, 100, 360, 120),
        SbcThemeId::PrangriDark,
        &mut list,
    )?;

    let grid = NormalizedTileGrid::new(
        2,
        2,
        vec![
            TileSlot {
                id: 1,
                col: 0,
                row: 0,
                col_span: 1,
                row_span: 1,
                stale: false,
            },
            TileSlot {
                id: 2,
                col: 1,
                row: 0,
                col_span: 1,
                row_span: 1,
                stale: true,
            },
            TileSlot {
                id: 3,
                col: 0,
                row: 1,
                col_span: 2,
                row_span: 1,
                stale: false,
            },
        ],
    )?;
    let mut board = TileWallboardWidget::new(50, "TV Wallboard", grid);
    assert!(validate_node_spec(&board));
    board.advance_oled_tick();
    assert_eq!(board.oled_tick(), 1);

    let viewport = Rect::new(0, 0, 1920, 1080);
    let safe = TileWallboardWidget::safe_inset_rect(viewport);
    assert_eq!(safe, Rect::new(96, 54, 1728, 972));

    let rects = board.tile_rects(viewport);
    assert_eq!(rects.len(), 3);
    for (_, r) in &rects {
        assert!(r.x >= safe.x - 6 && r.y >= safe.y - 6);
        assert!(r.x + r.width as i32 <= safe.x + safe.width as i32 + 6);
        assert!(r.y + r.height as i32 <= safe.y + safe.height as i32 + 6);
    }

    let painted = board.paint(viewport, SbcThemeId::PrangriDark, &mut list)?;
    list.finalize()?;
    assert_eq!(painted, 3);
    Ok(())
}
