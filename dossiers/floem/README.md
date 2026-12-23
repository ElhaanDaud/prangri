# Floem — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** B — Flagship IDE / Editor / Desktop-Driven Rust Toolkits
* **Canonical Verdict:** `Supersede`
* **License:** `MIT` (transitive `Unicode-3.0` via `cosmic-text`)
* **Upstream:** https://github.com/lapce/floem

## Overview and Evolutionary Lineage

The **Lapce** code editor team built **Floem** to deliver fine-grained **signal-based reactivity** (similar to SolidJS) in pure Rust, paired with **`taffy`** layout, CSS-like styling, and `Vello`/`wgpu` rendering. It showed that reactive signals avoid whole-tree diffing inside code editors.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | None | GUI framework only. |
| TUI | None | Graphical UI focus. |
| Desktop GUI | Good | macOS, Linux, Windows via `winit`. |
| IDE | Flagship | Built specifically for Lapce editor. |
| Web | Partial | Weak parity relative to desktop. |
| Mobile / Tablet | Weak | Not a primary target. |
| TV | None | No `10-foot` kiosk grid. |
| SBC / MCU | None | No KMS/DRM `RGB565`/`C8` path. |

## How Prangri Surpasses or Uses This

### 1. What Makes Floem Effective Today
Fine-grained reactive signals eliminate unnecessary widget tree rebuilds and minimize boilerplate for editor panes, splits, and live settings.

### 2. How Prangri Outperforms or Uses It
Prangri adopts Floem's core reactive insight inside `pn-layout::SignalGraph`, adding an explicit **fail-closed cycle breaker** and owner-scoped `PaneEpochArena` disposal (`0` leaked observers across `50` morphs, `W4`). Prangri also adds zero-`wgpu` Web, `10-foot` TV SCC focus, `pn-sbc` `512 MiB` SBC support, and `Safety Capsules`.

### 3. Structural Weaknesses Prangri Refuses to Inherit
Smaller maintainer pool tied to Lapce's slower release cadence, weak Web/TV/SBC parity, and lack of deterministic `pn-diff` visual regression gates.

## SWOT Analysis

* **Strengths:** Clean signal reactivity, `MIT` license, `taffy` integration, real editor lineage.
* **Weaknesses:** Slower maintenance pace, incomplete Web/mobile/TV parity, no SBC backend, limited `AccessKit` depth.
* **Opportunities:** Direct clean-room design inspiration for `pn-layout::SignalGraph`.
* **Threats:** None directly; Lapce/Floem risks stagnation rather than ecosystem capture.

## STRIDE Threat Model

* **DoS / Reliability:** Cyclic reactive signals can spin or stack-overflow without explicit cycle detection.
* **Memory leaks:** Unscoped signal subscriptions leak across repeated pane morphs.

## Competitive Positioning and TCO

Zero license fee, but elevated maintenance risk due to single-app contributor concentration.

## Jobs-to-be-Done, Personas, and Switching Costs

Targets Rust developers wanting SolidJS-style reactivity on desktop. Prangri captures the same ergonomics with stronger safety invariants and multi-surface reach.

## Failure-Mode and Effects Analysis (FMEA)

* **Signal cycle lockup:** Prevented in Prangri by `G12` cycle-breaking checks in `pn-layout::SignalGraph`.
* **Observer leaks on morph:** Prevented by `PaneEpochArena` (`W4`).

## Go-to-Market (GTM) Strategy

* **Rival wedge:** Floem appeals to Rust teams wanting fine-grained reactive signals backed by real Lapce editor usage.
* **Prangri counter-wedge:** Add deterministic cycle rejection (`G12`), headless `StranglerSeam` portability, thin Web, and `512 MiB` SBC parity.
* **Adoption hook:** Deliver verified `wave2/layout` and `wave2/seam` C11 ABI modules with UBSan parity harnesses.
