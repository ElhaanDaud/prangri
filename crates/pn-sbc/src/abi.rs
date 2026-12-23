//! Pure-Rust `#[repr(C)]` ABI types and Wave 2 parity functions mirroring
//! `wave2/sbc/abi/sbc.h` and `wave2/sbc/sbc.sn`.

use core::mem::{offset_of, size_of};

use crate::color::pack_rgb565;

/// Normative `ModuleSeam` ABI version matching `SRX_ABI_VERSION` in `wave2/sbc/abi/sbc.h`.
pub const SRX_ABI_VERSION: u32 = 1;

/// Maximum framebuffer width allowed by the `G13` `1080p` cap.
pub const MAX_BLITTER_WIDTH: u32 = 1920;

/// Maximum framebuffer height allowed by the `G13` `1080p` cap.
pub const MAX_BLITTER_HEIGHT: u32 = 1080;

/// Maximum pixel count allowed by the `G13` `1080p` cap (`1920 * 1080`).
pub const MAX_BLITTER_PIXELS: u32 = 2_073_600;

/// Sentinel returned by [`sbc_swap_acquire_back`] when no back slot is free.
pub const SWAP_SLOT_NONE: u8 = u8::MAX;

/// C-ABI slice descriptor matching `srx_slice_t` (`16` bytes).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slice {
    pub arena_id: u32,
    pub offset: u32,
    pub len: u32,
    pub reserved: u32,
}

/// Plane pixel-format capabilities matching `srx_PlaneCaps_t` (`4` bytes).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlaneCaps {
    pub has_c8: u8,
    pub has_gamma_lut: u8,
    pub reserved: u16,
}

impl PlaneCaps {
    /// Creates a `PlaneCaps` descriptor from boolean flags.
    #[must_use]
    pub const fn new(has_c8: bool, has_gamma_lut: bool) -> Self {
        Self {
            has_c8: if has_c8 { 1 } else { 0 },
            has_gamma_lut: if has_gamma_lut { 1 } else { 0 },
            reserved: 0,
        }
    }
}

/// Double-buffer swapchain geometry matching `srx_SwapchainSpec_t` (`24` bytes).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SwapchainSpec {
    pub width: u32,
    pub height: u32,
    pub format: u32,
    pub stride_bytes: u32,
    pub buffer_bytes: u32,
    pub double_buffer_bytes: u32,
}

/// Coalesced dirty horizontal span matching `srx_DirtyRowSpan_t` (`12` bytes).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DirtyRowSpan {
    pub x0: u32,
    pub x1: u32,
    pub dirty: u8,
    pub pad0: u8,
    pub pad1: u16,
}

impl DirtyRowSpan {
    /// Returns a clean empty span.
    #[must_use]
    pub const fn clean() -> Self {
        Self {
            x0: 0,
            x1: 0,
            dirty: 0,
            pad0: 0,
            pad1: 0,
        }
    }
}

/// Pixel-space damage rectangle matching `srx_DamageRect_t` (`16` bytes).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DamageRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl DamageRect {
    /// Returns an empty zero-area damage rectangle.
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            x: 0,
            y: 0,
            width: 0,
            height: 0,
        }
    }
}

/// Responsive layout metrics matching `srx_LayoutMetricsPod_t` (`8` bytes).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayoutMetricsPod {
    pub breakpoint: u32,
    pub min_touch_pt: u16,
    pub left_rail_open: u8,
    pub fold_breadcrumb: u8,
}

/// Sealed Safety Capsule badge LUT indices matching `srx_SafetyBadgePod_t` (`8` bytes).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SafetyBadgePod {
    pub risk_tier: u32,
    pub bg_lut_idx: u8,
    pub fg_lut_idx: u8,
    pub border_lut_idx: u8,
    pub sealed: u8,
}

/// Double-buffer ownership state matching `srx_FrameSwapState_t` (`12` bytes).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameSwapState {
    pub front_slot: u8,
    pub slot0_busy: u8,
    pub slot1_busy: u8,
    pub pad0: u8,
    pub frames_presented: u32,
    pub busy_write_rejects: u32,
}

/// SBC plane pixel format matching `enum srx_SbcFormat`.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SbcFormat {
    Unknown = 0,
    C8 = 1,
    Rgb565 = 2,
}

/// Responsive viewport breakpoint matching `enum srx_Breakpoint`.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Breakpoint {
    Compact = 0,
    NarrowDesktop = 1,
    Medium = 2,
    Expanded = 3,
    TenFoot = 4,
}

/// Workspace layout kind matching `enum srx_WorkspaceKind`.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkspaceKind {
    ThreadFirst = 0,
    IdeFull = 1,
}

/// Safety Capsule risk tier matching `enum srx_RiskTier`.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RiskTier {
    Low = 0,
    Medium = 1,
    High = 2,
    Blocked = 3,
}

/// `StranglerSeam` GUI backend selector matching `enum srx_GuiBackend`.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiBackend {
    Gpui = 0,
    SrxSbc = 1,
}

// Compile-time layout assertions matching every `_Static_assert` in `wave2/sbc/abi/sbc.h`.
const _: () = {
    assert!(SRX_ABI_VERSION == 1);

    assert!(size_of::<Slice>() == 16);
    assert!(offset_of!(Slice, offset) == 4);

    assert!(size_of::<PlaneCaps>() == 4);
    assert!(offset_of!(PlaneCaps, has_c8) == 0);
    assert!(offset_of!(PlaneCaps, has_gamma_lut) == 1);
    assert!(offset_of!(PlaneCaps, reserved) == 2);

    assert!(size_of::<SwapchainSpec>() == 24);
    assert!(offset_of!(SwapchainSpec, width) == 0);
    assert!(offset_of!(SwapchainSpec, height) == 4);
    assert!(offset_of!(SwapchainSpec, format) == 8);
    assert!(offset_of!(SwapchainSpec, stride_bytes) == 12);
    assert!(offset_of!(SwapchainSpec, buffer_bytes) == 16);
    assert!(offset_of!(SwapchainSpec, double_buffer_bytes) == 20);

    assert!(size_of::<DirtyRowSpan>() == 12);
    assert!(offset_of!(DirtyRowSpan, x0) == 0);
    assert!(offset_of!(DirtyRowSpan, x1) == 4);
    assert!(offset_of!(DirtyRowSpan, dirty) == 8);
    assert!(offset_of!(DirtyRowSpan, pad0) == 9);
    assert!(offset_of!(DirtyRowSpan, pad1) == 10);

    assert!(size_of::<DamageRect>() == 16);
    assert!(offset_of!(DamageRect, x) == 0);
    assert!(offset_of!(DamageRect, y) == 4);
    assert!(offset_of!(DamageRect, width) == 8);
    assert!(offset_of!(DamageRect, height) == 12);

    assert!(size_of::<LayoutMetricsPod>() == 8);
    assert!(offset_of!(LayoutMetricsPod, breakpoint) == 0);
    assert!(offset_of!(LayoutMetricsPod, min_touch_pt) == 4);
    assert!(offset_of!(LayoutMetricsPod, left_rail_open) == 6);
    assert!(offset_of!(LayoutMetricsPod, fold_breadcrumb) == 7);

    assert!(size_of::<SafetyBadgePod>() == 8);
    assert!(offset_of!(SafetyBadgePod, risk_tier) == 0);
    assert!(offset_of!(SafetyBadgePod, bg_lut_idx) == 4);
    assert!(offset_of!(SafetyBadgePod, fg_lut_idx) == 5);
    assert!(offset_of!(SafetyBadgePod, border_lut_idx) == 6);
    assert!(offset_of!(SafetyBadgePod, sealed) == 7);

    assert!(size_of::<FrameSwapState>() == 12);
    assert!(offset_of!(FrameSwapState, front_slot) == 0);
    assert!(offset_of!(FrameSwapState, slot0_busy) == 1);
    assert!(offset_of!(FrameSwapState, slot1_busy) == 2);
    assert!(offset_of!(FrameSwapState, pad0) == 3);
    assert!(offset_of!(FrameSwapState, frames_presented) == 4);
    assert!(offset_of!(FrameSwapState, busy_write_rejects) == 8);
};

/// Selects `C8` when both `C8` and gamma LUT are available, else `RGB565`.
#[must_use]
pub const fn sbc_select_format(caps: PlaneCaps) -> u32 {
    if caps.has_c8 != 0 && caps.has_gamma_lut != 0 {
        SbcFormat::C8 as u32
    } else {
        SbcFormat::Rgb565 as u32
    }
}

/// Computes double-buffered swapchain byte sizes for the selected plane format.
#[must_use]
pub const fn sbc_compute_swapchain(width: u32, height: u32, caps: PlaneCaps) -> SwapchainSpec {
    let format = sbc_select_format(caps);
    let bpp = if format == SbcFormat::C8 as u32 {
        1u32
    } else {
        2u32
    };
    let stride_bytes = width.saturating_mul(bpp);
    let buffer_bytes = stride_bytes.saturating_mul(height);
    let double_buffer_bytes = buffer_bytes.saturating_mul(2);
    SwapchainSpec {
        width,
        height,
        format,
        stride_bytes,
        buffer_bytes,
        double_buffer_bytes,
    }
}

/// Packs 8-bit RGB channels into `RGB565` using hardware bit shifts.
#[must_use]
pub const fn sbc_pack_rgb565(r: u8, g: u8, b: u8) -> u16 {
    pack_rgb565(r, g, b)
}

/// Coalesces a horizontal run of cells into an existing dirty row span.
#[must_use]
pub const fn sbc_coalesce_row_span(
    existing: DirtyRowSpan,
    col: u32,
    count: u32,
    cell_w: u32,
    max_w: u32,
) -> DirtyRowSpan {
    if count == 0 || cell_w == 0 || max_w == 0 {
        return existing;
    }
    let start_x = col.saturating_mul(cell_w);
    if start_x >= max_w {
        return existing;
    }
    let end_col = col.saturating_add(count);
    let raw_end = end_col.saturating_mul(cell_w);
    let end_x = if raw_end > max_w { max_w } else { raw_end };
    if existing.dirty != 0 {
        let nx0 = if start_x < existing.x0 {
            start_x
        } else {
            existing.x0
        };
        let nx1 = if end_x > existing.x1 {
            end_x
        } else {
            existing.x1
        };
        DirtyRowSpan {
            x0: nx0,
            x1: nx1,
            dirty: 1,
            pad0: 0,
            pad1: 0,
        }
    } else {
        DirtyRowSpan {
            x0: start_x,
            x1: end_x,
            dirty: 1,
            pad0: 0,
            pad1: 0,
        }
    }
}

/// Converts a dirty row span into a pixel-space damage rectangle.
#[must_use]
pub const fn sbc_flush_row_rect(span: DirtyRowSpan, row: u32, cell_h: u32) -> DamageRect {
    if span.dirty != 0 && span.x1 > span.x0 {
        DamageRect {
            x: span.x0,
            y: row.saturating_mul(cell_h),
            width: span.x1 - span.x0,
            height: cell_h,
        }
    } else {
        DamageRect::empty()
    }
}

/// Maps viewport pixel width to a responsive breakpoint code.
#[must_use]
pub const fn sbc_breakpoint_from_width(width_px: u32) -> u32 {
    if width_px < 600 {
        Breakpoint::Compact as u32
    } else if width_px < 768 {
        Breakpoint::NarrowDesktop as u32
    } else if width_px < 1024 {
        Breakpoint::Medium as u32
    } else if width_px < 1920 {
        Breakpoint::Expanded as u32
    } else {
        Breakpoint::TenFoot as u32
    }
}

/// Returns the minimum touch target size in points for a breakpoint code.
#[must_use]
pub const fn sbc_min_touch_target_pt(bp: u32) -> u16 {
    if bp == Breakpoint::Expanded as u32 {
        28
    } else if bp == Breakpoint::TenFoot as u32 {
        64
    } else {
        44
    }
}

/// Computes responsive layout metrics for a viewport pixel width.
#[must_use]
pub const fn sbc_layout_metrics(width_px: u32) -> LayoutMetricsPod {
    let bp = sbc_breakpoint_from_width(width_px);
    let narrow = bp == Breakpoint::Compact as u32 || bp == Breakpoint::NarrowDesktop as u32;
    let rail = !narrow;
    let touch = sbc_min_touch_target_pt(bp);
    LayoutMetricsPod {
        breakpoint: bp,
        min_touch_pt: touch,
        left_rail_open: if rail { 1 } else { 0 },
        fold_breadcrumb: if narrow { 1 } else { 0 },
    }
}

/// Reports whether `pane_kind` is visible in workspace `mode`.
#[must_use]
pub const fn sbc_pane_visible(mode: u32, pane_kind: u32) -> bool {
    if mode == WorkspaceKind::ThreadFirst as u32 {
        pane_kind == 4 || pane_kind == 3
    } else {
        pane_kind == 0 || pane_kind == 1 || pane_kind == 3
    }
}

/// Computes sealed Safety Capsule palette LUT indices for normal and CVD banks.
#[must_use]
pub const fn sbc_safety_badge(risk_tier: u32, cvd_safe: bool) -> SafetyBadgePod {
    let bank: u8 = if cvd_safe { 16 } else { 0 };
    let slot: u8 = if risk_tier == RiskTier::Low as u32 {
        0
    } else if risk_tier == RiskTier::Medium as u32 {
        1
    } else if risk_tier == RiskTier::High as u32 {
        2
    } else {
        3
    };
    let base = bank + slot * 4;
    SafetyBadgePod {
        risk_tier,
        bg_lut_idx: base,
        fg_lut_idx: base + 1,
        border_lut_idx: base + 2,
        sealed: 1,
    }
}

/// Returns the frame time budget in microseconds (`33,333 us` SBC, `16,667 us` desktop).
#[must_use]
pub const fn sbc_frame_budget_us(is_sbc_target: bool) -> u32 {
    if is_sbc_target { 33_333 } else { 16_667 }
}

/// Returns `0` to enforce tickless dormant idle.
#[must_use]
pub const fn sbc_idle_timer_count() -> u32 {
    0
}

/// Selects the `StranglerSeam` GUI backend code.
#[must_use]
pub const fn sbc_select_gui_backend(prefer_sbc: bool) -> u32 {
    if prefer_sbc {
        GuiBackend::SrxSbc as u32
    } else {
        GuiBackend::Gpui as u32
    }
}

/// Enforces the `G13` `1080p` (`1920 x 1080`) blitter cap.
#[must_use]
pub const fn sbc_blitter_within_1080p_cap(width: u32, height: u32) -> bool {
    if width == 0 || height == 0 || width > MAX_BLITTER_WIDTH || height > MAX_BLITTER_HEIGHT {
        return false;
    }
    match width.checked_mul(height) {
        Some(pixels) => pixels <= MAX_BLITTER_PIXELS,
        None => false,
    }
}

/// Initializes a double-buffered swapchain with slot `0` scanned out as front.
#[must_use]
pub const fn sbc_swap_init() -> FrameSwapState {
    FrameSwapState {
        front_slot: 0,
        slot0_busy: 1,
        slot1_busy: 0,
        pad0: 0,
        frames_presented: 0,
        busy_write_rejects: 0,
    }
}

/// Reports whether `slot` is valid and free for CPU writes.
///
/// States produced by [`sbc_swap_init`] and [`sbc_swap_present`] keep
/// `front_slot` marked busy until replaced and released.
#[must_use]
pub const fn sbc_swap_can_write_slot(state: FrameSwapState, slot: u8) -> bool {
    if slot == 0 {
        state.slot0_busy == 0
    } else if slot == 1 {
        state.slot1_busy == 0
    } else {
        false
    }
}

/// Returns the free back slot index, or [`SWAP_SLOT_NONE`] (`255`) when both are busy.
#[must_use]
pub const fn sbc_swap_acquire_back(state: FrameSwapState) -> u8 {
    if state.front_slot == 0 {
        if state.slot1_busy == 0 {
            1
        } else {
            SWAP_SLOT_NONE
        }
    } else if state.slot0_busy == 0 {
        0
    } else {
        SWAP_SLOT_NONE
    }
}

/// Presents `slot` as the new front buffer, or rejects and counts busy/invalid writes.
#[must_use]
pub const fn sbc_swap_present(state: FrameSwapState, slot: u8) -> FrameSwapState {
    if sbc_swap_can_write_slot(state, slot) {
        let next_s0 = if slot == 0 { 1 } else { state.slot0_busy };
        let next_s1 = if slot == 1 { 1 } else { state.slot1_busy };
        FrameSwapState {
            front_slot: slot,
            slot0_busy: next_s0,
            slot1_busy: next_s1,
            pad0: 0,
            frames_presented: state.frames_presented.saturating_add(1),
            busy_write_rejects: state.busy_write_rejects,
        }
    } else {
        FrameSwapState {
            front_slot: state.front_slot,
            slot0_busy: state.slot0_busy,
            slot1_busy: state.slot1_busy,
            pad0: 0,
            frames_presented: state.frames_presented,
            busy_write_rejects: state.busy_write_rejects.saturating_add(1),
        }
    }
}

/// Releases a completed scanout slot so the CPU can render into it again.
#[must_use]
pub const fn sbc_swap_release(state: FrameSwapState, slot: u8) -> FrameSwapState {
    if slot == 0 {
        FrameSwapState {
            front_slot: state.front_slot,
            slot0_busy: 0,
            slot1_busy: state.slot1_busy,
            pad0: 0,
            frames_presented: state.frames_presented,
            busy_write_rejects: state.busy_write_rejects,
        }
    } else if slot == 1 {
        FrameSwapState {
            front_slot: state.front_slot,
            slot0_busy: state.slot0_busy,
            slot1_busy: 0,
            pad0: 0,
            frames_presented: state.frames_presented,
            busy_write_rejects: state.busy_write_rejects,
        }
    } else {
        state
    }
}
