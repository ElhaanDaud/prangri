# Xilem / Masonry — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** B — Flagship IDE / Editor / Desktop-Driven Rust Toolkits
* **Canonical Verdict:** `Foundation`
* **License:** `Apache-2.0` (transitive `Unicode-3.0` via `ICU4X`/`parley`)
* **Upstream:** https://github.com/linebender/xilem

## Overview and Evolutionary Lineage

The **Linebender** collective evolved **Druid** into a modular stack: **Xilem** (reactive view tree), **Masonry** (retained widget engine), **Parley** (text layout), **AccessKit** (accessibility), and **Vello** (compute-shader 2D renderer plus **Sparse Strips** `vello_hybrid` and `vello_cpu` SIMD paths).

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | None | GUI stack only. |
| TUI | None | Graphical UI focus. |
| Desktop GUI | Evolving | macOS, Linux, Windows via `winit` + `wgpu`/`vello`. |
| IDE | Pre-1.0 | No flagship `100,000`-line code editor yet. |
| Web | Evolving | `vello_hybrid` targets WebGL2/WebGPU. |
| Mobile / Tablet | Experimental | Early Android/iOS work. |
| TV | Unproven | No built-in SCC D-pad kiosk layer. |
| SBC / MCU | Partial | `vello_cpu` targets CPU rendering, not `RGB565`/`C8` KMS `<= 32 MiB` SBCs. |

## How Prangri Surpasses or Uses This

### 1. What Makes Xilem / Masonry Effective Today
Clean separation between reactive views, retained widgets, text shaping (`parley`), accessibility (`AccessKit`), and Sparse Strips CPU/GPU rasterization sets the architectural gold standard in open-source Rust.

### 2. How Prangri Outperforms or Uses It
Prangri treats Linebender as a `Foundation` reference and fallback (`Candidate C` in `renderer.md`). Prangri adds an instanced monospace PTY `GlyphGrid`, zero-`wgpu` Web DOM chrome (`<= 2.0 MiB` gzip, `Target`), sealed `44`-state `Safety Capsules`, `pn-sbc` `RGB565`/`C8` quantization, and a path to Shulni (`.sn`) core modules.

### 3. Structural Weaknesses Prangri Refuses to Inherit
Pre-1.0 API churn across coordinated crate releases, `winit` IME fragility (flagged for Prangri's own `< 200 LOC` spike), and compute-shader `vello` VRAM overhead on unified-memory hosts.

## SWOT Analysis

* **Strengths:** Best-in-class Rust 2D graphics algorithms (Sparse Strips), `Apache-2.0`, deep `AccessKit`/`parley` synergy.
* **Weaknesses:** Pre-1.0 stability, no flagship ADE workload proving `120 Hz` PTY floods, heavy coordinated crate graph.
* **Opportunities:** Selective reuse of Sparse Strips concepts or `masonry` as fallback if Phase B2 triggers.
* **Threats:** Fast `vello_cpu` / `vello_hybrid` maturity could cover desktop CPU fallbacks quickly.

## STRIDE Threat Model

* **DoS / Memory:** Unbounded vector path complexity in compute-shader scenes can spike VRAM.
* **Dependency churn:** Rapid pre-1.0 releases increase supply-chain audit effort.

## Competitive Positioning and TCO

Zero license cost; moderate integration TCO due to pre-1.0 churn and lack of turnkey ADE widgets (editor, diff, PTY, Safety Capsules).

## Jobs-to-be-Done, Personas, and Switching Costs

Serves Rust framework researchers and desktop app authors aligned with Linebender. Prangri adapts its clean layering without coupling domain specs to `masonry`.

## Failure-Mode and Effects Analysis (FMEA)

* **`winit` IME failure:** Shared risk; both `masonry` and Phase B2 `srx-gui` drop immediately if the `< 200 LOC` IME spike fails.
* **Heavy WASM `wgpu`:** Mitigated in Prangri by keeping `wgpu`/`naga` out of `pn-web`.

## Go-to-Market (GTM) Strategy

* **Rival wedge:** Linebender leads open Rust graphics R&D (`Vello`, `Parley`, `Kurbo`, Sparse Strips) with academic rigor and permissive licensing.
* **Prangri counter-wedge:** Focus on shippable security-critical surfaces (sealed Safety Capsules, `0 Hz` SBC swapchain, `<= 2.0 MiB` Web DOM+Canvas2D) rather than general vector R&D.
* **Adoption hook:** Publish self-contained zero-dependency oracle crates and live `pn-site` proofs while tracking Linebender primitives as reference baselines.
