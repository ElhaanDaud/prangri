#ifndef SRX_ABI_TEXT_H
#define SRX_ABI_TEXT_H

#include <stddef.h>
#include <stdint.h>

#define SRX_ABI_VERSION 1u

typedef struct srx_slice {
    uint32_t arena_id;
    uint32_t offset;
    uint32_t len;
    uint32_t reserved;
} srx_slice_t;
_Static_assert(sizeof(srx_slice_t) == 16u, "srx_slice_t size");
_Static_assert(offsetof(srx_slice_t, offset) == 4u, "srx_slice_t offset");

enum srx_LinePathKind {
    SRX_LINEPATHKIND_PATHMONOSPACEGLYPHGRID = 0u,
    SRX_LINEPATHKIND_PATHSHAPEDCOMPLEX = 1u
};

typedef struct srx_CellWrapState {
    uint32_t line_start_byte;
    uint32_t col_used;
    uint32_t wraps_emitted;
    uint32_t pad0;
} srx_CellWrapState_t;
_Static_assert(sizeof(srx_CellWrapState_t) == 16u, "srx_CellWrapState_t size");
_Static_assert(offsetof(srx_CellWrapState_t, line_start_byte) == 0u, "srx_CellWrapState_t.line_start_byte");
_Static_assert(offsetof(srx_CellWrapState_t, col_used) == 4u, "srx_CellWrapState_t.col_used");
_Static_assert(offsetof(srx_CellWrapState_t, wraps_emitted) == 8u, "srx_CellWrapState_t.wraps_emitted");
_Static_assert(offsetof(srx_CellWrapState_t, pad0) == 12u, "srx_CellWrapState_t.pad0");

typedef struct srx_CellWrapStepResult {
    srx_CellWrapState_t state;
    uint32_t emit_end_byte;
    uint8_t wrapped;
    uint8_t pad0;
    uint16_t pad1;
} srx_CellWrapStepResult_t;
_Static_assert(sizeof(srx_CellWrapStepResult_t) == 24u, "srx_CellWrapStepResult_t size");
_Static_assert(offsetof(srx_CellWrapStepResult_t, state) == 0u, "srx_CellWrapStepResult_t.state");
_Static_assert(offsetof(srx_CellWrapStepResult_t, emit_end_byte) == 16u, "srx_CellWrapStepResult_t.emit_end_byte");
_Static_assert(offsetof(srx_CellWrapStepResult_t, wrapped) == 20u, "srx_CellWrapStepResult_t.wrapped");
_Static_assert(offsetof(srx_CellWrapStepResult_t, pad0) == 21u, "srx_CellWrapStepResult_t.pad0");
_Static_assert(offsetof(srx_CellWrapStepResult_t, pad1) == 22u, "srx_CellWrapStepResult_t.pad1");

typedef struct srx_LineYLookupPod {
    uint8_t found;
    uint8_t pad0;
    uint16_t pad1;
    uint32_t line_idx;
    uint32_t offset_in_line_px;
    uint32_t pad2;
} srx_LineYLookupPod_t;
_Static_assert(sizeof(srx_LineYLookupPod_t) == 16u, "srx_LineYLookupPod_t size");
_Static_assert(offsetof(srx_LineYLookupPod_t, found) == 0u, "srx_LineYLookupPod_t.found");
_Static_assert(offsetof(srx_LineYLookupPod_t, pad0) == 1u, "srx_LineYLookupPod_t.pad0");
_Static_assert(offsetof(srx_LineYLookupPod_t, pad1) == 2u, "srx_LineYLookupPod_t.pad1");
_Static_assert(offsetof(srx_LineYLookupPod_t, line_idx) == 4u, "srx_LineYLookupPod_t.line_idx");
_Static_assert(offsetof(srx_LineYLookupPod_t, offset_in_line_px) == 8u, "srx_LineYLookupPod_t.offset_in_line_px");
_Static_assert(offsetof(srx_LineYLookupPod_t, pad2) == 12u, "srx_LineYLookupPod_t.pad2");

typedef struct srx_VisibleRangePod {
    uint32_t start_line;
    uint32_t end_line;
} srx_VisibleRangePod_t;
_Static_assert(sizeof(srx_VisibleRangePod_t) == 8u, "srx_VisibleRangePod_t size");
_Static_assert(offsetof(srx_VisibleRangePod_t, start_line) == 0u, "srx_VisibleRangePod_t.start_line");
_Static_assert(offsetof(srx_VisibleRangePod_t, end_line) == 4u, "srx_VisibleRangePod_t.end_line");

uint8_t sn_text_is_complex_codepoint(uint32_t sn_v_cp);
uint32_t sn_text_display_cell_width(uint32_t sn_v_cp);
uint32_t sn_text_utf16_len(uint32_t sn_v_cp);
uint32_t sn_text_utf8_len(uint32_t sn_v_cp);
uint8_t sn_text_is_utf8_cont(uint8_t sn_v_b);
srx_CellWrapState_t sn_text_wrap_init(void);
srx_CellWrapStepResult_t sn_text_wrap_step(srx_CellWrapState_t sn_v_st, uint32_t sn_v_cp, uint32_t sn_v_byte_idx, uint32_t sn_v_max_cols);
srx_LineYLookupPod_t sn_text_height_uniform_line_at_y(uint32_t sn_v_line_count, uint32_t sn_v_line_height_px, uint32_t sn_v_y_px);
srx_VisibleRangePod_t sn_text_height_uniform_visible_range(uint32_t sn_v_line_count, uint32_t sn_v_line_height_px, uint32_t sn_v_scroll_y_px, uint32_t sn_v_viewport_h_px);

#endif /* SRX_ABI_TEXT_H */
