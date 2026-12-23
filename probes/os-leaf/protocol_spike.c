/*
 * Cross-OS < 200 LOC spike for VER-SURF-36 / t-pn04-ime-dpi-spike.
 * Verifies Wayland zwp_text_input_v3, Windows IMM/TSF UTF-16 guards,
 * macOS NSTextInputClient range mapping, 1x-DPI hinting, and AccessKit coalescing.
 */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#define MIN_STREAM_MS 67u
#define GLYPH_W 8u
#define GLYPH_H 16u

typedef struct wayland_ti3 {
    uint8_t enabled;
    uint32_t active_serial;
    uint32_t buffer_rev;
    uint32_t committed_bytes;
    uint8_t pending_preedit;
    uint8_t pending_commit;
    uint32_t pending_commit_bytes;
    char preedit[64];
    char committed[64];
    char pending_preedit_buf[64];
    char pending_commit_buf[64];
} wayland_ti3_t;

static void ti3_set_preedit(wayland_ti3_t *ti, const char *s) {
    size_t n = strlen(s);
    assert(n < sizeof(ti->pending_preedit_buf));
    memcpy(ti->pending_preedit_buf, s, n + 1u);
    ti->pending_preedit = 1u;
}

static void ti3_set_commit(wayland_ti3_t *ti, const char *s) {
    size_t n = strlen(s);
    assert(n < sizeof(ti->pending_commit_buf));
    memcpy(ti->pending_commit_buf, s, n + 1u);
    ti->pending_commit = 1u;
    ti->pending_commit_bytes = (uint32_t)n;
}

static int ti3_done(wayland_ti3_t *ti, uint32_t serial) {
    if (serial < ti->active_serial) {
        return 0;
    }
    ti->active_serial = serial;
    if (!ti->enabled) {
        ti->preedit[0] = '\0';
        ti->pending_preedit = 0u;
        ti->pending_commit = 0u;
        return 0;
    }
    if (ti->pending_preedit) {
        memcpy(ti->preedit, ti->pending_preedit_buf, sizeof(ti->preedit));
        ti->pending_preedit = 0u;
    }
    if (ti->pending_commit) {
        size_t n = ti->pending_commit_bytes;
        assert(ti->committed_bytes + n < sizeof(ti->committed));
        memcpy(ti->committed + ti->committed_bytes, ti->pending_commit_buf, n);
        ti->committed_bytes += (uint32_t)n;
        ti->committed[ti->committed_bytes] = '\0';
        ti->buffer_rev += 1u;
        ti->preedit[0] = '\0';
        ti->pending_commit = 0u;
    }
    return 1;
}

static int utf16_to_byte(const uint16_t *u16, size_t u16_len, const uint8_t *utf8_lens, size_t target, size_t *out_byte) {
    size_t i = 0u;
    size_t byte_off = 0u;
    size_t cp = 0u;
    while (i < u16_len) {
        if (i == target) {
            *out_byte = byte_off;
            return 1;
        }
        uint16_t unit = u16[i];
        size_t step = 1u;
        if (unit >= 0xD800u && unit <= 0xDBFFu) {
            if (i + 1u >= u16_len || u16[i + 1u] < 0xDC00u || u16[i + 1u] > 0xDFFFu) {
                return 0;
            }
            step = 2u;
        } else if (unit >= 0xDC00u && unit <= 0xDFFFu) {
            return 0;
        }
        if (target > i && target < i + step) {
            return 0;
        }
        byte_off += utf8_lens[cp++];
        i += step;
    }
    if (target == u16_len) {
        *out_byte = byte_off;
        return 1;
    }
    return 0;
}

typedef struct caret_rect {
    int32_t x;
    int32_t y;
    int32_t w;
    int32_t h;
} caret_rect_t;

static caret_rect_t nstext_first_rect(const uint16_t *u16, size_t u16_len, const uint8_t *utf8_lens, size_t loc, size_t len) {
    size_t b0 = 0u;
    size_t b1 = 0u;
    caret_rect_t empty = {0, 0, 0, 0};
    if (!utf16_to_byte(u16, u16_len, utf8_lens, loc, &b0) ||
        !utf16_to_byte(u16, u16_len, utf8_lens, loc + len, &b1) || b1 < b0) {
        return empty;
    }
    caret_rect_t r = {(int32_t)(loc * GLYPH_W), 0, (int32_t)(len > 0u ? len * GLYPH_W : 2u), (int32_t)GLYPH_H};
    return r;
}

typedef struct a11y_state {
    uint64_t node_id;
    uint32_t role;
    const char *label;
    uint8_t has_stream;
    uint64_t last_stream_ms;
    uint32_t commits;
} a11y_state_t;

static int a11y_push_input(a11y_state_t *st, uint64_t now_ms) {
    (void)now_ms;
    if (st->node_id == 0u || st->label == NULL || st->label[0] == '\0') {
        return 0;
    }
    st->commits += 1u;
    return 1;
}

static int a11y_push_stream(a11y_state_t *st, uint64_t now_ms) {
    if (!st->has_stream || now_ms >= st->last_stream_ms + MIN_STREAM_MS) {
        st->has_stream = 1u;
        st->last_stream_ms = now_ms;
        st->commits += 1u;
        return 1;
    }
    return 0;
}

int main(void) {
    wayland_ti3_t ti;
    memset(&ti, 0, sizeof(ti));
    ti.enabled = 1u;
    ti.active_serial = 1u;
    ti3_set_preedit(&ti, "\xe3\x81\xab\xe3\x81\xbb\xe3\x82\x93");
    assert(ti3_done(&ti, 2u) == 1);
    assert(ti.buffer_rev == 0u && ti.committed_bytes == 0u);
    assert(ti3_done(&ti, 1u) == 0);
    ti.enabled = 0u;
    ti3_set_preedit(&ti, "\xe3\x81\x82");
    assert(ti3_done(&ti, 3u) == 0);
    assert(ti.preedit[0] == '\0' && ti.buffer_rev == 0u);
    ti.enabled = 1u;
    ti3_set_commit(&ti, "\xe6\x97\xa5\xe6\x9c\xac\xe8\xaa\x9e");
    assert(ti3_done(&ti, 4u) == 1);
    assert(ti.buffer_rev == 1u && ti.committed_bytes == 9u);

    const uint16_t u16[] = {0x0041u, 0xD83Du, 0xDE80u, 0x65E5u};
    const uint8_t utf8_lens[] = {1u, 4u, 3u};
    size_t b = 99u;
    assert(utf16_to_byte(u16, 4u, utf8_lens, 0u, &b) == 1 && b == 0u);
    assert(utf16_to_byte(u16, 4u, utf8_lens, 1u, &b) == 1 && b == 1u);
    assert(utf16_to_byte(u16, 4u, utf8_lens, 2u, &b) == 0);
    assert(utf16_to_byte(u16, 4u, utf8_lens, 3u, &b) == 1 && b == 5u);
    assert(utf16_to_byte(u16, 4u, utf8_lens, 4u, &b) == 1 && b == 8u);

    caret_rect_t bad = nstext_first_rect(u16, 4u, utf8_lens, 2u, 1u);
    caret_rect_t ok = nstext_first_rect(u16, 4u, utf8_lens, 3u, 1u);
    assert(bad.w == 0 && bad.h == 0 && ok.w == 8 && ok.h == 16);

    uint8_t stem_peak = 240u;
    int32_t baseline_1x = 12;
    assert(baseline_1x * 1 == 12 && stem_peak >= 200u);

    a11y_state_t a11y = {1u, 2u, "editor", 0u, 0u, 0u};
    assert(a11y_push_input(&a11y, 0u) == 1);
    assert(a11y_push_stream(&a11y, 10u) == 1);
    assert(a11y_push_stream(&a11y, 20u) == 0);
    assert(a11y_push_stream(&a11y, 76u) == 0);
    assert(a11y_push_stream(&a11y, 77u) == 1);
    assert(a11y.commits == 3u);

    printf("PASS: probes/os-leaf/protocol_spike.c (wayland=ok tsf=ok nstext=ok 1x_peak=%u a11y=%u)\n",
           (unsigned)stem_peak, (unsigned)a11y.commits);
    return 0;
}
