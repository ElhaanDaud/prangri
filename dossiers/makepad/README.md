# Makepad — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** A — Language / DSL + GUI Co-Evolution
* **Canonical Verdict:** `Supersede`
* **License:** `MIT OR Apache-2.0` (bundles `OFL-1.1` fonts)
* **Upstream:** https://github.com/makepad/makepad

## Overview and Evolutionary Lineage

**Makepad** is a GPU-first Rust UI framework built around a custom hot-reloadable live-design DSL and **Signed Distance Field (SDF)** shaders. It targets ultra-smooth controls across desktop, mobile, and WebAssembly/WebGL.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | Tooling only | Cargo build helpers. |
| TUI | None | GPU shader UI only. |
| Desktop GUI | Fast | Native GPU SDF rendering. |
| IDE | Makepad Studio | Live-editing shader/DSL studio. |
| Web | WASM / WebGL | GPU-backed browser output. |
| Mobile / Tablet | Active | iOS and Android targets. |
| TV | Limited | No built-in SCC D-pad proof model. |
| SBC / MCU | Poor | Requires GPU shaders; no `RGB565`/`C8` KMS path. |

## How Prangri Surpasses or Uses This

### 1. What Makes Makepad Effective Today
Direct SDF shader rendering produces sharp scaling controls and very fast live-design hot reload without waiting for full Rust recompiles.

### 2. How Prangri Outperforms or Uses It
Prangri avoids bespoke untyped DSL lock-in, bundled `OFL-1.1` font assets (outside Sharbh's SPDX allowlist), GPU-only hard requirements, and weak screen-reader/IME integration. Prangri ships built-in `AccessKit` coalescing (`VER-SURF-06`), typed text offsets (`VER-SURF-36`), and software/SBC fallbacks (`pn-render`, `pn-sbc`).

### 3. Structural Weaknesses Prangri Refuses to Inherit
Bundled `OFL-1.1` fonts, weak OS accessibility parity, bespoke shader-DSL lock-in, and no pure-CPU or `512 MiB` SBC mode.

## SWOT Analysis

* **Strengths:** Fast GPU SDF visuals, live hot-reloadable DSL, permissive core license.
* **Weaknesses:** Weak `AccessKit`/IME story, `OFL-1.1` font bundling, GPU-only assumption, small ecosystem.
* **Opportunities:** Validates that static minimal shader pipelines avoid heavy compute-shader bloat.
* **Threats:** Rapid visual demos attract indie Rust developers.

## STRIDE Threat Model

* **License drift:** Bundled `OFL-1.1` font files violate strict `MIT`/`Apache-2.0` distribution audits.
* **Accessibility exclusion:** Custom SDF rendering without `AccessKit` trees excludes assistive-tech users.

## Competitive Positioning and TCO

Zero license fee, but high custom-widget maintenance cost and legal friction if bundled fonts fail enterprise SPDX scans.

## Jobs-to-be-Done, Personas, and Switching Costs

Targets creative-coding, audio DSP, and indie GPU app authors. Low overlap with enterprise-accessible ADEs or headless/SBC HMIs.

## Failure-Mode and Effects Analysis (FMEA)

* **GPU-less Linux boot failure:** Mitigated in Prangri by `SoftwareCompositor`, `CUJ 2` recovery, and `pn-sbc`.
* **Font license rejection:** Eliminated by native OS font defaults and clean-room `8x16` ROM (`P-01`).

## Go-to-Market (GTM) Strategy

* **Rival wedge:** Makepad attracts Rust graphics enthusiasts with live shader coding, SDF speed, and self-contained demo apps.
* **Prangri counter-wedge:** Win production security and accessibility buyers who require `OS` text stacks, `AccessKit`, `CVD` guarantees, and zero bundled `OFL-1.1` fonts.
* **Adoption hook:** Pair clean-room `MIT` font hygiene with semantic Web DOM chrome and documented `W1`–`W5` pass criteria.
