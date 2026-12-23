#include <stdio.h>
#include "pn_widgets.h"

int main(void) {
    /* Self-verifying Shulni package entry points */
    if (sn_widgets_viewport_verify() != 1u) {
        fprintf(stderr, "widgets_viewport_verify failed\n");
        return 1;
    }
    if (sn_widgets_diff_verify() != 1u) {
        fprintf(stderr, "widgets_diff_verify failed\n");
        return 1;
    }
    if (sn_widgets_palette_verify() != 1u) {
        fprintf(stderr, "widgets_palette_verify failed\n");
        return 1;
    }

    /* Direct C11 host calls on VirtualViewport128 */
    srx_viewport__VirtualViewport128_t vp = sn_viewport__viewport_new(50u);
    for (uint32_t i = 0u; i < 10u; i++) {
        uint32_t h = (i % 2u == 0u) ? 20u : 10u;
        if (sn_viewport__viewport_push_line(&vp, h) == 0u) {
            fprintf(stderr, "viewport_push_line failed\n");
            return 1;
        }
    }
    if (sn_viewport__viewport_total_height(&vp) != 150u ||
        sn_viewport__viewport_max_scroll(&vp) != 100u) {
        fprintf(stderr, "viewport totals mismatch\n");
        return 1;
    }
    if (sn_viewport__viewport_scroll_by(&vp, 40) != 40u) {
        fprintf(stderr, "viewport scroll_by mismatch\n");
        return 1;
    }
    srx_viewport__VisibleRange_t vr = sn_viewport__viewport_visible_range(&vp);
    if (vr.start_line != 2u || vr.end_line != 6u) {
        fprintf(stderr, "viewport visible_range mismatch: [%u, %u)\n", vr.start_line, vr.end_line);
        return 1;
    }
    srx_viewport__ThumbRect_t th = sn_viewport__viewport_scrollbar_thumb(&vp, 10, 20, 400u, 50u);
    if (th.visible == 0u || th.bar_x != 404 || th.thumb_h < 16u) {
        fprintf(stderr, "viewport scrollbar thumb mismatch\n");
        return 1;
    }

    /* Direct C11 host calls on UnifiedDiff64 */
    srx_diff__UnifiedDiff64_t diff = sn_diff__diff_new();
    sn_diff__diff_push_line(&diff, 3u);
    sn_diff__diff_push_line(&diff, 2u);
    sn_diff__diff_push_line(&diff, 1u);
    sn_diff__diff_push_line(&diff, 1u);
    srx_diff__DiffSummary_t sum = sn_diff__diff_summary(&diff);
    if (sum.hunks != 1u || sum.deletions != 1u || sum.additions != 2u || sum.context_lines != 0u) {
        fprintf(stderr, "diff summary mismatch\n");
        return 1;
    }
    if (sn_diff__diff_sigil(1u) != (uint8_t)'+' ||
        sn_diff__diff_sigil(2u) != (uint8_t)'-' ||
        sn_diff__diff_sigil(3u) != (uint8_t)'@' ||
        sn_diff__diff_sigil(0u) != (uint8_t)' ') {
        fprintf(stderr, "diff sigil mismatch\n");
        return 1;
    }

    /* Direct C11 host calls on Palette32 */
    srx_palette__Palette32_t pal = sn_palette__palette_new(5u);
    uint32_t a = sn_palette__palette_push_empty_item(&pal);
    const char *la = "git_open";
    for (uint32_t i = 0u; la[i] != '\0'; i++) {
        sn_palette__palette_append_label_byte(&pal, a, (uint8_t)la[i]);
    }
    uint32_t b = sn_palette__palette_push_empty_item(&pal);
    const char *lb = "go_top";
    for (uint32_t i = 0u; lb[i] != '\0'; i++) {
        sn_palette__palette_append_label_byte(&pal, b, (uint8_t)lb[i]);
    }
    /* "git_open" scores 47 (+10+15 at 0, +10+12 after '_') vs "go_top" 43 (+10+15 at 0, +10+8 consecutive). */
    srx_arr_u8_16_t q = {{'g', 'o', 0u}};
    if (sn_palette__palette_filter(&pal, q, 2u) != 2u ||
        sn_palette__palette_selected_item(&pal) != a) {
        fprintf(stderr, "palette filter ranking mismatch\n");
        return 1;
    }
    if (sn_palette__palette_move_down(&pal) != 1u ||
        sn_palette__palette_selected_item(&pal) != b) {
        fprintf(stderr, "palette move_down mismatch\n");
        return 1;
    }

    printf("OK wave3/pn_widgets C11 UBSan parity passed\n");
    return 0;
}
