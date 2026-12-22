# Prangri Pre-v0.1.0 Feature Freeze and Anti-Features

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Frozen (`v0.0.1` Baseline)
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-22
* **References:** [Features Index](./README.md) | [YAML Ledger](./ledger.yaml) | [Plan Backlog](../plan/README.md)

This ledger freezes the `32` committed Prangri features (`PG-F-001`–`PG-F-032`) and `10` permanently refused anti-features (`PG-AF-001`–`PG-AF-010`). Changes require an ADR in [adr/README.md](../adr/README.md).

## 1. Frozen Features (`PG-F-001`–`PG-F-032`)

| ID | Feature | Owner | Wave | Status |
| :--- | :--- | :--- | :--- | :--- |
| `PG-F-001` | Bounded non-reentrant `IntentQueue` (`MAX = 256`) | `pg-seam` | `0.0.1` | `done` |
| `PG-F-002` | Resettable `FrameArena` and `PaneEpochArena` | `pg-seam` | `0.0.1` | `done` |
| `PG-F-003` | Bounded LRU `AtlasSlab` cache | `pg-seam` | `0.0.1` | `done` |
| `PG-F-004` | `RenderGuard` with `BufferRev` IME freeze | `pg-seam` | `0.0.1` | `done` |
| `PG-F-005` | Closed 10-primitive `SrxDisplayList` IR | `pg-core` | `0.0.1` | `done` |
| `PG-F-006` | Band 2 `OverlayDispatcher` (`INV-GUI-08`) | `pg-core` | `0.0.1` | `done` |
| `PG-F-007` | `NormalizedTileGrid` with Tarjan SCC (`VER-SURF-50`) | `pg-core` | `0.0.1` | `done` |
| `PG-F-008` | `A11yCoalescer` (`0 ms` input, `<= 15 Hz` stream) | `pg-core` | `0.0.1` | `done` |
| `PG-F-009` | `RingTelemetrySink` with `K-INV-12` scrub | `pg-core` | `0.0.1` | `done` |
| `PG-F-010` | Integer Flex/Split `LayoutTree` (`MAX = 10,000`) | `pg-layout` | `0.0.1` | `done` |
| `PG-F-011` | Cycle-breaking reactive `SignalGraph` | `pg-layout` | `0.0.1` | `done` |
| `PG-F-012` | Typed `Byte`/`Char`/`Utf16` offsets & `HeightIndex` | `pg-layout` | `0.0.1` | `done` |
| `PG-F-013` | Clipboard quarantine (`INV-GUI-02`, no `SVG`) | `pg-platform` | `0.0.1` | `done` |
| `PG-F-014` | `PROT_READ` SHM seqlock (`MAX_RETRIES = 4`) | `pg-platform` | `0.0.1` | `done` |
| `PG-F-015` | Atomic `UiStateStore` with `.bak` rotation | `pg-platform` | `0.0.1` | `done` |
| `PG-F-016` | CUJ 2 `GpuRecoveryController` (`3`-in-`60 s`) | `pg-platform` | `0.0.1` | `done` |
| `PG-F-017` | Context-scoped `KeybindingResolver` modal trap | `pg-platform` | `0.0.1` | `done` |
| `PG-F-018` | 3-band `SoftwareCompositor` & LRU `VectorTileCache` | `pg-render` | `0.0.1` | `done` |
| `PG-F-019` | Demand-driven `FramePacer` (`0 Hz` dormant) | `pg-render` | `0.0.1` | `done` |
| `PG-F-020` | `WebGpuFailoverMachine` (`<= 1.5 s` latch) | `pg-render` | `0.0.1` | `done` |
| `PG-F-021` | Clean-room `8x16` monochrome font ROM (`95` ASCII + box) | `pg-sbc` | `0.0.1` | `done` |
| `PG-F-022` | `DirtyGrid` + `1,000`-frame ping-pong swapchain (`G13`) | `pg-sbc` | `0.0.1` | `done` |
| `PG-F-023` | `44`-state `RGB565`/`C8` WCAG/CVD audit (`G13`) | `pg-sbc` | `0.0.1` | `done` |
| `PG-F-024` | Wave 2 `sbc.sn` + tracked `abi/sbc.h` (`G16`) | `wave2/sbc` | `0.0.1` | `done` |
| `PG-F-025` | Zero-`wgpu` `GLYPH_GRID_WGSL` + `Canvas2dBackend` | `pg-web` | `0.0.1` | `done` |
| `PG-F-026` | DOM IME/ARIA/find bridge & `VER-SURF-67` CSP | `pg-web` | `0.0.1` | `done` |
| `PG-F-027` | `VirtualViewport`, `CodeEditorWidget`, `UnifiedDiffWidget` | `pg-widgets` | `0.0.1` | `done` |
| `PG-F-028` | `CommandPaletteWidget`, `SafetyCapsuleCard`, `TileWallboardWidget` | `pg-widgets` | `0.0.1` | `done` |
| `PG-F-029` | Binary `P6` PPM decoder, `pixeldiff`, heatmap, swatch sheets | `pg-diff` | `0.0.1` | `done` |
| `PG-F-030` | `PrangriWorkbench` & `20`-gate `srx-gui` CLI | `pg-shell` | `0.0.1` | `done` |
| `PG-F-031` | Physical `512 MiB` Pi Zero 2 W `G14` validation | `pg-sbc` | `0.1.0` | `planned` |
| `PG-F-032` | `< 200 LOC` OS CJK IME/`1x`-DPI spike + `pg-ffi` leaf | `pg-ffi` | `0.2.0` | `planned` |

## 2. Refused Anti-Features (`PG-AF-001`–`PG-AF-010`)

| ID | Refused Anti-Feature | Reason |
| :--- | :--- | :--- |
| `PG-AF-001` | Embedded Chromium / Electron / WebView primary shell | Breaks `<= 32 MiB` SBC and `<= 180 MiB` desktop budgets; expands CVE surface. |
| `PG-AF-002` | Linking `wgpu` or `naga` inside `pg-web` `wasm32` | Blows `<= 2.0 MiB` gzip cap and degrades browser `Cmd+F`/IME/ARIA. |
| `PG-AF-003` | Bundling `OFL-1.1` or `Bitstream-Vera` font binaries | Outside the closed SPDX allowlist (`P-01`). |
| `PG-AF-004` | Linking `GPL`, `AGPL`, `LGPL`, `MPL-2.0`, or `cbindgen` | Violates clean-room `MIT` license boundary (`P-01`). |
| `PG-AF-005` | Commercial royalties for embedded SBC/MCU deployments | Directly refutes the `MIT` Misery-Floor wedge against `Slint`/`Qt`. |
| `PG-AF-006` | Unscoped `unsafe` blocks inside pure logic crates | Violates `#![forbid(unsafe_code)]` and `pg-ffi` leaf isolation (`P-02`). |
| `PG-AF-007` | Periodic `60 Hz`/`120 Hz` timers when UI is dormant | Violates `0 Hz` tickless idle contract (`P-07`). |
| `PG-AF-008` | Permanent dual Rust and `.sn` module implementations | Guarantees divergence and double bug surface (`P-06`). |
| `PG-AF-009` | Client-side `.js`/`.mjs` scripts on `prangri.sharbh.dev` | Breaks permanent `0 B JS` and `script-src 'none'` policy. |
| `PG-AF-010` | Publishing `Target` budgets as `Measured` benchmarks | Violates epistemic honesty (`P-04`). |
