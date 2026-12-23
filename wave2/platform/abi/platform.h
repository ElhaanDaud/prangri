#ifndef SRX_ABI_PLATFORM_H
#define SRX_ABI_PLATFORM_H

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

enum srx_ShmStatus {
    SRX_SHMSTATUS_SHMOK = 0u,
    SRX_SHMSTATUS_SHMINVALIDMAGIC = 1u,
    SRX_SHMSTATUS_SHMUNSUPPORTEDVERSION = 2u,
    SRX_SHMSTATUS_SHMSIZEMISMATCH = 3u,
    SRX_SHMSTATUS_SHMTORNRETRY = 4u,
    SRX_SHMSTATUS_SHMSEQLOCKEXHAUSTED = 5u,
    SRX_SHMSTATUS_SHMCHECKSUMMISMATCH = 6u
};

enum srx_ClipboardStatus {
    SRX_CLIPBOARDSTATUS_CLIPOK = 0u,
    SRX_CLIPBOARDSTATUS_CLIPOVERSIZEDOREMPTY = 1u,
    SRX_CLIPBOARDSTATUS_CLIPCONTROLINJECTION = 2u,
    SRX_CLIPBOARDSTATUS_CLIPBLOCKEDMIME = 3u,
    SRX_CLIPBOARDSTATUS_CLIPMAGICMISMATCH = 4u
};

enum srx_ClipboardImageMime {
    SRX_CLIPBOARDIMAGEMIME_MIMEUNKNOWN = 0u,
    SRX_CLIPBOARDIMAGEMIME_MIMEPNG = 1u,
    SRX_CLIPBOARDIMAGEMIME_MIMEJPEG = 2u,
    SRX_CLIPBOARDIMAGEMIME_MIMEWEBP = 3u,
    SRX_CLIPBOARDIMAGEMIME_MIMESVGBLOCKED = 4u
};

enum srx_KeyContextKind {
    SRX_KEYCONTEXTKIND_CTXGLOBAL = 0u,
    SRX_KEYCONTEXTKIND_CTXEDITOR = 1u,
    SRX_KEYCONTEXTKIND_CTXTERMINAL = 2u,
    SRX_KEYCONTEXTKIND_CTXSAFETYMODAL = 3u
};

enum srx_KeyCodeKind {
    SRX_KEYCODEKIND_KEYOTHER = 0u,
    SRX_KEYCODEKIND_KEYTAB = 1u,
    SRX_KEYCODEKIND_KEYBACKTAB = 2u,
    SRX_KEYCODEKIND_KEYENTER = 3u,
    SRX_KEYCODEKIND_KEYESCAPE = 4u,
    SRX_KEYCODEKIND_KEYCHARB = 5u,
    SRX_KEYCODEKIND_KEYCHARM = 6u,
    SRX_KEYCODEKIND_KEYCHARP = 7u
};

enum srx_KeyActionKind {
    SRX_KEYACTIONKIND_ACTIONNONE = 0u,
    SRX_KEYACTIONKIND_ACTIONFOCUSNEXT = 1u,
    SRX_KEYACTIONKIND_ACTIONFOCUSPREV = 2u,
    SRX_KEYACTIONKIND_ACTIONTOGGLERAIL = 3u,
    SRX_KEYACTIONKIND_ACTIONMORPHWORKSPACE = 4u,
    SRX_KEYACTIONKIND_ACTIONOPENCOMMANDPALETTE = 5u,
    SRX_KEYACTIONKIND_ACTIONDISMISSOVERLAY = 6u,
    SRX_KEYACTIONKIND_ACTIONCONFIRMSAFETYMODAL = 7u
};

enum srx_UiStateStatus {
    SRX_UISTATESTATUS_UISTATEOK = 0u,
    SRX_UISTATESTATUS_UISTATEUNSUPPORTEDVERSION = 1u,
    SRX_UISTATESTATUS_UISTATEINVALIDMODE = 2u,
    SRX_UISTATESTATUS_UISTATERATIOOUTOFRANGE = 3u
};

typedef struct srx_PackedViewportHeaderPod {
    uint32_t magic;
    uint16_t version;
    uint16_t cols;
    uint16_t rows;
    uint16_t pad0;
    uint32_t pad1;
    uint64_t generation;
    uint64_t payload_len;
    uint64_t fnv1a64;
} srx_PackedViewportHeaderPod_t;
_Static_assert(sizeof(srx_PackedViewportHeaderPod_t) == 40u, "srx_PackedViewportHeaderPod_t size");
_Static_assert(offsetof(srx_PackedViewportHeaderPod_t, magic) == 0u, "srx_PackedViewportHeaderPod_t.magic");
_Static_assert(offsetof(srx_PackedViewportHeaderPod_t, version) == 4u, "srx_PackedViewportHeaderPod_t.version");
_Static_assert(offsetof(srx_PackedViewportHeaderPod_t, cols) == 6u, "srx_PackedViewportHeaderPod_t.cols");
_Static_assert(offsetof(srx_PackedViewportHeaderPod_t, rows) == 8u, "srx_PackedViewportHeaderPod_t.rows");
_Static_assert(offsetof(srx_PackedViewportHeaderPod_t, pad0) == 10u, "srx_PackedViewportHeaderPod_t.pad0");
_Static_assert(offsetof(srx_PackedViewportHeaderPod_t, pad1) == 12u, "srx_PackedViewportHeaderPod_t.pad1");
_Static_assert(offsetof(srx_PackedViewportHeaderPod_t, generation) == 16u, "srx_PackedViewportHeaderPod_t.generation");
_Static_assert(offsetof(srx_PackedViewportHeaderPod_t, payload_len) == 24u, "srx_PackedViewportHeaderPod_t.payload_len");
_Static_assert(offsetof(srx_PackedViewportHeaderPod_t, fnv1a64) == 32u, "srx_PackedViewportHeaderPod_t.fnv1a64");

typedef struct srx_SeqlockReaderState {
    uint8_t has_last_good;
    uint8_t pad0;
    uint16_t pad1;
    uint32_t consecutive_retries;
    uint64_t last_good_generation;
    uint64_t last_good_fnv1a64;
    uint64_t dropped_stale_frames;
} srx_SeqlockReaderState_t;
_Static_assert(sizeof(srx_SeqlockReaderState_t) == 32u, "srx_SeqlockReaderState_t size");
_Static_assert(offsetof(srx_SeqlockReaderState_t, has_last_good) == 0u, "srx_SeqlockReaderState_t.has_last_good");
_Static_assert(offsetof(srx_SeqlockReaderState_t, pad0) == 1u, "srx_SeqlockReaderState_t.pad0");
_Static_assert(offsetof(srx_SeqlockReaderState_t, pad1) == 2u, "srx_SeqlockReaderState_t.pad1");
_Static_assert(offsetof(srx_SeqlockReaderState_t, consecutive_retries) == 4u, "srx_SeqlockReaderState_t.consecutive_retries");
_Static_assert(offsetof(srx_SeqlockReaderState_t, last_good_generation) == 8u, "srx_SeqlockReaderState_t.last_good_generation");
_Static_assert(offsetof(srx_SeqlockReaderState_t, last_good_fnv1a64) == 16u, "srx_SeqlockReaderState_t.last_good_fnv1a64");
_Static_assert(offsetof(srx_SeqlockReaderState_t, dropped_stale_frames) == 24u, "srx_SeqlockReaderState_t.dropped_stale_frames");

typedef struct srx_SeqlockStepResult {
    srx_SeqlockReaderState_t state;
    uint32_t status;
    uint32_t pad0;
} srx_SeqlockStepResult_t;
_Static_assert(sizeof(srx_SeqlockStepResult_t) == 40u, "srx_SeqlockStepResult_t size");
_Static_assert(offsetof(srx_SeqlockStepResult_t, state) == 0u, "srx_SeqlockStepResult_t.state");
_Static_assert(offsetof(srx_SeqlockStepResult_t, status) == 32u, "srx_SeqlockStepResult_t.status");
_Static_assert(offsetof(srx_SeqlockStepResult_t, pad0) == 36u, "srx_SeqlockStepResult_t.pad0");

typedef struct srx_KeyChordPod {
    uint32_t key;
    uint8_t ctrl;
    uint8_t alt;
    uint8_t shift;
    uint8_t meta;
} srx_KeyChordPod_t;
_Static_assert(sizeof(srx_KeyChordPod_t) == 8u, "srx_KeyChordPod_t size");
_Static_assert(offsetof(srx_KeyChordPod_t, key) == 0u, "srx_KeyChordPod_t.key");
_Static_assert(offsetof(srx_KeyChordPod_t, ctrl) == 4u, "srx_KeyChordPod_t.ctrl");
_Static_assert(offsetof(srx_KeyChordPod_t, alt) == 5u, "srx_KeyChordPod_t.alt");
_Static_assert(offsetof(srx_KeyChordPod_t, shift) == 6u, "srx_KeyChordPod_t.shift");
_Static_assert(offsetof(srx_KeyChordPod_t, meta) == 7u, "srx_KeyChordPod_t.meta");

typedef struct srx_TelemetryRateState {
    uint32_t device_lost_seen;
    uint32_t recorded_count;
    uint32_t dropped_count;
    uint32_t pad0;
    uint64_t last_recorded_ms;
} srx_TelemetryRateState_t;
_Static_assert(sizeof(srx_TelemetryRateState_t) == 24u, "srx_TelemetryRateState_t size");
_Static_assert(offsetof(srx_TelemetryRateState_t, device_lost_seen) == 0u, "srx_TelemetryRateState_t.device_lost_seen");
_Static_assert(offsetof(srx_TelemetryRateState_t, recorded_count) == 4u, "srx_TelemetryRateState_t.recorded_count");
_Static_assert(offsetof(srx_TelemetryRateState_t, dropped_count) == 8u, "srx_TelemetryRateState_t.dropped_count");
_Static_assert(offsetof(srx_TelemetryRateState_t, pad0) == 12u, "srx_TelemetryRateState_t.pad0");
_Static_assert(offsetof(srx_TelemetryRateState_t, last_recorded_ms) == 16u, "srx_TelemetryRateState_t.last_recorded_ms");

typedef struct srx_TelemetryDecision {
    srx_TelemetryRateState_t state;
    uint8_t accepted;
    uint8_t pad0;
    uint16_t pad1;
    uint32_t pad2;
} srx_TelemetryDecision_t;
_Static_assert(sizeof(srx_TelemetryDecision_t) == 32u, "srx_TelemetryDecision_t size");
_Static_assert(offsetof(srx_TelemetryDecision_t, state) == 0u, "srx_TelemetryDecision_t.state");
_Static_assert(offsetof(srx_TelemetryDecision_t, accepted) == 24u, "srx_TelemetryDecision_t.accepted");
_Static_assert(offsetof(srx_TelemetryDecision_t, pad0) == 25u, "srx_TelemetryDecision_t.pad0");
_Static_assert(offsetof(srx_TelemetryDecision_t, pad1) == 26u, "srx_TelemetryDecision_t.pad1");
_Static_assert(offsetof(srx_TelemetryDecision_t, pad2) == 28u, "srx_TelemetryDecision_t.pad2");

srx_SeqlockReaderState_t sn_shm_reader_init(void);
uint64_t sn_shm_viewport_header_fnv1a64(uint16_t sn_v_cols, uint16_t sn_v_rows);
srx_SeqlockStepResult_t sn_shm_validate_sample(srx_SeqlockReaderState_t sn_v_st, srx_PackedViewportHeaderPod_t sn_v_hdr, uint64_t sn_v_gen_before, uint64_t sn_v_gen_after, uint64_t sn_v_expected_mapping_bytes, uint64_t sn_v_computed_fnv1a64);
uint32_t sn_clip_check_text_byte(uint8_t sn_v_byte);
uint32_t sn_clip_check_text_len(uint64_t sn_v_len);
uint32_t sn_clip_check_image_header(uint32_t sn_v_mime, uint64_t sn_v_len, uint32_t sn_v_magic_be0, uint32_t sn_v_magic_be1, uint32_t sn_v_magic_be2);
uint32_t sn_keymap_resolve_default(uint32_t sn_v_context, srx_KeyChordPod_t sn_v_chord);
uint32_t sn_ui_state_validate_header(uint32_t sn_v_schema_ver, uint32_t sn_v_mode, uint32_t sn_v_ratio_bps);
srx_TelemetryRateState_t sn_telemetry_init(void);
srx_TelemetryDecision_t sn_telemetry_record_device_lost(srx_TelemetryRateState_t sn_v_st, uint64_t sn_v_now_ms);

#endif /* SRX_ABI_PLATFORM_H */
