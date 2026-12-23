# Prangri Specifications

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

This directory stores normative specifications for the scene graph, GPU compositor, layout engine, accessibility tree, and Safety Capsules.

| Specification | Status | Contents |
| :--- | :--- | :--- |
| [renderer.md](./renderer.md) | Normative | `StranglerSeam` boundary, `W1`–`W5` gates, and `srx-sbc` display seam. |
| [sbc.md](./sbc.md) | Normative | `probes/sbc` budget, `wave2/sbc/abi/sbc.h` layout, `RGB565`/`C8` rules, and swapchain contract. |
| [abi.md](./abi.md) | Normative | `SRX_ABI_VERSION`, `srx_slice_t` flat-slab layout, `wave2/{sbc,runtime,layout}` headers, and `pg-ffi` boundary. |
| [seam.md](./seam.md) | Normative | `IntentQueue`, `FrameArena`, `PaneEpochArena`, rollback switch, and `gpui` graduation gate. |
| [web.md](./web.md) | Normative | Zero-`wgpu` `pg-web` CSP/failover contracts and `10-foot` TV Tarjan SCC / OLED shift rules. |
