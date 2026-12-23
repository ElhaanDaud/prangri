# Flutter — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** A — Language / DSL + GUI Co-Evolution
* **Canonical Verdict:** `Supersede`
* **License:** `BSD-3-Clause`
* **Upstream:** https://github.com/flutter/flutter

## Overview and Evolutionary Lineage

Google co-evolved **Flutter** with **Dart** to eliminate slow JavaScript-to-native bridges on mobile screens. Early Flutter relied on Skia with runtime shader compilation. Modern Flutter ships **Impeller**, a pre-compiled shader renderer targeting Metal and Vulkan to eliminate frame jank. It exemplifies a self-contained single-codebase rendering pipeline across mobile, desktop, and web.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | Tooling only | `flutter` CLI builds and tests bundles. |
| TUI | None | Not designed for terminal cell rendering. |
| Desktop GUI | Mature | macOS, Linux (`GTK3`), Windows. |
| IDE | Strong | VS Code and IntelliJ hot-reload tooling. |
| Web | Heavy | CanvasKit/Skwasm downloads multi-MB WASM engine. |
| Mobile / Tablet | Primary | Flagship iOS and Android parity with Impeller. |
| TV | Partial | Android TV community paths; no built-in SCC focus proof. |
| SBC / MCU | Poor | Heavy Dart VM and GPU stack miss `512 MiB` SBC limits. |

## How Prangri Surpasses or Uses This

### 1. What Makes Flutter Effective Today
Impeller pre-compiles a bounded shader set to eliminate first-frame stutter. Hot reload gives rapid UI iteration, and the widget tree enforces predictable single-pass layout constraints.

### 2. How Prangri Outperforms or Uses It
Prangri drops the Dart VM, heavy Skia/Impeller binaries, and `GTK3` Linux desktop dependency. It targets `<= 32 MiB` idle `VmRSS` on `512 MiB` SBCs (`Target`), `<= 2.0 MiB` gzip zero-`wgpu` Web with native browser DOM chrome (`Target`), and Shulni (`.sn`) lexical arenas with zero garbage collection.

### 3. Structural Weaknesses Prangri Refuses to Inherit
Garbage-collected runtime pauses, multi-MB browser WASM downloads that break native `Cmd+F` and ARIA semantics, and `GTK3` dynamic linking on Linux.

## SWOT Analysis

* **Strengths:** Mature Impeller renderer, fast mobile ecosystem, hot reload, permissive `BSD-3-Clause` license.
* **Weaknesses:** Heavy idle RAM, large Web bundles, GC runtime, weak native accessibility parity on Web/Linux.
* **Opportunities:** Pre-compiled shader discipline inspires Prangri's static `GLYPH_GRID_WGSL` shader design.
* **Threats:** Developers may expect Flutter-sized third-party widget catalogs.

## STRIDE Threat Model

* **Spoofing:** Custom-drawn widgets can mimic OS dialogs without sealed system chrome.
* **Tampering / DoS:** Deep third-party `pub.dev` plugin graphs enlarge supply-chain attack surface.
* **Disclosure / Elevation:** Unchecked platform channels cross native security boundaries.

## Competitive Positioning and TCO

Zero license fees, but high memory/binary cost on low-end hardware and high maintenance cost for custom desktop/ADE text editors and terminal multiplexers.

## Jobs-to-be-Done, Personas, and Switching Costs

Targets consumer mobile teams shipping cross-platform iOS/Android apps. Switching cost for Flutter teams is high (Dart rewrite); Prangri avoids competing for consumer mobile apps and focuses on developer tools, SBCs, and Sharbh.

## Failure-Mode and Effects Analysis (FMEA)

* **Shader compile stutter:** Mitigated in Flutter by Impeller; mitigated in Prangri by a closed 10-primitive display list and static WGSL.
* **Web accessibility drift:** Flutter Canvas breaks browser text tools; Prangri keeps semantic DOM chrome on Web.

## Go-to-Market (GTM) Strategy

* **Rival wedge:** Google backs Flutter with mobile-first templates, hot reload, and massive `pub.dev` distribution.
* **Prangri counter-wedge:** Avoid consumer mobile races. Lead with `MIT` zero-runtime-bloat `512 MiB` SBC and `<= 2.0 MiB` Web developer-tool surfaces.
* **Adoption hook:** Ship deterministic `0 B JS` proof renders and copy-ready Rust/Shulni scenes that compile without installing Dart or Skia toolchains.
