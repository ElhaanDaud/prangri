# Qt / QML — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** A — Language / DSL + GUI Co-Evolution
* **Canonical Verdict:** `Disqualified`
* **License:** GPL / LGPL / Commercial
* **Upstream:** https://github.com/qt/qtbase

## Overview and Evolutionary Lineage

**Qt** evolved over three decades from C++ desktop widgets into a cross-platform ecosystem pairing C++ backends with **QML** (a declarative UI language with embedded JavaScript expressions). It dominates automotive dashboards, medical devices, and industrial embedded Linux HMIs.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | Tooling only | Build and meta-object compiler (`moc`). |
| TUI | None | Graphical toolkit focus. |
| Desktop GUI | Mature | Industry veteran across Linux, macOS, Windows. |
| IDE | Qt Creator | Mature designer and debugger suite. |
| Web | Heavy | Large WebAssembly payload. |
| Mobile / Tablet | Mature | Commercial-grade iOS/Android support. |
| TV | Embedded | Used in set-top and automotive screens. |
| SBC / MCU | Commercial | Qt for MCUs requires commercial license. |

## How Prangri Surpasses or Uses This

### 1. What Makes Qt / QML Effective Today
Decades of widget maturity, reliable OS IME/accessibility, automotive-certified tooling, and strong hardware-accelerated rendering.

### 2. How Prangri Outperforms or Uses It
Prangri rejects GPL/LGPL copyleft obligations, commercial seat/royalty fees, C++ memory-safety risks, and the embedded JavaScript engine inside QML. It targets memory-safe `#![forbid(unsafe_code)]` Rust cores and effect-typed Shulni (`.sn`) logic under `MIT`.

### 3. Structural Weaknesses Prangri Refuses to Inherit
Complex dual-license compliance audits, C++/JS boundary overhead, heavy binary footprints, and meta-object preprocessor debt.

## SWOT Analysis

* **Strengths:** Unmatched ecosystem maturity, deep automotive/medical certification, rich C++ widgets.
* **Weaknesses:** Dual GPL/LGPL/Commercial licensing, expensive commercial seats, C++ UB exposure, heavy QML/JS runtime.
* **Opportunities:** Teams leaving expensive Qt embedded renewals are prime Phase 1/Phase 3 Prangri candidates.
* **Threats:** Deep institutional entrenchment and safety-certified (`ISO 26262`) tooling.

## STRIDE Threat Model

* **Memory corruption (Tampering/Elevation):** Large C++ and JS engine attack surface.
* **License contamination:** Static linking LGPL modules in embedded firmware triggers source-disclosure obligations.

## Competitive Positioning and TCO

Highest commercial TCO in the embedded/desktop cohort due to developer seat fees, distribution royalties, and legal review overhead.

## Jobs-to-be-Done, Personas, and Switching Costs

Targets regulated automotive, medical, and legacy desktop enterprises. Very high switching cost for existing Qt codebases; Prangri wins greenfield `MIT` embedded Linux and Rust/Shulni projects.

## Failure-Mode and Effects Analysis (FMEA)

* **Dynamic-link compliance error:** Avoided by Prangri's `MIT` license (`P-01`).
* **QML JS runtime overhead:** Avoided by zero-JS compiled pure logic (`P-07`).

## Go-to-Market (GTM) Strategy

* **Rival wedge:** Qt monetizes decades of industrial, automotive, and embedded design tooling through LGPL obligations and enterprise seats.
* **Prangri counter-wedge:** Replace compliance audits and C++ build weight with pure-Rust / Shulni `MIT` crates and automated `cargo-deny` supply-chain gates.
* **Adoption hook:** Publish verifiable `G16` C11 ABI headers and zero-fee commercial redistribution on `512 MiB` SBC and kiosk targets.
