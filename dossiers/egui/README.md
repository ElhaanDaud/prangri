# egui — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** C — Misery-Floor, Embedded, and Multi-Surface Toolkits
* **Canonical Verdict:** `Supersede`
* **License:** `MIT OR Apache-2.0`
* **Upstream:** https://github.com/emilk/egui

## Overview and Evolutionary Lineage

**egui** brings the immediate-mode philosophy of Dear ImGui into safe Rust, paired with **`eframe`** backends over `glow` (OpenGL) and `wgpu`. It is the most widely adopted standalone Rust GUI library for internal tooling, debuggers, dashboards, and WebAssembly demos.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | None | Graphical UI library. |
| TUI | None | GPU mesh output. |
| Desktop GUI | Mature | macOS, Linux, Windows via `eframe`/`winit`. |
| IDE | Weak | Not built for `100,000`-line syntax-highlighted editors or PTY floods. |
| Web | Supported | `wasm32` canvas (`WebGL`/`WebGPU`); breaks native `Cmd+F`/ARIA. |
| Mobile / Tablet | Partial | Supported via `winit`, non-native feel. |
| TV | Limited | No built-in SCC D-pad focus proofs. |
| SBC / MCU | Poor | Requires OpenGL/`wgpu`; no `RGB565`/`C8` KMS path. |

## How Prangri Surpasses or Uses This

### 1. What Makes egui Effective Today
Very low learning curve in Rust, permissive `MIT OR Apache-2.0` license, rich community widget crates, and basic `AccessKit` support.

### 2. How Prangri Outperforms or Uses It
Prangri uses retained dirty-region rendering (`W2`) instead of per-frame immediate-mode redraws, keeping dormant apps at `0 Hz` (`VER-SURF-28`). It targets `<= 2.0 MiB` zero-`wgpu` Web with native browser DOM chrome (`Target`), `<= 32 MiB` `512 MiB` SBC KMS/DRM displays (`Target`), clipboard quarantine (`INV-GUI-02`), and unoccludable `44`-state `CVD` Safety Capsules.

### 3. Structural Weaknesses Prangri Refuses to Inherit
Per-frame immediate-mode CPU/battery overhead during active typing or streaming, canvas-only Web rendering that degrades native search/IME/ARIA, and lack of `RGB565`/`C8` embedded targets.

## SWOT Analysis

* **Strengths:** Fastest onboarding in Rust GUI, large community, `MIT OR Apache-2.0`, works on `glow`/`wgpu`.
* **Weaknesses:** Immediate-mode scaling limits on complex responsive ADEs, weak Web DOM semantics, no SBC/MCU mode.
* **Opportunities:** Clear contrast point in Phase 2 benchmarks (`0 Hz` idle, `W2` pane isolation, `W3` PTY flood).
* **Threats:** Huge developer familiarity makes egui the default reflex for small Rust tools.

## STRIDE Threat Model

* **DoS / Power drain:** Repaint loops triggered by streaming logs saturate CPU and battery.
* **Spoofing:** No built-in Band 2 unoccludable `SafetyModal` or repo-config anti-spoofing.

## Competitive Positioning and TCO

Zero license fee and minimal setup time for small utilities. Higher latency, battery, and Web-UX TCO for multi-pane ADEs, embedded boards, or high-security operator consoles.

## Jobs-to-be-Done, Personas, and Switching Costs

Targets Rust engineers building quick visual tools and game debug UIs. Prangri does not compete with 50-line debug popups; it wins on durable ADEs, `512 MiB` SBCs, and security-audited multi-surface UIs.

## Failure-Mode and Effects Analysis (FMEA)

* **Large-file editor lag:** Mitigated in Prangri by pull-based `VirtualViewport` and `O(log N)` `HeightIndex`.
* **Web `Cmd+F` loss:** Mitigated by semantic DOM chrome in `pn-web`.

## Go-to-Market (GTM) Strategy

* **Rival wedge:** `egui` captures rapid Rust prototyping and `wasm32` tool demos through minimal API friction.
* **Prangri counter-wedge:** Win production multi-surface deployments needing `0 Hz` idle, semantic browser DOM search/IME/ARIA, and zero-`wgpu` Web payloads.
* **Adoption hook:** Contrast `egui`'s immediate-mode redraw loop and `wgpu` WASM size against Prangri's `<= 2.0 MiB` Web budget and `W2` dirty-pane isolation.
