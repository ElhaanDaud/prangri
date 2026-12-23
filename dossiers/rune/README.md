# Rune — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** B — Flagship IDE / Editor / Desktop-Driven Rust Toolkits
* **Canonical Verdict:** `Foundation`
* **License:** `MIT` (git-pinned dependencies fail strict `unknown-git = "deny"` audits)
* **Upstream:** https://github.com/anomalyco/rune

## Overview and Evolutionary Lineage

The **`anomalyco`** ecosystem built **Rune** to power `opencode-desktop` (76 crates). It pairs `rune-taffy`, `rune-text`, `a11y-tree`, **`rune-drive`** (automated UI test driver), and **`cpu-boot`** (CPU fallback boot path) specifically for Agentic Development Environments (`ADE`s).

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | Tooling | `rune-drive` headless verification driver. |
| TUI | Separate | Handled by sibling `opentui`. |
| Desktop GUI | ADE-first | macOS, Linux, Windows with partial damage and `cpu-boot`. |
| IDE | Primary | Built for `opencode-desktop`. |
| Web | Supported | `wasm32` target. |
| Mobile / Tablet | Separate | Sibling `opencode-mobile`. |
| TV | Limited | Kiosk possible. |
| SBC / MCU | None | `76`-crate desktop scale misses `512 MiB` SBC limits. |

## How Prangri Surpasses or Uses This

### 1. What Makes Rune Effective Today
Rune directly solves ADE-specific problems that general GUI toolkits neglect: headless UI driving (`rune-drive`), partial-damage isolation, and GPU-less `cpu-boot` startup.

### 2. How Prangri Outperforms or Uses It
Prangri keeps Rune as a clean-room `Foundation` pattern reference (headless `srx-gui` gate driver, `cpu` software compositor fallback, partial damage). It trims Rune's heavy `76`-crate footprint and `25–60 min` / `10 GB` fat-LTO builds down to `10` zero-dependency pure-Rust oracle crates with fast incremental checks and a clean Shulni (`.sn`) evolution path.

### 3. Structural Weaknesses Prangri Refuses to Inherit
Git-only pinned dependencies (violating `unknown-git = "deny"`), massive compile times and RAM usage during release LTO, and tight coupling to `opencode-desktop`.

## SWOT Analysis

* **Strengths:** Purpose-built ADE architecture, `cpu-boot`, partial damage, automated driver (`rune-drive`), `MIT` license.
* **Weaknesses:** Heavy `76`-crate workspace, very slow fat-LTO builds, git-pinned deps, no SBC/MCU floor.
* **Opportunities:** Validates Prangri's automated gate-driver (`srx-gui gates --json`) and `CUJ 2` fallback patterns.
* **Threats:** Tight evolution alongside `opencode` could push rival ADE adoption.

## STRIDE Threat Model

* **Supply chain:** Unpinned or git-only dependency graphs bypass crates.io checksum immutability.
* **DoS / Build exhaustion:** `10 GB` peak LTO RAM breaks constrained CI runners and contributor laptops.

## Competitive Positioning and TCO

Zero license fee, but high build-infrastructure and compile-time TCO relative to Prangri's lean zero-dependency workspace.

## Jobs-to-be-Done, Personas, and Switching Costs

Targets `opencode-desktop` ADE engineers. Prangri adapts its best testing and `cpu-boot` patterns without inheriting its dependency weight.

## Failure-Mode and Effects Analysis (FMEA)

* **Build-time explosion:** Mitigated in Prangri by zero external runtime deps and `<= 5 s` incremental target (`renderer.md`).
* **Unverified UI regressions:** Mitigated by `pn-diff` heatmaps and `20`-gate CI suite.

## Go-to-Market (GTM) Strategy

* **Rival wedge:** Rune targets agentic developer workflows with fast `cpu-boot` rendering and `MIT` openness.
* **Prangri counter-wedge:** Reduce LTO build cost, document strict `Target` vs. `Measured` gates, and add first-class `512 MiB` SBC and TV kiosk specifications.
* **Adoption hook:** Ship zero-dependency fast-compile oracle crates and an auditable `pn-site` verification portal.
