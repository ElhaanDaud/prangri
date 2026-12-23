# Slint — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** A — Language / DSL + GUI Co-Evolution
* **Canonical Verdict:** `Disqualified`
* **License:** GPLv3 / Royalty-free (desktop/mobile) / Commercial mandatory (embedded)
* **Upstream:** https://github.com/slint-ui/slint

## Overview and Evolutionary Lineage

SixtyFPS GmbH built **Slint** around a declarative compiled `.slint` UI DSL that compiles down to lean Rust or C++ code. It targets bare-metal `no_std` microcontrollers (`RP2350`, `ESP32-S3`), embedded Linux MPUs, desktop, and web—achieving `< 300 KiB` RAM targets *(vendor measured)* on constrained MCUs.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | Tooling only | `.slint` compiler and previewer. |
| TUI | None | Graphical UI focus. |
| Desktop GUI | Mature | macOS, Linux, Windows. |
| IDE | Good | Official LSP and live preview extension. |
| Web | Canvas | `wasm32` canvas target. |
| Mobile / Tablet | Evolving | Android/iOS support. |
| TV | Possible | Custom embedded Linux targets. |
| SBC / MCU | Flagship | `no_std` bare-metal, FreeRTOS, Zephyr, KMS/DRM. |

## How Prangri Surpasses or Uses This

### 1. What Makes Slint Effective Today
Compiling declarative UI layouts and reactive bindings ahead of time yields tiny MCU RAM footprints, crisp performance, and clean Rust/C++ interop.

### 2. How Prangri Outperforms or Uses It
Slint is the clearest **Phase 1 GTM wedge** for Prangri. Slint mandates a **commercial license for all embedded deployments** (even open-source/disclosed embedded products fail the GPLv3-vs-commercial wall for proprietary devices). Prangri ships the same Misery-Floor ambition (`<= 32 MiB` SBC, future `RP2350`) under clean-room **`MIT`** with zero embedded royalties, plus sealed Safety Capsules and ADE-grade editor/diff widgets.

### 3. Structural Weaknesses Prangri Refuses to Inherit
Split commercial licensing on embedded hardware, separate `.slint` DSL lock-in decoupled from application type/effect systems, and non-ADE widget scope.

## SWOT Analysis

* **Strengths:** Proven `< 300 KiB` MCU footprint, mature live preview, strong embedded vendor partnerships.
* **Weaknesses:** **Mandatory commercial license for embedded systems**; GPLv3 copyleft trap; separate DSL toolchain.
* **Opportunities:** Embedded Linux / ARM SBC teams seeking an `MIT` alternative are Prangri's strongest external wedge.
* **Threats:** Slint's funding, MCU maturity, and `esp32`/`rp2350` driver head start.

## STRIDE Threat Model

* **Legal / Supply-chain risk:** Accidental embedded deployment under royalty-free desktop terms creates compliance exposure.
* **Spoofing:** Embedded apps still need app-level safety modal occlusion and contrast audits.

## Competitive Positioning and TCO

Low developer friction on MCUs, but recurring commercial per-device or subscription TCO for embedded products. Prangri cuts licensing TCO to `$0` (`MIT`) once `G14` passes on physical SBC hardware.

## Jobs-to-be-Done, Personas, and Switching Costs

Targets industrial, automotive, and IoT teams building touch UIs on MCUs/SBCs. Switching cost from Slint to Prangri is medium (rewrite screens); zero license approval overhead lowers procurement time dramatically.

## Failure-Mode and Effects Analysis (FMEA)

* **Embedded licensing audit failure:** Eliminated completely by Prangri's pure `MIT` license (`P-01`).
* **SBC hardware gap:** Prangri must pass physical Pi Zero 2 W `G14` (`e-pn02`) before claiming parity with Slint on real hardware.

## Go-to-Market (GTM) Strategy

* **Rival wedge:** Slint pairs a `.slint` DSL and MCU demos with dual GPLv3 and paid commercial embedded licenses.
* **Prangri counter-wedge:** Lead directly with **zero embedded commercial royalties** under `MIT`, plus full ADE widget depth (`CodeEditor`, `UnifiedDiff`, `SafetyCapsule`).
* **Adoption hook:** Provide reproducible `512 MiB` ARM SBC KMS/DRM builds and `44`-state `CVD`/`WCAG` audits with zero license-key friction.
