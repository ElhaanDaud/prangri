# Compose Multiplatform — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** A — Language / DSL + GUI Co-Evolution
* **Canonical Verdict:** `Supersede`
* **License:** `Apache-2.0`
* **Upstream:** https://github.com/JetBrains/compose-multiplatform

## Overview and Evolutionary Lineage

Google and JetBrains built **Jetpack Compose** and **Compose Multiplatform (CMP)** around a **Kotlin compiler plugin** that transforms composable functions into positional memoization calls over a flat gap-buffer slot table. **Skiko** binds Kotlin/JVM and Kotlin/Native to Google's **Skia** 2D engine across Desktop, iOS, and Web.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | Tooling only | Gradle build pipeline. |
| TUI | Community | Not a primary surface. |
| Desktop GUI | Mature | macOS, Linux, Windows via JVM + Skiko. |
| IDE | Strong | IntelliJ/Android Studio live previews. |
| Web | Heavy | Kotlin/WASM + Skia canvas bundle. |
| Mobile / Tablet | Strong | Native Android; growing iOS parity. |
| TV | Android TV | `10-foot` support on Android. |
| SBC / MCU | Poor | JVM/Skia footprint far exceeds `512 MiB` SBC limits. |

## How Prangri Surpasses or Uses This

### 1. What Makes Compose Multiplatform Effective Today
Positional slot-table memoization avoids heavy virtual-DOM allocations while keeping reactive UI code readable and testable. `Apache-2.0` licensing enables commercial adoption.

### 2. How Prangri Outperforms or Uses It
Prangri removes the JVM, Kotlin runtime, Gradle toolchain, and C++ Skia binary weight. Its flat-slab arena model applies the same cache-friendly contiguous-memory insight without garbage collection, targeting `<= 32 MiB` SBCs (`Target`) and zero-`wgpu` Web (`<= 2.0 MiB` gzip, `Target`).

### 3. Structural Weaknesses Prangri Refuses to Inherit
Managed-runtime memory overhead, heavy Skia C++ build/binary weight, and canvas-only Web rendering that degrades native browser text tools.

## SWOT Analysis

* **Strengths:** Strong compiler-plugin ergonomics, JetBrains/Google backing, permissive `Apache-2.0` license.
* **Weaknesses:** Heavy JVM/Skia RSS, slow cold start on desktop, large WASM payload.
* **Opportunities:** Contiguous slot-table storage directly informs Prangri's `SN-PREREQ-2` handle-indexed flat-slab ABI.
* **Threats:** Mature enterprise adoption on Android + Desktop teams.

## STRIDE Threat Model

* **Tampering / DoS:** Deep Gradle/Maven dependency trees expose build-time supply-chain risks.
* **Memory safety:** C++ Skia layer introduces native memory-safety exposure compared to `#![forbid(unsafe_code)]` cores.

## Competitive Positioning and TCO

Permissive license, moderate-to-high infra/memory cost on constrained hardware, and large developer runtime footprint relative to pure Rust or Shulni.

## Jobs-to-be-Done, Personas, and Switching Costs

Serves Kotlin/Android teams extending mobile apps to desktop and web. High switching cost to Rust/Shulni for JVM organizations.

## Failure-Mode and Effects Analysis (FMEA)

* **Cold-start latency:** Mitigated in Prangri by native Rust / C11 binaries with zero VM warmup.
* **Canvas-only Web friction:** Mitigated in Prangri by semantic DOM chrome (`pn-web`).

## Go-to-Market (GTM) Strategy

* **Rival wedge:** JetBrains targets existing Kotlin and Android organizations with shared Compose code across desktop and mobile.
* **Prangri counter-wedge:** Target systems, embedded, and AI-agent teams that reject JVM startup RAM and heavy Skiko/Skia Web payloads.
* **Adoption hook:** Demonstrate `0 Hz` dormant CPU, zero JVM dependency, and strict `MIT` licensing across six surfaces.
