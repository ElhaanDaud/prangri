# Clay — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** C — Misery-Floor, Embedded, and Multi-Surface Toolkits
* **Canonical Verdict:** `Supersede`
* **License:** `Zlib` (single-header C99 `clay.h`)
* **Upstream:** https://github.com/nicbarker/clay

## Overview and Evolutionary Lineage

**Clay** is a zero-dependency, single-header C99 2D UI layout library (`clay.h`). It uses **static arena-based memory** (zero `malloc`/`free`) to compute Flexbox-like layouts, text wrapping, and scroll containers in microseconds, emitting a flat array of render commands for any backend.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | None | Layout engine only. |
| TUI | Adapter | Flat command list can drive terminal backends. |
| Desktop GUI | Backend-agnostic | Requires caller-supplied renderer/windowing/IME. |
| IDE | None | No built-in editor, diff, or `AccessKit`. |
| Web | Tiny | Compiles cleanly to small `wasm32` layout core. |
| Mobile / Tablet | Adapter | Caller provides OS input/rendering. |
| TV | Adapter | Caller provides focus engine. |
| SBC / MCU | Strong | Zero heap allocation fits tight RAM budgets. |

## How Prangri Surpasses or Uses This

### 1. What Makes Clay Effective Today
Zero dependencies, zero heap allocations via arena memory, microsecond layout execution, and a tiny flat command-list IR that decouples layout from rendering.

### 2. How Prangri Outperforms or Uses It
Clay directly validates Prangri's **handle-indexed flat-slab ABI** (`SN-PREREQ-2`) and `FrameArena` reset design (`pn-seam`). Prangri goes further: it uses memory-safe Rust (`#![forbid(unsafe_code)]`) and Shulni (`.sn`) rather than raw C99, adds integer split/Flex + `SignalGraph` cycle breaking, ships built-in `SrxDisplayList` compositors, `AccessKit`, clipboard quarantine, and `44`-state `CVD` Safety Capsules.

### 3. Structural Weaknesses Prangri Refuses to Inherit
Raw C99 pointer/macro fragility, `Zlib` header reuse limits inside Prangri's core allowlist (excluded from direct copying; studied clean-room only), and absence of IME, accessibility, or security layers.

## SWOT Analysis

* **Strengths:** Ultra-fast microsecond arena layout, zero deps, clean renderer-agnostic command list.
* **Weaknesses:** Layout-only (no text shaping, IME, `AccessKit`, or renderer), C99 safety risks, immediate-mode recomputation every frame.
* **Opportunities:** Clean-room blueprint for `pn-layout` lowered into `.sn` lexical arenas.
* **Threats:** Small teams may pair Clay directly with Raylib/SDL for simple dashboards.

## STRIDE Threat Model

* **Memory safety (Tampering/DoS):** Mis-sized caller arenas or dangling string slices in C99 invite memory corruption.
* **No input quarantine:** Caller owns every security check.

## Competitive Positioning and TCO

Zero license cost and tiny layout integration effort, but very high total engineering cost to add text editing, IME, `AccessKit`, CSP, and cross-surface rendering.

## Jobs-to-be-Done, Personas, and Switching Costs

Targets game-tool and custom-engine C developers who already own their renderer. Prangri embeds the same zero-alloc arena ethos inside a complete safe GUI toolkit.

## Failure-Mode and Effects Analysis (FMEA)

* **Arena overflow under large trees:** Mitigated in Prangri by `MAX_LAYOUT_NODES = 10_000` and fail-closed bounds checks.
* **Per-frame CPU waste when idle:** Mitigated by `0 Hz` tickless pacing (`P-07`).

## Go-to-Market (GTM) Strategy

* **Rival wedge:** Clay went viral as a tiny zero-allocation single-header C99 layout engine with clear YouTube explainers.
* **Prangri counter-wedge:** Preserve Clay's arena discipline while delivering the full missing stack: focus rings, `AccessKit`, `CVD`, clipboard quarantine, and Web/SBC swapchains.
* **Adoption hook:** Pair compact readable `wave2/layout` C11 headers with interactive `0 B JS` proof pages and strict UBSan checks.
