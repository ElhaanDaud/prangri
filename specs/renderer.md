# Normative Specification: Prangri Scene Graph, StranglerSeam, and Surface Gates

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9
* **Cross-References:** [Specs Index](./README.md) | [Renderer Design](../design/renderer.md) | [GUI Audit](../design/gui.md) | [ADR-0001](../adr/0001-toolkit.md) | [Sharbh Surfaces Spec](https://github.com/SharbhDev/sharbh/blob/main/specs/surfaces.md)

This specification defines the normative toolkit boundary for Prangri (`pg`). It links the desktop `StranglerSeam`, software fallback rules, and SBC display artifacts.

---

## 1. Display Boundary (`StranglerSeam`)

* Headless ViewModels and `UiIntent` commands stay free of windowing, GPU, and OS dependencies.
* Desktop hosts paint retained dirty regions and never repaint untouched panes during typing.
* Idle tabs and dormant shells tick at `0 Hz`.

## 2. Benchmark Gates (`W1`–`W5`)

* `W1`: Cold start, warm frame, and `0 Hz` dormant tick check.
* `W2`: Four-pane keystroke isolation (`500` keystrokes, zero untouched repaints).
* `W3`: `100,000`-line PTY flood, `50`-file diff, and throttled `AccessKit` commits (`10–15 Hz`).
* `W4`: `10,000` mixed-script glyph frames, `50` workspace morph cycles, and zero child WebViews.
* `W5`: Single `srx-web` bundle (`<= 2.0 MiB` gzip) and `<= 1.5 s` `WebGPU` to `Canvas2D` failover (`v0.3.0`).

Full threshold tables live in [design/renderer.md](../design/renderer.md) and [Sharbh specs/surfaces.md](https://github.com/SharbhDev/sharbh/blob/main/specs/surfaces.md).

## 3. Low-Memory SBC Wing (`srx-sbc`)

* `probes/sbc/` holds the Wave 0 throwaway SBC probe (`main.sn`, `main.c`).
* `wave2/sbc/` holds the Wave 2 KMS/DRM parity core (`sbc.sn`, `abi/sbc.h`, `sbc_harness.c`).
* At startup, `srx-sbc` probes `DRM_FORMAT_C8` plus `GAMMA_LUT` and falls back to double-buffered `RGB565`.
* `abi/sbc.h` freezes the `ModuleSeam` C11 header with zero `cbindgen` usage.

## 4. Headless `StranglerSeam` Host (`crates/pg-seam`)

* `src/intent.rs`: bounded `IntentQueue` (`MAX_INTENT_QUEUE = 256`) rejecting re-entrant drains (`G11`).
* `src/arena.rs`: `FrameArena` (reset to `0` per frame), `PaneEpochArena` (`0` leaked observers across `50` morphs), and bounded LRU `AtlasSlab` (`W4`).
* `src/host.rs`: `RenderGuard` (`BufferRev` freeze during IME preedit, `0` periodic idle timers) and `SeamHost`.
