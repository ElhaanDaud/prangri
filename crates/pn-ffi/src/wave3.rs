//! C11 ABI mirrors and optional safe wrappers over Wave 3 Shulni packages
//! (`wave3/pn_seam` and `wave3/pn_core`, linked under `--features link-wave3`).

use ::core::mem::{offset_of, size_of};

// ---------------------------------------------------------------------------
// Shared fixed-size array wrappers emitted by srx-sn pkg-emit-c11
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU8_4096 {
    pub data: [u8; 4096],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU32_64 {
    pub data: [u32; 64],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU8_64 {
    pub data: [u8; 64],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU32_256 {
    pub data: [u32; 256],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU64_32 {
    pub data: [u64; 32],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU8_32 {
    pub data: [u8; 32],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU64_64 {
    pub data: [u64; 64],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU32_16 {
    pub data: [u32; 16],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU8_16 {
    pub data: [u8; 16],
}

// ---------------------------------------------------------------------------
// wave3/pn_seam
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFrameSlab4096 {
    pub arena_id: u32,
    pub cursor: u32,
    pub peak: u32,
    pub resets: u32,
    pub oom_rejects: u32,
    pub buf: SrxArrU8_4096,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFrameSlice {
    pub arena_id: u32,
    pub offset: u32,
    pub len: u32,
    pub reserved: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxObserverTable64 {
    pub workspace: u32,
    pub live_count: u32,
    pub total_reclaimed: u64,
    pub panes: SrxArrU32_64,
    pub gens: SrxArrU32_64,
    pub live: SrxArrU8_64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxIntentItem {
    pub op_tag: u32,
    pub payload: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxIntentRing256 {
    pub ops: SrxArrU32_256,
    pub payloads: SrxArrU32_256,
    pub head: u32,
    pub tail: u32,
    pub len: u32,
    pub draining: u8,
    pub total_pushed: u64,
    pub total_drained: u64,
    pub rejected_full: u64,
    pub rejected_reentrant: u64,
}

macro_rules! define_sn_result {
    ($res_name:ident, $union_name:ident, $ok_ty:ty) => {
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub union $union_name {
            pub ok: $ok_ty,
            pub err: u64,
        }

        #[repr(C)]
        #[derive(Clone, Copy)]
        pub struct $res_name {
            pub is_ok: u8,
            pub data: $union_name,
        }

        impl $res_name {
            /// Converts the C11 tagged union result into a safe Rust `Result`.
            pub fn into_result(self) -> Result<$ok_ty, u64> {
                if self.is_ok != 0 {
                    // SAFETY: `is_ok != 0` guarantees the `ok` variant is active.
                    #[allow(unsafe_code)]
                    Ok(unsafe { self.data.ok })
                } else {
                    // SAFETY: `is_ok == 0` guarantees the `err` variant is active.
                    #[allow(unsafe_code)]
                    Err(unsafe { self.data.err })
                }
            }
        }
    };
}

define_sn_result!(
    SrxResFrameSliceArenaErr,
    SrxResFrameSliceArenaErrData,
    SrxFrameSlice
);
define_sn_result!(SrxResU32ArenaErr, SrxResU32ArenaErrData, u32);
define_sn_result!(SrxResU8ArenaErr, SrxResU8ArenaErrData, u8);
define_sn_result!(SrxResHandleU64EpochErr, SrxResHandleU64EpochErrData, u64);
define_sn_result!(SrxResU32IntentErr, SrxResU32IntentErrData, u32);
define_sn_result!(
    SrxResIntentItemIntentErr,
    SrxResIntentItemIntentErrData,
    SrxIntentItem
);

// ---------------------------------------------------------------------------
// wave3/pn_core
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxOverlayStack32 {
    pub ids: SrxArrU64_32,
    pub orders: SrxArrU64_32,
    pub layers: SrxArrU8_32,
    pub traps_focus: SrxArrU8_32,
    pub len: u32,
    pub next_order: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSignalGraph64 {
    pub owners: SrxArrU32_64,
    pub values: SrxArrU64_64,
    pub live: SrxArrU8_64,
    pub dep_mask: SrxArrU64_64,
    pub parent_mask: SrxArrU64_64,
    pub live_count: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxTvGrid16 {
    pub cols: u8,
    pub rows: u8,
    pub count: u32,
    pub has_focus: u8,
    pub focused_id: u32,
    pub ids: SrxArrU32_16,
    pub tx: SrxArrU8_16,
    pub ty: SrxArrU8_16,
    pub cw: SrxArrU8_16,
    pub ch: SrxArrU8_16,
    pub stale: SrxArrU8_16,
    pub occ: SrxArrU8_64,
}

define_sn_result!(SrxResU32OverlayErr, SrxResU32OverlayErrData, u32);
define_sn_result!(SrxResU64OverlayErr, SrxResU64OverlayErrData, u64);
define_sn_result!(SrxResU32SignalErr, SrxResU32SignalErrData, u32);
define_sn_result!(SrxResU64SignalErr, SrxResU64SignalErrData, u64);
define_sn_result!(SrxResTvGrid16TvErr, SrxResTvGrid16TvErrData, SrxTvGrid16);
define_sn_result!(SrxResU32TvErr, SrxResU32TvErrData, u32);

const _: () = {
    // Array wrappers
    assert!(size_of::<SrxArrU8_4096>() == 4096);
    assert!(size_of::<SrxArrU32_64>() == 256);
    assert!(size_of::<SrxArrU8_64>() == 64);
    assert!(size_of::<SrxArrU32_256>() == 1024);
    assert!(size_of::<SrxArrU64_32>() == 256);
    assert!(size_of::<SrxArrU8_32>() == 32);
    assert!(size_of::<SrxArrU64_64>() == 512);
    assert!(size_of::<SrxArrU32_16>() == 64);
    assert!(size_of::<SrxArrU8_16>() == 16);

    // wave3/pn_seam
    assert!(size_of::<SrxFrameSlab4096>() == 4116);
    assert!(offset_of!(SrxFrameSlab4096, buf) == 20);
    assert!(size_of::<SrxFrameSlice>() == 16);
    assert!(size_of::<SrxObserverTable64>() == 592);
    assert!(offset_of!(SrxObserverTable64, panes) == 16);
    assert!(offset_of!(SrxObserverTable64, gens) == 272);
    assert!(offset_of!(SrxObserverTable64, live) == 528);
    assert!(size_of::<SrxIntentItem>() == 8);
    assert!(size_of::<SrxIntentRing256>() == 2096);
    assert!(offset_of!(SrxIntentRing256, total_pushed) == 2064);
    assert!(size_of::<SrxResFrameSliceArenaErr>() == 24);
    assert!(size_of::<SrxResU32ArenaErr>() == 16);
    assert!(size_of::<SrxResU8ArenaErr>() == 16);
    assert!(size_of::<SrxResHandleU64EpochErr>() == 16);
    assert!(size_of::<SrxResU32IntentErr>() == 16);
    assert!(size_of::<SrxResIntentItemIntentErr>() == 16);

    // wave3/pn_core
    assert!(size_of::<SrxOverlayStack32>() == 592);
    assert!(offset_of!(SrxOverlayStack32, next_order) == 584);
    assert!(size_of::<SrxSignalGraph64>() == 1864);
    assert!(offset_of!(SrxSignalGraph64, live_count) == 1856);
    assert!(size_of::<SrxTvGrid16>() == 224);
    assert!(offset_of!(SrxTvGrid16, occ) == 160);
    assert!(size_of::<SrxResU32OverlayErr>() == 16);
    assert!(size_of::<SrxResU64OverlayErr>() == 16);
    assert!(size_of::<SrxResU32SignalErr>() == 16);
    assert!(size_of::<SrxResU64SignalErr>() == 16);
    assert!(size_of::<SrxResTvGrid16TvErr>() == 232);
    assert!(size_of::<SrxResU32TvErr>() == 16);
};

#[cfg(feature = "link-wave3")]
#[allow(unsafe_code)]
unsafe extern "C" {
    // wave3/pn_seam
    fn sn_arena__frame_slab_new(arena_id: u32) -> SrxFrameSlab4096;
    fn sn_arena__frame_slab_remaining(a: *const SrxFrameSlab4096) -> u32;
    fn sn_arena__frame_slab_alloc_zeroed(
        a: *mut SrxFrameSlab4096,
        len: u32,
    ) -> SrxResFrameSliceArenaErr;
    fn sn_arena__frame_slab_write_u8(
        a: *mut SrxFrameSlab4096,
        s: SrxFrameSlice,
        idx: u32,
        val: u8,
    ) -> SrxResU32ArenaErr;
    fn sn_arena__frame_slab_read_u8(
        a: *const SrxFrameSlab4096,
        s: SrxFrameSlice,
        idx: u32,
    ) -> SrxResU8ArenaErr;
    fn sn_arena__frame_slab_reset(a: *mut SrxFrameSlab4096);

    fn sn_epoch__observer_table_new(workspace: u32) -> SrxObserverTable64;
    fn sn_epoch__observer_register(
        t: *mut SrxObserverTable64,
        pane: u32,
    ) -> SrxResHandleU64EpochErr;
    fn sn_epoch__observer_is_live(t: *const SrxObserverTable64, h: u64) -> u8;
    fn sn_epoch__observer_invalidate_pane(t: *mut SrxObserverTable64, pane: u32) -> u32;
    fn sn_epoch__observer_morph_workspace(t: *mut SrxObserverTable64, next_workspace: u32) -> u32;

    fn sn_intent__intent_ring_new() -> SrxIntentRing256;
    fn sn_intent__intent_ring_len(q: *const SrxIntentRing256) -> u32;
    fn sn_intent__intent_ring_push(
        q: *mut SrxIntentRing256,
        op_tag: u32,
        payload: u32,
    ) -> SrxResU32IntentErr;
    fn sn_intent__intent_ring_begin_drain(q: *mut SrxIntentRing256) -> SrxResU32IntentErr;
    fn sn_intent__intent_ring_pop(q: *mut SrxIntentRing256) -> SrxResIntentItemIntentErr;
    fn sn_intent__intent_ring_finish_drain(q: *mut SrxIntentRing256) -> u32;

    fn sn_seam_g11_ring_fifo_verify() -> u32;
    fn sn_seam_slab_rw_verify() -> u32;
    fn sn_seam_w4_morph_50_verify() -> u32;

    // wave3/pn_core
    fn sn_overlay__overlay_stack_new() -> SrxOverlayStack32;
    fn sn_overlay__overlay_push(
        s: *mut SrxOverlayStack32,
        id: u64,
        layer: u8,
        traps_focus: u8,
    ) -> SrxResU32OverlayErr;
    fn sn_overlay__overlay_dismiss(s: *mut SrxOverlayStack32, id: u64) -> SrxResU32OverlayErr;
    fn sn_overlay__overlay_is_webview_occluded(s: *const SrxOverlayStack32) -> u8;
    fn sn_overlay__overlay_active_focus_owner(s: *const SrxOverlayStack32) -> SrxResU64OverlayErr;

    fn sn_signals__signal_graph_new() -> SrxSignalGraph64;
    fn sn_signals__signal_live_for_owner(g: *const SrxSignalGraph64, owner: u32) -> u32;
    fn sn_signals__signal_create(
        g: *mut SrxSignalGraph64,
        owner: u32,
        initial: u64,
    ) -> SrxResU32SignalErr;
    fn sn_signals__signal_get(g: *const SrxSignalGraph64, id: u32) -> SrxResU64SignalErr;
    fn sn_signals__signal_add_dep(
        g: *mut SrxSignalGraph64,
        derived: u32,
        dep: u32,
    ) -> SrxResU32SignalErr;
    fn sn_signals__signal_set(g: *mut SrxSignalGraph64, id: u32, value: u64) -> SrxResU64SignalErr;
    fn sn_signals__signal_dispose_owner(g: *mut SrxSignalGraph64, owner: u32) -> u32;

    fn sn_tv__tv_grid_new(cols: u8, rows: u8) -> SrxResTvGrid16TvErr;
    fn sn_tv__tv_grid_add_tile(
        g: *mut SrxTvGrid16,
        id: u32,
        col: u8,
        row: u8,
        col_span: u8,
        row_span: u8,
    ) -> SrxResU32TvErr;
    fn sn_tv__tv_grid_neighbor_idx(g: *const SrxTvGrid16, from_idx: u32, dir: u32) -> u32;
    fn sn_tv__tv_grid_scc_count(g: *const SrxTvGrid16) -> u32;
    fn sn_tv__tv_grid_is_strongly_connected(g: *const SrxTvGrid16) -> u8;
    fn sn_tv__tv_grid_update_offline(g: *mut SrxTvGrid16, offline_secs: u64) -> u32;

    fn sn_core_g12_signals_verify() -> u32;
    fn sn_core_inv_gui_08_overlay_verify() -> u32;
    fn sn_core_ver_surf_50_tv_scc_verify() -> u32;
}

/// Safe Rust wrappers over `wave3/pn_seam` (`libprangri_wave3.a`).
#[cfg(feature = "link-wave3")]
pub mod seam {
    use super::*;

    pub fn frame_slab_new(arena_id: u32) -> SrxFrameSlab4096 {
        // SAFETY: Pure value constructor matching `pn_seam.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_arena__frame_slab_new(arena_id)
        }
    }

    pub fn frame_slab_remaining(slab: &SrxFrameSlab4096) -> u32 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_arena__frame_slab_remaining(slab)
        }
    }

    pub fn frame_slab_alloc_zeroed(
        slab: &mut SrxFrameSlab4096,
        len: u32,
    ) -> Result<SrxFrameSlice, u64> {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe { sn_arena__frame_slab_alloc_zeroed(slab, len) }.into_result()
    }

    pub fn frame_slab_write_u8(
        slab: &mut SrxFrameSlab4096,
        slice: SrxFrameSlice,
        idx: u32,
        val: u8,
    ) -> Result<u32, u64> {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe { sn_arena__frame_slab_write_u8(slab, slice, idx, val) }.into_result()
    }

    pub fn frame_slab_read_u8(
        slab: &SrxFrameSlab4096,
        slice: SrxFrameSlice,
        idx: u32,
    ) -> Result<u8, u64> {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe { sn_arena__frame_slab_read_u8(slab, slice, idx) }.into_result()
    }

    pub fn frame_slab_reset(slab: &mut SrxFrameSlab4096) {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_arena__frame_slab_reset(slab);
        }
    }

    pub fn observer_table_new(workspace: u32) -> SrxObserverTable64 {
        // SAFETY: Pure value constructor matching `pn_seam.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_epoch__observer_table_new(workspace)
        }
    }

    pub fn observer_register(table: &mut SrxObserverTable64, pane: u32) -> Result<u64, u64> {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe { sn_epoch__observer_register(table, pane) }.into_result()
    }

    pub fn observer_is_live(table: &SrxObserverTable64, handle: u64) -> bool {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_epoch__observer_is_live(table, handle) != 0
        }
    }

    pub fn observer_invalidate_pane(table: &mut SrxObserverTable64, pane: u32) -> u32 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_epoch__observer_invalidate_pane(table, pane)
        }
    }

    pub fn observer_morph_workspace(table: &mut SrxObserverTable64, next_workspace: u32) -> u32 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_epoch__observer_morph_workspace(table, next_workspace)
        }
    }

    pub fn intent_ring_new() -> SrxIntentRing256 {
        // SAFETY: Pure value constructor matching `pn_seam.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_intent__intent_ring_new()
        }
    }

    pub fn intent_ring_len(ring: &SrxIntentRing256) -> u32 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_intent__intent_ring_len(ring)
        }
    }

    pub fn intent_ring_push(
        ring: &mut SrxIntentRing256,
        op_tag: u32,
        payload: u32,
    ) -> Result<u32, u64> {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe { sn_intent__intent_ring_push(ring, op_tag, payload) }.into_result()
    }

    pub fn intent_ring_begin_drain(ring: &mut SrxIntentRing256) -> Result<u32, u64> {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe { sn_intent__intent_ring_begin_drain(ring) }.into_result()
    }

    pub fn intent_ring_pop(ring: &mut SrxIntentRing256) -> Result<SrxIntentItem, u64> {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe { sn_intent__intent_ring_pop(ring) }.into_result()
    }

    pub fn intent_ring_finish_drain(ring: &mut SrxIntentRing256) -> u32 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_intent__intent_ring_finish_drain(ring)
        }
    }

    pub fn g11_ring_fifo_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_seam_g11_ring_fifo_verify()
        }
    }

    pub fn slab_rw_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_seam_slab_rw_verify()
        }
    }

    pub fn w4_morph_50_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_seam_w4_morph_50_verify()
        }
    }
}

/// Safe Rust wrappers over `wave3/pn_core` (`libprangri_wave3.a`).
#[cfg(feature = "link-wave3")]
pub mod core {
    use super::*;

    pub fn overlay_stack_new() -> SrxOverlayStack32 {
        // SAFETY: Pure value constructor matching `pn_core.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_overlay__overlay_stack_new()
        }
    }

    pub fn overlay_push(
        stack: &mut SrxOverlayStack32,
        id: u64,
        layer: u8,
        traps_focus: bool,
    ) -> Result<u32, u64> {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe { sn_overlay__overlay_push(stack, id, layer, u8::from(traps_focus)) }.into_result()
    }

    pub fn overlay_dismiss(stack: &mut SrxOverlayStack32, id: u64) -> Result<u32, u64> {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe { sn_overlay__overlay_dismiss(stack, id) }.into_result()
    }

    pub fn overlay_is_webview_occluded(stack: &SrxOverlayStack32) -> bool {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_overlay__overlay_is_webview_occluded(stack) != 0
        }
    }

    pub fn overlay_active_focus_owner(stack: &SrxOverlayStack32) -> Result<u64, u64> {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe { sn_overlay__overlay_active_focus_owner(stack) }.into_result()
    }

    pub fn signal_graph_new() -> SrxSignalGraph64 {
        // SAFETY: Pure value constructor matching `pn_core.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_signals__signal_graph_new()
        }
    }

    pub fn signal_live_for_owner(graph: &SrxSignalGraph64, owner: u32) -> u32 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_signals__signal_live_for_owner(graph, owner)
        }
    }

    pub fn signal_create(
        graph: &mut SrxSignalGraph64,
        owner: u32,
        initial: u64,
    ) -> Result<u32, u64> {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe { sn_signals__signal_create(graph, owner, initial) }.into_result()
    }

    pub fn signal_get(graph: &SrxSignalGraph64, id: u32) -> Result<u64, u64> {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe { sn_signals__signal_get(graph, id) }.into_result()
    }

    pub fn signal_add_dep(
        graph: &mut SrxSignalGraph64,
        derived: u32,
        dep: u32,
    ) -> Result<u32, u64> {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe { sn_signals__signal_add_dep(graph, derived, dep) }.into_result()
    }

    pub fn signal_set(graph: &mut SrxSignalGraph64, id: u32, value: u64) -> Result<u64, u64> {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe { sn_signals__signal_set(graph, id, value) }.into_result()
    }

    pub fn signal_dispose_owner(graph: &mut SrxSignalGraph64, owner: u32) -> u32 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_signals__signal_dispose_owner(graph, owner)
        }
    }

    pub fn tv_grid_new(cols: u8, rows: u8) -> Result<SrxTvGrid16, u64> {
        // SAFETY: Pure value constructor matching `pn_core.h`.
        #[allow(unsafe_code)]
        unsafe { sn_tv__tv_grid_new(cols, rows) }.into_result()
    }

    pub fn tv_grid_add_tile(
        grid: &mut SrxTvGrid16,
        id: u32,
        col: u8,
        row: u8,
        col_span: u8,
        row_span: u8,
    ) -> Result<u32, u64> {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe { sn_tv__tv_grid_add_tile(grid, id, col, row, col_span, row_span) }.into_result()
    }

    pub fn tv_grid_neighbor_idx(grid: &SrxTvGrid16, from_idx: u32, dir: u32) -> u32 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_tv__tv_grid_neighbor_idx(grid, from_idx, dir)
        }
    }

    pub fn tv_grid_scc_count(grid: &SrxTvGrid16) -> u32 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_tv__tv_grid_scc_count(grid)
        }
    }

    pub fn tv_grid_is_strongly_connected(grid: &SrxTvGrid16) -> bool {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_tv__tv_grid_is_strongly_connected(grid) != 0
        }
    }

    pub fn tv_grid_update_offline(grid: &mut SrxTvGrid16, offline_secs: u64) -> u32 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_tv__tv_grid_update_offline(grid, offline_secs)
        }
    }

    pub fn g12_signals_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_core_g12_signals_verify()
        }
    }

    pub fn inv_gui_08_overlay_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_core_inv_gui_08_overlay_verify()
        }
    }

    pub fn ver_surf_50_tv_scc_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_core_ver_surf_50_tv_scc_verify()
        }
    }
}
