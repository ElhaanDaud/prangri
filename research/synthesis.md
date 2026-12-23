# Prangri Literature Synthesis

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Summary
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-23
* **References:** [Research Corpus](./README.md) | [Protocol](./protocol.md) | [Catalog](./catalog.yaml)

This synthesis maps all 20 verified `T1`–`T5` records in [catalog.yaml](./catalog.yaml) to Prangri subsystems, principles, and design trade-offs.

## 1. Architecture, Modularity, and Security (`P-01`–`P-03`, `P-05`)

| ID | Tier | Year | Core Finding | Prangri Application |
| :--- | :--- | ---: | :--- | :--- |
| `parnas-1972` | `T1` | 1972 | Information hiding isolates volatile decisions behind stable interfaces. | `StranglerSeam` (`pg-seam`) isolates widgets from GPU/SBC backends. |
| `saltzer-schroeder-1975` | `T1` | 1975 | Fail-safe defaults, least privilege, and complete mediation stop spoofing. | `INV-GUI-02` clipboard quarantine, `INV-GUI-08` occlusion, `pg-ffi` leaf. |
| `unicode-uax9` | `T2` | 2024 | Bidirectional control characters can reorder displayed code visually. | `pg-platform` and `pg-layout` strip or isolate hostile BiDi overrides. |
| `w3c-wcag-21` | `T2` | 2018 | Minimum `4.5:1` text, `7.0:1` AAA, and `3.0:1` UI contrast improve legibility. | `G13` 44-state palette audit enforces ratios post-quantization. |
| `machado-2009` | `T1` | 2009 | Physiologically grounded matrices simulate dichromacy and trichromacy. | `pg-sbc` verifies `CVD` `ΔE_OK >= 0.12` across `RGB565`/`C8` LUTs. |
| `ottosson-2020-oklab` | `T3` | 2020 | Oklab/OKLCH offers uniform lightness compared with HSL and RGB. | `brand/tokens.toml` derives perceptually even theme ramps. |

## 2. Rendering, Layout, Memory, and Latency (`P-04`, `P-07`, `P-08`)

| ID | Tier | Year | Core Finding | Prangri Application |
| :--- | :--- | ---: | :--- | :--- |
| `engelbart-1968` | `T1` | 1968 | Low-latency interactive feedback amplifies complex human editing tasks. | `120 Hz` interactive target and `W2` dirty-pane isolation. |
| `shneiderman-1983` | `T1` | 1983 | Continuous visual feedback and reversible actions support direct control. | Instant `0 ms` edit flush and rollback-safe `UiStateStore`. |
| `card-robertson-mackinlay-1991` | `T1` | 1991 | `~100 ms` response holds cognitive flow; slow frames break task memory. | `W1` startup, `W2` keystroke isolation, and `<= 1.5 s` Web failover. |
| `myers-hudson-pausch-2000` | `T1` | 2000 | UI toolkits succeed when semantic separation survives hardware shifts. | `ViewModel`/`UiIntent` separation across six screen surfaces. |
| `loop-blinn-2005` | `T1` | 2005 | Resolution-independent quadratic/cubic curves render directly on shaders. | Grounds SDF/curve vector primitives inside `pg-render`. |
| `green-2007` | `T1` | 2007 | Signed distance fields keep glyphs and crisp shapes sharp under scaling. | `AtlasSlab` and crisp vector icons across HiDPI and `1x` displays. |
| `tofte-talpin-1997` | `T1` | 1997 | Region-based allocation gives deterministic bulk deallocation without GC. | `FrameArena`, `PaneEpochArena`, and Shulni flat-slab arenas. |
| `boehm-1995-ropes` | `T1` | 1995 | Tree-structured ropes avoid quadratic copies on large text buffers. | Pull-based `50k`-line viewport (`W3`) with O(log n) line indexing. |
| `tarjan-1972` | `T1` | 1972 | Linear-time strongly connected components detect cycles and dead ends. | `VER-SURF-50` TV grid reachability and `SignalGraph` cycle reject. |

## 3. Web, Accessibility, Text, and Shulni Co-Evolution (`P-06`, `P-09`, `P-10`)

| ID | Tier | Year | Core Finding | Prangri Application |
| :--- | :--- | ---: | :--- | :--- |
| `w3c-webgpu` | `T2` | 2025 | Explicit `GPUDevice.lost` events require resilient fallback paths. | `WebGpuFailoverMachine` latches `Canvas2D` after repeated loss (`W5`). |
| `unicode-uax29` | `T2` | 2024 | Grapheme cluster boundaries differ from UTF-8 bytes and UTF-16 units. | Typed `ByteOffset`, `CharOffset`, and `Utf16UnitOffset` (`VER-SURF-36`). |
| `cassano-2023-multiple` | `T1` | 2023 | Small, explicit, well-typed syntax improves multi-language code generation. | Guides Shulni (`.sn`) flat-slab ABI and widget module ergonomics. |
| `accesskit-upstream` | `T5` | 2025 | Retained OS accessibility tree deltas beat ad-hoc widget hooks. | `A11yCoalescer` model (`0 ms` input, `<= 15 Hz` stream updates). |
| `zed-gpui-upstream` | `T5` | 2025 | Hybrid retained/immediate GPU UI proves Rust `120 Hz` ADE viability. | Track A interim host and `W1`–`W4` graduation benchmark baseline. |

## 4. Open Empirical Limits

No listed paper validates Prangri's `512 MiB` Raspberry Pi Zero 2 W power draw, native CJK IME preedit timing, or live `gpui 0.3.x` comparison. Those gaps stay tracked in [DEFERRED.md](../DEFERRED.md) until physical device benchmarks run.
