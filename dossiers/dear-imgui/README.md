# Dear ImGui — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** C — Misery-Floor, Embedded, and Multi-Surface Toolkits
* **Canonical Verdict:** `Supersede`
* **License:** `MIT` (C++)
* **Upstream:** https://github.com/ocornut/imgui

## Overview and Evolutionary Lineage

**Dear ImGui** pioneered modern immediate-mode developer tooling in lean, zero-dependency C++. Every frame, application code emits widgets inline, building compact indexed vertex buffers handed directly to any graphics API (OpenGL, Vulkan, Metal, DirectX). It is the industry standard for game-engine editors and real-time debug overlays.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | None | Graphical overlay library. |
| TUI | None | GPU vertex buffer output. |
| Desktop GUI | Mature | Embedded in AAA game engines and profiling tools. |
| IDE | Debug tools | Weak CJK IME and rich multi-pane accessibility. |
| Web | Emscripten | WebGL canvas; breaks native browser DOM tools. |
| Mobile / Tablet | Limited | Possible via SDL; non-native touch ergonomics. |
| TV | Limited | Community gamepad nav; no SCC reachability proof. |
| SBC / MCU | Poor | Continuous per-frame redraws burn CPU/GPU on idle SBCs. |

## How Prangri Surpasses or Uses This

### 1. What Makes Dear ImGui Effective Today
Unmatched zero-friction prototyping, zero external dependencies, deterministic vertex-buffer output, and universal C++ engine portability.

### 2. How Prangri Outperforms or Uses It
Prangri keeps the zero-dependency ethos while fixing immediate-mode weaknesses: `0 Hz` tickless idle (`W1`), dirty-pane isolation (`W2`), integer responsive layout across breakpoints (`Compact` to `TenFoot`), memory-safe Rust / `.sn` cores (`P-02`), `AccessKit` (`VER-SURF-06`), and sealed `Safety Capsules` (`P-03`).

### 3. Structural Weaknesses Prangri Refuses to Inherit
Continuous idle redraws, C++ memory-safety hazards, weak screen-reader/IME ergonomics, and ad-hoc procedural layouts that break responsive mobile/TV breakpoints.

## SWOT Analysis

* **Strengths:** Massive adoption in game/simulation tools, `MIT` license, zero deps, tiny integration surface.
* **Weaknesses:** C++ UB surface, weak accessibility and CJK IME, high idle power if rendered every frame, non-responsive layouts.
* **Opportunities:** Validates keeping core runtime libraries free of sprawling external dependency trees.
* **Threats:** Familiar default for C++ engineering debug UIs.

## STRIDE Threat Model

* **Tampering / DoS:** C++ string formatting and pointer-backed buffers expose memory-corruption bugs on hostile inputs.
* **Accessibility gap:** Weak screen-reader trees exclude assistive-tech operators.

## Competitive Positioning and TCO

Zero license fee and ultra-low prototyping cost for internal debug overlays; high maintenance cost for production accessible, responsive, or battery-sensitive multi-surface apps.

## Jobs-to-be-Done, Personas, and Switching Costs

Targets game-engine and simulation developers building internal inspectors. Prangri targets durable developer workbenches, SBC HMIs, and security-sensitive multi-surface tools.

## Failure-Mode and Effects Analysis (FMEA)

* **Idle battery/CPU drain:** Eliminated in Prangri by demand-driven `FramePacer` (`0 Hz` dormant).
* **Fragile breakpoint layout:** Eliminated by `LayoutMetricsPod` (`44 pt` / `28 pt` / `64 pt` targets).

## Go-to-Market (GTM) Strategy

* **Rival wedge:** Dear ImGui wins game engines and internal tools with drop-in C++ integration and zero architectural ceremony.
* **Prangri counter-wedge:** Target long-running developer workbenches, kiosks, and battery-powered SBCs where continuous `60 Hz` redraws waste CPU and power.
* **Adoption hook:** Lead with `0 Hz` dormant pacing (`W1`), typed UTF-16 text safety (`VER-SURF-36`), and unoccludable `SafetyModal` focus traps.
