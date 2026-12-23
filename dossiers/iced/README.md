# Iced — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** B — Flagship IDE / Editor / Desktop-Driven Rust Toolkits
* **Canonical Verdict:** `Supersede`
* **License:** `MIT` (transitive `Unicode-3.0` via `cosmic-text`)
* **Upstream:** https://github.com/iced-rs/iced

## Overview and Evolutionary Lineage

**Iced** implements the Elm Architecture (`Model`-`Update`-`View`) in safe Rust on `wgpu` with a `tiny-skia` software fallback. System76 adopted and expanded Iced via **`libcosmic`** to power the **COSMIC** Wayland desktop environment, proving Iced on full desktop shells.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | None | GUI framework only. |
| TUI | None | Graphical UI focus. |
| Desktop GUI | Mature | Powers COSMIC desktop (`libcosmic`) across Linux, macOS, Windows. |
| IDE | Weak | No flagship `100,000`-line code editor / PTY workbench. |
| Web | Supported | `wasm32` via `wgpu` / WebGL (heavy payload). |
| Mobile / Tablet | Limited | Community experiments. |
| TV | Limited | No SCC D-pad kiosk engine. |
| SBC / MCU | Poor | `wgpu` + `tiny-skia` stack exceeds `<= 32 MiB` SBC floor. |

## How Prangri Surpasses or Uses This

### 1. What Makes Iced Effective Today
Simple unidirectional state flow, `MIT` license, working `tiny-skia` CPU fallback, and real production pressure from System76's COSMIC desktop.

### 2. How Prangri Outperforms or Uses It
Prangri avoids Elm message-cloning overhead during `120 Hz` PTY floods (`W3`) and drops `wgpu` from Web bundles. It replaces heavy full-tree view rebuilds with dirty-pane isolation (`W2`), `SignalGraph` reactivity with cycle breaking, sealed `44`-state Safety Capsules, and `RGB565`/`C8` SBC rendering.

### 3. Structural Weaknesses Prangri Refuses to Inherit
Centralized Elm update bottlenecks on high-frequency editor/terminal streams, `wgpu` version skew across ecosystem releases, and `<= 2.0 MiB` Web budget overruns.

## SWOT Analysis

* **Strengths:** Mature `MIT` ecosystem, `libcosmic` backing, clean `Model-Update-View` mental model, `tiny-skia` fallback.
* **Weaknesses:** Message boilerplate and clone overhead in deep trees, weak ADE editor/diff widgets, heavy WASM `wgpu` stack.
* **Opportunities:** Demonstrates that a flagship desktop (`COSMIC`) accelerates widget reliability—mirroring Sharbh's role for Prangri.
* **Threats:** Large Rust developer familiarity makes Iced the default choice for simple utility GUIs.

## STRIDE Threat Model

* **DoS:** Unbounded message queues or full-tree diffing under PTY floods cause frame drops.
* **Spoofing:** Requires app-level overlay isolation and clipboard sanitization.

## Competitive Positioning and TCO

Zero license fee and low onboarding cost for small Rust utilities. Higher performance-tuning TCO for multi-pane `120 Hz` ADEs or `512 MiB` SBCs.

## Jobs-to-be-Done, Personas, and Switching Costs

Targets general-purpose Rust desktop apps and Linux desktop applets (`COSMIC`). Moderate switching cost for simple forms; Prangri wins on ADE workloads, security capsules, Web size, and SBCs.

## Failure-Mode and Effects Analysis (FMEA)

* **High-frequency stream jank:** Mitigated in Prangri by pull-based `VirtualViewport`, `HeightIndex`, and `DirtyGrid`.
* **`wgpu` skew:** Eliminated in Prangri's pure zero-dep crates and zero-`wgpu` `pn-web`.

## Go-to-Market (GTM) Strategy

* **Rival wedge:** Iced owns the approachable Elm-architecture Rust desktop niche with clear examples and strong community adoption.
* **Prangri counter-wedge:** Compete on high-frequency ADE workloads (50k-line pull viewport, dirty-pane `W2` isolation) and constrained SBC/TV targets.
* **Adoption hook:** Show zero-dependency compile speed, `0 Hz` idle pacing, and `44`-state accessibility verification out of the box.
