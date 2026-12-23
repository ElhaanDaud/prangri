//! Safe Rust wrappers over the statically linked Wave 2 Shulni C11 archive (`libprangri_wave2.a`).
//!
//! Every linked symbol takes and returns pure `#[repr(C)]` POD value types or primitives.
//! No raw pointers cross this boundary.

use crate::{
    SrxA11yCoalescerState, SrxAriaLiveState, SrxBrowserCapsPod, SrxCameraGuardState,
    SrxCameraRequestResult, SrxCellWrapState, SrxCellWrapStepResult, SrxDamageRect,
    SrxDiffSummaryPod, SrxDirtyRowSpan, SrxDisplayListState, SrxFailoverState, SrxFrameAllocResult,
    SrxFrameArenaState, SrxFramePacerState, SrxFrameSwapState, SrxFuzzyScoreState,
    SrxGpuRecoveryState, SrxImeCaretState, SrxInsetsPod, SrxIntentOpResult, SrxIntentQueueState,
    SrxKeyChordPod, SrxLayoutMetricsPod, SrxLineYLookupPod, SrxMarshalFrameBatchPod,
    SrxOledShiftPod, SrxPackedViewportHeaderPod, SrxPaletteSelectionState, SrxPaneEpochState,
    SrxPlaneCaps, SrxRectPod, SrxRenderGuardState, SrxSafetyBadgePod, SrxScrollbarThumbPod,
    SrxSeqlockReaderState, SrxSeqlockStepResult, SrxSlabAllocResult, SrxSlabArenaAllocResult,
    SrxSlabArenaCursor, SrxSlabHandlePod, SrxSlabRegionPod, SrxSlabTableState, SrxSplitPairPod,
    SrxSwapchainSpec, SrxTelemetryDecision, SrxTelemetryRateState, SrxTileCellPod,
    SrxViewportScrollState, SrxVisibleRangePod, SrxWebBundleMetricsPod,
};

#[allow(unsafe_code)]
unsafe extern "C" {
    // wave2/sbc
    fn sn_sbc_select_format(caps: SrxPlaneCaps) -> u32;
    fn sn_sbc_compute_swapchain(width: u32, height: u32, caps: SrxPlaneCaps) -> SrxSwapchainSpec;
    fn sn_sbc_pack_rgb565(r: u8, g: u8, b: u8) -> u16;
    fn sn_sbc_coalesce_row_span(
        existing: SrxDirtyRowSpan,
        col: u32,
        count: u32,
        cell_w: u32,
        max_w: u32,
    ) -> SrxDirtyRowSpan;
    fn sn_sbc_flush_row_rect(span: SrxDirtyRowSpan, row: u32, cell_h: u32) -> SrxDamageRect;
    fn sn_sbc_breakpoint_from_width(width_px: u32) -> u32;
    fn sn_sbc_min_touch_target_pt(bp: u32) -> u16;
    fn sn_sbc_layout_metrics(width_px: u32) -> SrxLayoutMetricsPod;
    fn sn_sbc_pane_visible(mode: u32, pane_kind: u32) -> u8;
    fn sn_sbc_safety_badge(risk_tier: u32, cvd_safe: u8) -> SrxSafetyBadgePod;
    fn sn_sbc_frame_budget_us(is_sbc_target: u8) -> u32;
    fn sn_sbc_idle_timer_count() -> u32;
    fn sn_sbc_select_gui_backend(prefer_sbc: u8) -> u32;
    fn sn_sbc_blitter_within_1080p_cap(width: u32, height: u32) -> u8;
    fn sn_sbc_swap_init() -> SrxFrameSwapState;
    fn sn_sbc_swap_can_write_slot(state: SrxFrameSwapState, slot: u8) -> u8;
    fn sn_sbc_swap_acquire_back(state: SrxFrameSwapState) -> u8;
    fn sn_sbc_swap_present(state: SrxFrameSwapState, slot: u8) -> SrxFrameSwapState;
    fn sn_sbc_swap_release(state: SrxFrameSwapState, slot: u8) -> SrxFrameSwapState;

    // wave2/runtime
    fn sn_pacer_min_interval_us(mode: u32) -> u64;
    fn sn_pacer_init(mode: u32) -> SrxFramePacerState;
    fn sn_pacer_mark_dirty(state: SrxFramePacerState) -> SrxFramePacerState;
    fn sn_pacer_should_render(state: SrxFramePacerState, now_us: u64) -> u8;
    fn sn_pacer_record_present(state: SrxFramePacerState, now_us: u64) -> SrxFramePacerState;
    fn sn_pacer_simulate_frames(mode: u32, steps: u32, step_us: u64) -> u64;
    fn sn_failover_init() -> SrxFailoverState;
    fn sn_failover_on_no_gpu(state: SrxFailoverState) -> SrxFailoverState;
    fn sn_failover_on_device_lost(state: SrxFailoverState, recovery_ms: u64) -> SrxFailoverState;
    fn sn_a11y_init() -> SrxA11yCoalescerState;
    fn sn_a11y_push_input(state: SrxA11yCoalescerState) -> SrxA11yCoalescerState;
    fn sn_a11y_push_stream(state: SrxA11yCoalescerState, now_ms: u64) -> SrxA11yCoalescerState;
    fn sn_a11y_poll_stream(state: SrxA11yCoalescerState, now_ms: u64) -> SrxA11yCoalescerState;
    fn sn_a11y_check_buffer_rev(expected_rev: u64, current_rev: u64) -> u8;
    fn sn_oled_tri_wave(p: i32) -> i32;
    fn sn_oled_clamp_symmetric(v: i32, lim: i32) -> i32;
    fn sn_tv_oled_shift(tick: u64, width: u32, height: u32) -> SrxOledShiftPod;
    fn sn_recovery_init() -> SrxGpuRecoveryState;
    fn sn_recovery_on_device_lost(state: SrxGpuRecoveryState, now_ms: u64) -> SrxGpuRecoveryState;
    fn sn_overlay_is_webview_occluded(has_webview: u8, has_safety_modal: u8) -> u8;
    fn sn_overlay_blocks_global_shortcut(has_safety_modal: u8) -> u8;

    // wave2/layout
    fn sn_rect_make(x: i32, y: i32, width: u32, height: u32) -> SrxRectPod;
    fn sn_rect_contains_point(r: SrxRectPod, px: i32, py: i32) -> u8;
    fn sn_rect_intersects(a: SrxRectPod, b: SrxRectPod) -> u8;
    fn sn_rect_clip_intersect(a: SrxRectPod, b: SrxRectPod) -> SrxRectPod;
    fn sn_rect_inset(r: SrxRectPod, ins: SrxInsetsPod) -> SrxRectPod;
    fn sn_split_rect_2(
        container: SrxRectPod,
        axis: u32,
        first_weight: u32,
        second_weight: u32,
        gap_px: u32,
    ) -> SrxSplitPairPod;
    fn sn_scroll_clamp_signed(scroll_y: u32, delta_px: i32, max_scroll: u32) -> u32;
    fn sn_tv_safe_inset_rect(viewport: SrxRectPod) -> SrxRectPod;

    // wave2/seam
    fn sn_intent_queue_init() -> SrxIntentQueueState;
    fn sn_intent_queue_push(st: SrxIntentQueueState) -> SrxIntentOpResult;
    fn sn_intent_queue_begin_drain(st: SrxIntentQueueState) -> SrxIntentOpResult;
    fn sn_intent_queue_finish_drain(
        st: SrxIntentQueueState,
        drained_count: u32,
    ) -> SrxIntentQueueState;
    fn sn_frame_arena_init(capacity: u64) -> SrxFrameArenaState;
    fn sn_frame_arena_alloc(st: SrxFrameArenaState, bytes: u64) -> SrxFrameAllocResult;
    fn sn_frame_arena_reset(st: SrxFrameArenaState) -> SrxFrameArenaState;
    fn sn_epoch_init(workspace: u32) -> SrxPaneEpochState;
    fn sn_epoch_register_observer(st: SrxPaneEpochState) -> SrxPaneEpochState;
    fn sn_epoch_invalidate_pane(
        st: SrxPaneEpochState,
        pane: u32,
        pane_observers: u32,
    ) -> SrxPaneEpochState;
    fn sn_epoch_morph_workspace(st: SrxPaneEpochState, next_workspace: u32) -> SrxPaneEpochState;
    fn sn_epoch_simulate_morphs(morphs: u32, observers_per_morph: u32) -> SrxPaneEpochState;
    fn sn_guard_init() -> SrxRenderGuardState;
    fn sn_guard_begin_ime_preedit(st: SrxRenderGuardState) -> SrxRenderGuardState;
    fn sn_guard_commit_ime_preedit(st: SrxRenderGuardState) -> SrxRenderGuardState;
    fn sn_guard_record_edit(st: SrxRenderGuardState) -> SrxRenderGuardState;
    fn sn_guard_record_pane_repaint(st: SrxRenderGuardState, pane: u32) -> SrxRenderGuardState;
    fn sn_guard_record_frame(st: SrxRenderGuardState, panes_repainted: u32) -> SrxRenderGuardState;

    // wave2/render
    fn sn_dl_init() -> SrxDisplayListState;
    fn sn_dl_push(st: SrxDisplayListState, band: u32, op_kind: u32) -> SrxDisplayListState;
    fn sn_dl_finalize(st: SrxDisplayListState) -> u32;
    fn sn_argb_blend_source_over(dst_argb: u32, src_argb: u32) -> u32;
    fn sn_fnv1a64_init() -> u64;
    fn sn_fnv1a64_step(hash: u64, byte: u8) -> u64;
    fn sn_pixel_max_channel_delta(a_argb: u32, b_argb: u32) -> u8;
    fn sn_diff_ratio_ppm(diff_pixels: u64, total_pixels: u64) -> u32;

    // wave2/web
    fn sn_web_validate_origin_isolation(caps: SrxBrowserCapsPod) -> u32;
    fn sn_web_validate_pairing_ticket_meta(
        age_secs: u64,
        replayed: u8,
        rate_limited: u8,
        slug_len: u32,
        slug_chars_ok: u8,
    ) -> u32;
    fn sn_web_validate_relay_policy(
        airgap_local: u8,
        origin_allowed: u8,
        has_forbidden_chars: u8,
    ) -> u32;
    fn sn_web_check_w5_bundle_budget(metrics: SrxWebBundleMetricsPod) -> u8;
    fn sn_web_check_tv_soak_slope(
        rss_start_bytes: u64,
        rss_end_bytes: u64,
        elapsed_hours: u32,
    ) -> u8;
    fn sn_web_camera_init() -> SrxCameraGuardState;
    fn sn_web_camera_stop_all(state: SrxCameraGuardState) -> SrxCameraGuardState;
    fn sn_web_camera_request_track(
        state: SrxCameraGuardState,
        user_clicked: u8,
        permission_granted: u8,
    ) -> SrxCameraRequestResult;
    fn sn_web_ime_init() -> SrxImeCaretState;
    fn sn_web_ime_sync_selection(
        state: SrxImeCaretState,
        x_px: i32,
        y_px: i32,
        height_px: u32,
        utf16_a: u32,
        utf16_b: u32,
    ) -> SrxImeCaretState;
    fn sn_web_ime_set_focus(state: SrxImeCaretState, focused: u8) -> SrxImeCaretState;
    fn sn_web_ime_set_preedit(state: SrxImeCaretState, active: u8) -> SrxImeCaretState;
    fn sn_web_aria_init() -> SrxAriaLiveState;
    fn sn_web_aria_announce(state: SrxAriaLiveState) -> SrxAriaLiveState;

    // wave2/platform
    fn sn_shm_reader_init() -> SrxSeqlockReaderState;
    fn sn_shm_viewport_header_fnv1a64(cols: u16, rows: u16) -> u64;
    fn sn_shm_validate_sample(
        st: SrxSeqlockReaderState,
        hdr: SrxPackedViewportHeaderPod,
        gen_before: u64,
        gen_after: u64,
        expected_mapping_bytes: u64,
        computed_fnv1a64: u64,
    ) -> SrxSeqlockStepResult;
    fn sn_clip_check_text_byte(byte: u8) -> u32;
    fn sn_clip_check_text_len(len: u64) -> u32;
    fn sn_clip_check_image_header(
        mime: u32,
        len: u64,
        magic_be0: u32,
        magic_be1: u32,
        magic_be2: u32,
    ) -> u32;
    fn sn_keymap_resolve_default(context: u32, chord: SrxKeyChordPod) -> u32;
    fn sn_ui_state_validate_header(schema_ver: u32, mode: u32, ratio_bps: u32) -> u32;
    fn sn_telemetry_init() -> SrxTelemetryRateState;
    fn sn_telemetry_record_device_lost(
        st: SrxTelemetryRateState,
        now_ms: u64,
    ) -> SrxTelemetryDecision;

    // wave2/widgets
    fn sn_viewport_init(total_height_px: u32, viewport_h_px: u32) -> SrxViewportScrollState;
    fn sn_viewport_max_scroll(st: SrxViewportScrollState) -> u32;
    fn sn_viewport_scroll_by(st: SrxViewportScrollState, delta_px: i32) -> SrxViewportScrollState;
    fn sn_viewport_ensure_line_visible(
        st: SrxViewportScrollState,
        line_top_px: u32,
        line_h_px: u32,
    ) -> SrxViewportScrollState;
    fn sn_viewport_scrollbar_thumb(
        st: SrxViewportScrollState,
        bounds_x: i32,
        bounds_y: i32,
        bounds_w: u32,
        bounds_h: u32,
    ) -> SrxScrollbarThumbPod;
    fn sn_diff_line_sigil_ascii(kind: u32) -> u8;
    fn sn_diff_summary_init() -> SrxDiffSummaryPod;
    fn sn_diff_summary_record(st: SrxDiffSummaryPod, kind: u32) -> SrxDiffSummaryPod;
    fn sn_palette_init(match_count: u32, max_visible: u32) -> SrxPaletteSelectionState;
    fn sn_palette_move_down(st: SrxPaletteSelectionState) -> SrxPaletteSelectionState;
    fn sn_palette_move_up(st: SrxPaletteSelectionState) -> SrxPaletteSelectionState;
    fn sn_fuzzy_init() -> SrxFuzzyScoreState;
    fn sn_fuzzy_step_match(
        st: SrxFuzzyScoreState,
        cand_idx: u32,
        prev_is_sep: u8,
    ) -> SrxFuzzyScoreState;
    fn sn_safety_risk_tag_len(tier: u32) -> u32;
    #[allow(clippy::too_many_arguments)]
    fn sn_tv_tile_cell_rect(
        viewport_x: i32,
        viewport_y: i32,
        viewport_w: u32,
        viewport_h: u32,
        cols: u32,
        rows: u32,
        tile_col: u32,
        tile_row: u32,
        col_span: u32,
        row_span: u32,
        oled_dx: i32,
        oled_dy: i32,
    ) -> SrxTileCellPod;

    // wave2/text
    fn sn_text_is_complex_codepoint(cp: u32) -> u8;
    fn sn_text_display_cell_width(cp: u32) -> u32;
    fn sn_text_utf16_len(cp: u32) -> u32;
    fn sn_text_utf8_len(cp: u32) -> u32;
    fn sn_text_is_utf8_cont(b: u8) -> u8;
    fn sn_text_wrap_init() -> SrxCellWrapState;
    fn sn_text_wrap_step(
        st: SrxCellWrapState,
        cp: u32,
        byte_idx: u32,
        max_cols: u32,
    ) -> SrxCellWrapStepResult;
    fn sn_text_height_uniform_line_at_y(
        line_count: u32,
        line_height_px: u32,
        y_px: u32,
    ) -> SrxLineYLookupPod;
    fn sn_text_height_uniform_visible_range(
        line_count: u32,
        line_height_px: u32,
        scroll_y_px: u32,
        viewport_h_px: u32,
    ) -> SrxVisibleRangePod;

    // wave2/slab
    fn sn_slab_is_power_of_two(v: u32) -> u8;
    fn sn_slab_align_up(offset: u32, align: u32) -> u64;
    fn sn_slab_table_init(capacity: u32) -> SrxSlabTableState;
    fn sn_slab_table_alloc(st: SrxSlabTableState, kind: u16, flags: u16) -> SrxSlabAllocResult;
    fn sn_slab_table_validate_handle(
        st: SrxSlabTableState,
        h: SrxSlabHandlePod,
        slot_gen: u32,
        slot_live: u8,
    ) -> u32;
    fn sn_slab_table_free(
        st: SrxSlabTableState,
        h: SrxSlabHandlePod,
        slot_gen: u32,
        slot_live: u8,
    ) -> SrxSlabAllocResult;
    fn sn_slab_table_reset_epoch(st: SrxSlabTableState) -> SrxSlabTableState;
    fn sn_slab_arena_init(arena_id: u32, cap_bytes: u32) -> SrxSlabArenaCursor;
    fn sn_slab_arena_alloc_aligned(
        cur: SrxSlabArenaCursor,
        byte_len: u32,
        align_bytes: u32,
    ) -> SrxSlabArenaAllocResult;
    fn sn_slab_arena_reset(cur: SrxSlabArenaCursor) -> SrxSlabArenaCursor;
    fn sn_slab_region_valid(reg: SrxSlabRegionPod, cap_bytes: u32) -> u8;
    fn sn_slab_marshal_frame_batch(
        frame_seq: u64,
        op_count: u32,
        dirty_panes: u32,
        slab_bytes_used: u32,
        handle_epoch_lo: u32,
    ) -> SrxMarshalFrameBatchPod;
}

// ---------------------------------------------------------------------------
// wave2/sbc safe wrappers
// ---------------------------------------------------------------------------

pub fn sbc_select_format(caps: SrxPlaneCaps) -> u32 {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a` (SRX_ABI_VERSION = 1).
    unsafe { sn_sbc_select_format(caps) }
}

pub fn sbc_compute_swapchain(width: u32, height: u32, caps: SrxPlaneCaps) -> SrxSwapchainSpec {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a` (SRX_ABI_VERSION = 1).
    unsafe { sn_sbc_compute_swapchain(width, height, caps) }
}

pub fn sbc_pack_rgb565(r: u8, g: u8, b: u8) -> u16 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_pack_rgb565(r, g, b) }
}

pub fn sbc_coalesce_row_span(
    existing: SrxDirtyRowSpan,
    col: u32,
    count: u32,
    cell_w: u32,
    max_w: u32,
) -> SrxDirtyRowSpan {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_coalesce_row_span(existing, col, count, cell_w, max_w) }
}

pub fn sbc_flush_row_rect(span: SrxDirtyRowSpan, row: u32, cell_h: u32) -> SrxDamageRect {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_flush_row_rect(span, row, cell_h) }
}

pub fn sbc_breakpoint_from_width(width_px: u32) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_breakpoint_from_width(width_px) }
}

pub fn sbc_min_touch_target_pt(bp: u32) -> u16 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_min_touch_target_pt(bp) }
}

pub fn sbc_layout_metrics(width_px: u32) -> SrxLayoutMetricsPod {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_layout_metrics(width_px) }
}

pub fn sbc_pane_visible(mode: u32, pane_kind: u32) -> bool {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_pane_visible(mode, pane_kind) != 0 }
}

pub fn sbc_safety_badge(risk_tier: u32, cvd_safe: bool) -> SrxSafetyBadgePod {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_safety_badge(risk_tier, u8::from(cvd_safe)) }
}

pub fn sbc_frame_budget_us(is_sbc_target: bool) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_frame_budget_us(u8::from(is_sbc_target)) }
}

pub fn sbc_idle_timer_count() -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_idle_timer_count() }
}

pub fn sbc_select_gui_backend(prefer_sbc: bool) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_select_gui_backend(u8::from(prefer_sbc)) }
}

pub fn sbc_blitter_within_1080p_cap(width: u32, height: u32) -> bool {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_blitter_within_1080p_cap(width, height) != 0 }
}

pub fn sbc_swap_init() -> SrxFrameSwapState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_swap_init() }
}

pub fn sbc_swap_can_write_slot(state: SrxFrameSwapState, slot: u8) -> bool {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_swap_can_write_slot(state, slot) != 0 }
}

pub fn sbc_swap_acquire_back(state: SrxFrameSwapState) -> u8 {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_swap_acquire_back(state) }
}

pub fn sbc_swap_present(state: SrxFrameSwapState, slot: u8) -> SrxFrameSwapState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_swap_present(state, slot) }
}

pub fn sbc_swap_release(state: SrxFrameSwapState, slot: u8) -> SrxFrameSwapState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_swap_release(state, slot) }
}

// ---------------------------------------------------------------------------
// wave2/runtime safe wrappers
// ---------------------------------------------------------------------------

pub fn pacer_min_interval_us(mode: u32) -> u64 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_pacer_min_interval_us(mode) }
}

pub fn pacer_init(mode: u32) -> SrxFramePacerState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_pacer_init(mode) }
}

pub fn pacer_mark_dirty(state: SrxFramePacerState) -> SrxFramePacerState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_pacer_mark_dirty(state) }
}

pub fn pacer_should_render(state: SrxFramePacerState, now_us: u64) -> bool {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_pacer_should_render(state, now_us) != 0 }
}

pub fn pacer_record_present(state: SrxFramePacerState, now_us: u64) -> SrxFramePacerState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_pacer_record_present(state, now_us) }
}

pub fn pacer_simulate_frames(mode: u32, steps: u32, step_us: u64) -> u64 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_pacer_simulate_frames(mode, steps, step_us) }
}

pub fn failover_init() -> SrxFailoverState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_failover_init() }
}

pub fn failover_on_no_gpu(state: SrxFailoverState) -> SrxFailoverState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_failover_on_no_gpu(state) }
}

pub fn failover_on_device_lost(state: SrxFailoverState, recovery_ms: u64) -> SrxFailoverState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_failover_on_device_lost(state, recovery_ms) }
}

pub fn a11y_init() -> SrxA11yCoalescerState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_a11y_init() }
}

pub fn a11y_push_input(state: SrxA11yCoalescerState) -> SrxA11yCoalescerState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_a11y_push_input(state) }
}

pub fn a11y_push_stream(state: SrxA11yCoalescerState, now_ms: u64) -> SrxA11yCoalescerState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_a11y_push_stream(state, now_ms) }
}

pub fn a11y_poll_stream(state: SrxA11yCoalescerState, now_ms: u64) -> SrxA11yCoalescerState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_a11y_poll_stream(state, now_ms) }
}

pub fn a11y_check_buffer_rev(expected_rev: u64, current_rev: u64) -> bool {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_a11y_check_buffer_rev(expected_rev, current_rev) != 0 }
}

pub fn oled_tri_wave(p: i32) -> i32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_oled_tri_wave(p) }
}

pub fn oled_clamp_symmetric(v: i32, lim: i32) -> i32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_oled_clamp_symmetric(v, lim) }
}

pub fn tv_oled_shift(tick: u64, width: u32, height: u32) -> SrxOledShiftPod {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_tv_oled_shift(tick, width, height) }
}

pub fn recovery_init() -> SrxGpuRecoveryState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_recovery_init() }
}

pub fn recovery_on_device_lost(state: SrxGpuRecoveryState, now_ms: u64) -> SrxGpuRecoveryState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_recovery_on_device_lost(state, now_ms) }
}

pub fn overlay_is_webview_occluded(has_webview: bool, has_safety_modal: bool) -> bool {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe {
        sn_overlay_is_webview_occluded(u8::from(has_webview), u8::from(has_safety_modal)) != 0
    }
}

pub fn overlay_blocks_global_shortcut(has_safety_modal: bool) -> bool {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_overlay_blocks_global_shortcut(u8::from(has_safety_modal)) != 0 }
}

// ---------------------------------------------------------------------------
// wave2/layout safe wrappers
// ---------------------------------------------------------------------------

pub fn rect_make(x: i32, y: i32, width: u32, height: u32) -> SrxRectPod {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_rect_make(x, y, width, height) }
}

pub fn rect_contains_point(r: SrxRectPod, px: i32, py: i32) -> bool {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_rect_contains_point(r, px, py) != 0 }
}

pub fn rect_intersects(a: SrxRectPod, b: SrxRectPod) -> bool {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_rect_intersects(a, b) != 0 }
}

pub fn rect_clip_intersect(a: SrxRectPod, b: SrxRectPod) -> SrxRectPod {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_rect_clip_intersect(a, b) }
}

pub fn rect_inset(r: SrxRectPod, ins: SrxInsetsPod) -> SrxRectPod {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_rect_inset(r, ins) }
}

pub fn split_rect_2(
    container: SrxRectPod,
    axis: u32,
    first_weight: u32,
    second_weight: u32,
    gap_px: u32,
) -> SrxSplitPairPod {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_split_rect_2(container, axis, first_weight, second_weight, gap_px) }
}

pub fn scroll_clamp_signed(scroll_y: u32, delta_px: i32, max_scroll: u32) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_scroll_clamp_signed(scroll_y, delta_px, max_scroll) }
}

pub fn tv_safe_inset_rect(viewport: SrxRectPod) -> SrxRectPod {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_tv_safe_inset_rect(viewport) }
}

// ---------------------------------------------------------------------------
// wave2/seam safe wrappers
// ---------------------------------------------------------------------------

pub fn intent_queue_init() -> SrxIntentQueueState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_intent_queue_init() }
}

pub fn intent_queue_push(st: SrxIntentQueueState) -> SrxIntentOpResult {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_intent_queue_push(st) }
}

pub fn intent_queue_begin_drain(st: SrxIntentQueueState) -> SrxIntentOpResult {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_intent_queue_begin_drain(st) }
}

pub fn intent_queue_finish_drain(
    st: SrxIntentQueueState,
    drained_count: u32,
) -> SrxIntentQueueState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_intent_queue_finish_drain(st, drained_count) }
}

pub fn frame_arena_init(capacity: u64) -> SrxFrameArenaState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_frame_arena_init(capacity) }
}

pub fn frame_arena_alloc(st: SrxFrameArenaState, bytes: u64) -> SrxFrameAllocResult {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_frame_arena_alloc(st, bytes) }
}

pub fn frame_arena_reset(st: SrxFrameArenaState) -> SrxFrameArenaState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_frame_arena_reset(st) }
}

pub fn epoch_init(workspace: u32) -> SrxPaneEpochState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_epoch_init(workspace) }
}

pub fn epoch_register_observer(st: SrxPaneEpochState) -> SrxPaneEpochState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_epoch_register_observer(st) }
}

pub fn epoch_invalidate_pane(
    st: SrxPaneEpochState,
    pane: u32,
    pane_observers: u32,
) -> SrxPaneEpochState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_epoch_invalidate_pane(st, pane, pane_observers) }
}

pub fn epoch_morph_workspace(st: SrxPaneEpochState, next_workspace: u32) -> SrxPaneEpochState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_epoch_morph_workspace(st, next_workspace) }
}

pub fn epoch_simulate_morphs(morphs: u32, observers_per_morph: u32) -> SrxPaneEpochState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_epoch_simulate_morphs(morphs, observers_per_morph) }
}

pub fn guard_init() -> SrxRenderGuardState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_guard_init() }
}

pub fn guard_begin_ime_preedit(st: SrxRenderGuardState) -> SrxRenderGuardState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_guard_begin_ime_preedit(st) }
}

pub fn guard_commit_ime_preedit(st: SrxRenderGuardState) -> SrxRenderGuardState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_guard_commit_ime_preedit(st) }
}

pub fn guard_record_edit(st: SrxRenderGuardState) -> SrxRenderGuardState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_guard_record_edit(st) }
}

pub fn guard_record_pane_repaint(st: SrxRenderGuardState, pane: u32) -> SrxRenderGuardState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_guard_record_pane_repaint(st, pane) }
}

pub fn guard_record_frame(st: SrxRenderGuardState, panes_repainted: u32) -> SrxRenderGuardState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_guard_record_frame(st, panes_repainted) }
}

// ---------------------------------------------------------------------------
// wave2/render safe wrappers
// ---------------------------------------------------------------------------

pub fn dl_init() -> SrxDisplayListState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_dl_init() }
}

pub fn dl_push(st: SrxDisplayListState, band: u32, op_kind: u32) -> SrxDisplayListState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_dl_push(st, band, op_kind) }
}

pub fn dl_finalize(st: SrxDisplayListState) -> u32 {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_dl_finalize(st) }
}

pub fn argb_blend_source_over(dst_argb: u32, src_argb: u32) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_argb_blend_source_over(dst_argb, src_argb) }
}

pub fn fnv1a64_init() -> u64 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_fnv1a64_init() }
}

pub fn fnv1a64_step(hash: u64, byte: u8) -> u64 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_fnv1a64_step(hash, byte) }
}

pub fn pixel_max_channel_delta(a_argb: u32, b_argb: u32) -> u8 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_pixel_max_channel_delta(a_argb, b_argb) }
}

pub fn diff_ratio_ppm(diff_pixels: u64, total_pixels: u64) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_diff_ratio_ppm(diff_pixels, total_pixels) }
}

// ---------------------------------------------------------------------------
// wave2/web safe wrappers
// ---------------------------------------------------------------------------

pub fn web_validate_origin_isolation(caps: SrxBrowserCapsPod) -> u32 {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_web_validate_origin_isolation(caps) }
}

pub fn web_validate_pairing_ticket_meta(
    age_secs: u64,
    replayed: bool,
    rate_limited: bool,
    slug_len: u32,
    slug_chars_ok: bool,
) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe {
        sn_web_validate_pairing_ticket_meta(
            age_secs,
            u8::from(replayed),
            u8::from(rate_limited),
            slug_len,
            u8::from(slug_chars_ok),
        )
    }
}

pub fn web_validate_relay_policy(
    airgap_local: bool,
    origin_allowed: bool,
    has_forbidden_chars: bool,
) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe {
        sn_web_validate_relay_policy(
            u8::from(airgap_local),
            u8::from(origin_allowed),
            u8::from(has_forbidden_chars),
        )
    }
}

pub fn web_check_w5_bundle_budget(metrics: SrxWebBundleMetricsPod) -> bool {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_web_check_w5_bundle_budget(metrics) != 0 }
}

pub fn web_check_tv_soak_slope(
    rss_start_bytes: u64,
    rss_end_bytes: u64,
    elapsed_hours: u32,
) -> bool {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_web_check_tv_soak_slope(rss_start_bytes, rss_end_bytes, elapsed_hours) != 0 }
}

pub fn web_camera_init() -> SrxCameraGuardState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_web_camera_init() }
}

pub fn web_camera_stop_all(state: SrxCameraGuardState) -> SrxCameraGuardState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_web_camera_stop_all(state) }
}

pub fn web_camera_request_track(
    state: SrxCameraGuardState,
    user_clicked: bool,
    permission_granted: bool,
) -> SrxCameraRequestResult {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe {
        sn_web_camera_request_track(state, u8::from(user_clicked), u8::from(permission_granted))
    }
}

pub fn web_ime_init() -> SrxImeCaretState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_web_ime_init() }
}

pub fn web_ime_sync_selection(
    state: SrxImeCaretState,
    x_px: i32,
    y_px: i32,
    height_px: u32,
    utf16_a: u32,
    utf16_b: u32,
) -> SrxImeCaretState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_web_ime_sync_selection(state, x_px, y_px, height_px, utf16_a, utf16_b) }
}

pub fn web_ime_set_focus(state: SrxImeCaretState, focused: bool) -> SrxImeCaretState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_web_ime_set_focus(state, u8::from(focused)) }
}

pub fn web_ime_set_preedit(state: SrxImeCaretState, active: bool) -> SrxImeCaretState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_web_ime_set_preedit(state, u8::from(active)) }
}

pub fn web_aria_init() -> SrxAriaLiveState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_web_aria_init() }
}

pub fn web_aria_announce(state: SrxAriaLiveState) -> SrxAriaLiveState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_web_aria_announce(state) }
}

// ---------------------------------------------------------------------------
// wave2/platform safe wrappers
// ---------------------------------------------------------------------------

pub fn shm_reader_init() -> SrxSeqlockReaderState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_shm_reader_init() }
}

pub fn shm_viewport_header_fnv1a64(cols: u16, rows: u16) -> u64 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_shm_viewport_header_fnv1a64(cols, rows) }
}

pub fn shm_validate_sample(
    st: SrxSeqlockReaderState,
    hdr: SrxPackedViewportHeaderPod,
    gen_before: u64,
    gen_after: u64,
    expected_mapping_bytes: u64,
    computed_fnv1a64: u64,
) -> SrxSeqlockStepResult {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe {
        sn_shm_validate_sample(
            st,
            hdr,
            gen_before,
            gen_after,
            expected_mapping_bytes,
            computed_fnv1a64,
        )
    }
}

pub fn clip_check_text_byte(byte: u8) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_clip_check_text_byte(byte) }
}

pub fn clip_check_text_len(len: u64) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_clip_check_text_len(len) }
}

pub fn clip_check_image_header(
    mime: u32,
    len: u64,
    magic_be0: u32,
    magic_be1: u32,
    magic_be2: u32,
) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_clip_check_image_header(mime, len, magic_be0, magic_be1, magic_be2) }
}

pub fn keymap_resolve_default(context: u32, chord: SrxKeyChordPod) -> u32 {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_keymap_resolve_default(context, chord) }
}

pub fn ui_state_validate_header(schema_ver: u32, mode: u32, ratio_bps: u32) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_ui_state_validate_header(schema_ver, mode, ratio_bps) }
}

pub fn telemetry_init() -> SrxTelemetryRateState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_telemetry_init() }
}

pub fn telemetry_record_device_lost(
    st: SrxTelemetryRateState,
    now_ms: u64,
) -> SrxTelemetryDecision {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_telemetry_record_device_lost(st, now_ms) }
}

// ---------------------------------------------------------------------------
// wave2/widgets safe wrappers
// ---------------------------------------------------------------------------

pub fn viewport_init(total_height_px: u32, viewport_h_px: u32) -> SrxViewportScrollState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_viewport_init(total_height_px, viewport_h_px) }
}

pub fn viewport_max_scroll(st: SrxViewportScrollState) -> u32 {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_viewport_max_scroll(st) }
}

pub fn viewport_scroll_by(st: SrxViewportScrollState, delta_px: i32) -> SrxViewportScrollState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_viewport_scroll_by(st, delta_px) }
}

pub fn viewport_ensure_line_visible(
    st: SrxViewportScrollState,
    line_top_px: u32,
    line_h_px: u32,
) -> SrxViewportScrollState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_viewport_ensure_line_visible(st, line_top_px, line_h_px) }
}

pub fn viewport_scrollbar_thumb(
    st: SrxViewportScrollState,
    bounds_x: i32,
    bounds_y: i32,
    bounds_w: u32,
    bounds_h: u32,
) -> SrxScrollbarThumbPod {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_viewport_scrollbar_thumb(st, bounds_x, bounds_y, bounds_w, bounds_h) }
}

pub fn diff_line_sigil_ascii(kind: u32) -> u8 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_diff_line_sigil_ascii(kind) }
}

pub fn diff_summary_init() -> SrxDiffSummaryPod {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_diff_summary_init() }
}

pub fn diff_summary_record(st: SrxDiffSummaryPod, kind: u32) -> SrxDiffSummaryPod {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_diff_summary_record(st, kind) }
}

pub fn palette_init(match_count: u32, max_visible: u32) -> SrxPaletteSelectionState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_palette_init(match_count, max_visible) }
}

pub fn palette_move_down(st: SrxPaletteSelectionState) -> SrxPaletteSelectionState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_palette_move_down(st) }
}

pub fn palette_move_up(st: SrxPaletteSelectionState) -> SrxPaletteSelectionState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_palette_move_up(st) }
}

pub fn fuzzy_init() -> SrxFuzzyScoreState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_fuzzy_init() }
}

pub fn fuzzy_step_match(
    st: SrxFuzzyScoreState,
    cand_idx: u32,
    prev_is_sep: bool,
) -> SrxFuzzyScoreState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_fuzzy_step_match(st, cand_idx, u8::from(prev_is_sep)) }
}

pub fn safety_risk_tag_len(tier: u32) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_safety_risk_tag_len(tier) }
}

#[allow(clippy::too_many_arguments)]
pub fn tv_tile_cell_rect(
    viewport_x: i32,
    viewport_y: i32,
    viewport_w: u32,
    viewport_h: u32,
    cols: u32,
    rows: u32,
    tile_col: u32,
    tile_row: u32,
    col_span: u32,
    row_span: u32,
    oled_dx: i32,
    oled_dy: i32,
) -> SrxTileCellPod {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe {
        sn_tv_tile_cell_rect(
            viewport_x, viewport_y, viewport_w, viewport_h, cols, rows, tile_col, tile_row,
            col_span, row_span, oled_dx, oled_dy,
        )
    }
}

// ---------------------------------------------------------------------------
// wave2/text safe wrappers
// ---------------------------------------------------------------------------

pub fn text_is_complex_codepoint(cp: u32) -> bool {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_text_is_complex_codepoint(cp) != 0 }
}

pub fn text_display_cell_width(cp: u32) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_text_display_cell_width(cp) }
}

pub fn text_utf16_len(cp: u32) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_text_utf16_len(cp) }
}

pub fn text_utf8_len(cp: u32) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_text_utf8_len(cp) }
}

pub fn text_is_utf8_cont(b: u8) -> bool {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_text_is_utf8_cont(b) != 0 }
}

pub fn text_wrap_init() -> SrxCellWrapState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_text_wrap_init() }
}

pub fn text_wrap_step(
    st: SrxCellWrapState,
    cp: u32,
    byte_idx: u32,
    max_cols: u32,
) -> SrxCellWrapStepResult {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_text_wrap_step(st, cp, byte_idx, max_cols) }
}

pub fn text_height_uniform_line_at_y(
    line_count: u32,
    line_height_px: u32,
    y_px: u32,
) -> SrxLineYLookupPod {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_text_height_uniform_line_at_y(line_count, line_height_px, y_px) }
}

pub fn text_height_uniform_visible_range(
    line_count: u32,
    line_height_px: u32,
    scroll_y_px: u32,
    viewport_h_px: u32,
) -> SrxVisibleRangePod {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe {
        sn_text_height_uniform_visible_range(line_count, line_height_px, scroll_y_px, viewport_h_px)
    }
}

// ---------------------------------------------------------------------------
// wave2/slab safe wrappers (SN-PREREQ-2)
// ---------------------------------------------------------------------------

pub fn slab_is_power_of_two(v: u32) -> bool {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_slab_is_power_of_two(v) != 0 }
}

pub fn slab_align_up(offset: u32, align: u32) -> u64 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_slab_align_up(offset, align) }
}

pub fn slab_table_init(capacity: u32) -> SrxSlabTableState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_slab_table_init(capacity) }
}

pub fn slab_table_alloc(st: SrxSlabTableState, kind: u16, flags: u16) -> SrxSlabAllocResult {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_slab_table_alloc(st, kind, flags) }
}

pub fn slab_table_validate_handle(
    st: SrxSlabTableState,
    h: SrxSlabHandlePod,
    slot_gen: u32,
    slot_live: bool,
) -> u32 {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_slab_table_validate_handle(st, h, slot_gen, u8::from(slot_live)) }
}

pub fn slab_table_free(
    st: SrxSlabTableState,
    h: SrxSlabHandlePod,
    slot_gen: u32,
    slot_live: bool,
) -> SrxSlabAllocResult {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_slab_table_free(st, h, slot_gen, u8::from(slot_live)) }
}

pub fn slab_table_reset_epoch(st: SrxSlabTableState) -> SrxSlabTableState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_slab_table_reset_epoch(st) }
}

pub fn slab_arena_init(arena_id: u32, cap_bytes: u32) -> SrxSlabArenaCursor {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_slab_arena_init(arena_id, cap_bytes) }
}

pub fn slab_arena_alloc_aligned(
    cur: SrxSlabArenaCursor,
    byte_len: u32,
    align_bytes: u32,
) -> SrxSlabArenaAllocResult {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_slab_arena_alloc_aligned(cur, byte_len, align_bytes) }
}

pub fn slab_arena_reset(cur: SrxSlabArenaCursor) -> SrxSlabArenaCursor {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_slab_arena_reset(cur) }
}

pub fn slab_region_valid(reg: SrxSlabRegionPod, cap_bytes: u32) -> bool {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_slab_region_valid(reg, cap_bytes) != 0 }
}

pub fn slab_marshal_frame_batch(
    frame_seq: u64,
    op_count: u32,
    dirty_panes: u32,
    slab_bytes_used: u32,
    handle_epoch_lo: u32,
) -> SrxMarshalFrameBatchPod {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe {
        sn_slab_marshal_frame_batch(
            frame_seq,
            op_count,
            dirty_panes,
            slab_bytes_used,
            handle_epoch_lo,
        )
    }
}
