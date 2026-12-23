# LVGL 9 — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** C — Misery-Floor, Embedded, and Multi-Surface Toolkits
* **Canonical Verdict:** `Supersede`
* **License:** `MIT` (C library)
* **Upstream:** https://github.com/lvgl/lvgl

## Overview and Evolutionary Lineage

**LVGL (Light and Versatile Graphics Library)** is the dominant open-source C embedded GUI library. **LVGL 9** scales from tiny `64–512 KiB` RAM microcontrollers (`ESP32`, STM32) to embedded Linux dashboards with partial-damage rendering, `RGB565` support, hardware 2D acceleration (NXP PXP/VGLite, ARM Helium), and rotary-crown input.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | None | Embedded graphics library. |
| TUI | None | Pixel framebuffer focus. |
| Desktop GUI | Simulator | SDL/DRM host simulator only; no native ADE IME or `AccessKit`. |
| IDE | Third-party | SquareLine Studio (commercial) and vendor tools. |
| Web | Demo only | Emscripten framebuffer canvas. |
| Mobile / Tablet | None | Embedded touchscreen focus. |
| TV | Limited | Automotive/appliance dashboards. |
| SBC / MCU | Industry standard | `64–512 KiB` RAM *(Vendor measured)*, KMS/DRM, `RGB565`, rotary input. |

## How Prangri Surpasses or Uses This

### 1. What Makes LVGL 9 Effective Today
`MIT` license with zero embedded royalties, tiny static RAM footprints, mature display-driver ecosystem, `RGB565` partial-damage rendering, and strong hardware-vendor support.

### 2. How Prangri Outperforms or Uses It
Prangri matches LVGL's `MIT` embedded freedom while eliminating C memory-safety risks (`#![forbid(unsafe_code)]` Rust cores and arena/effect-checked Shulni `.sn`), adding `44`-state `WCAG`/`CVD` quantized Safety Capsule proofs (`G13`), native desktop/Web/TV continuity behind `StranglerSeam`, and ADE widgets (`CodeEditor`, `UnifiedDiff`, `CommandPalette`).

### 3. Structural Weaknesses Prangri Refuses to Inherit
Raw C pointer/UB attack surface, lack of screen-reader/`AccessKit` and CJK IME maturity, and separation between embedded HMI code and desktop/web ADE apps.

## SWOT Analysis

* **Strengths:** Dominant `MIT` MCU/MPU ecosystem, proven `RGB565` performance, zero commercial licensing trap.
* **Weaknesses:** Unsafe C codebase, weak desktop/Web/IDE/accessibility support, no hostile-input quarantine model.
* **Opportunities:** Proves `MIT` embedded GUIs win broad adoption without `Slint`-style commercial walls.
* **Threats:** Massive driver ecosystem makes LVGL hard to displace on sub-`1 MiB` MCUs today.

## STRIDE Threat Model

* **Tampering / Elevation:** C buffer overflows in font, image, or input decoders create RCE risk on connected HMIs.
* **Spoofing:** No built-in unoccludable `Safety Capsule` overlay layer.

## Competitive Positioning and TCO

Zero license fee; low BOM hardware cost on MCUs; higher security-audit and desktop-porting TCO when products expand to web, desktop, or security-critical terminals.

## Jobs-to-be-Done, Personas, and Switching Costs

Targets firmware and embedded Linux engineers. For `512 MiB` ARM SBCs needing terminal/diff/security UIs, Prangri offers stronger memory safety and multi-surface reuse.

## Failure-Mode and Effects Analysis (FMEA)

* **Buffer-overflow parser crash:** Mitigated in Prangri by bounds-checked Rust / `.sn` cores and `64 KiB` input caps (`INV-GUI-02`).
* **Unreadable `RGB565` status badges:** Mitigated by `G13` post-quantization contrast audits.

## Go-to-Market (GTM) Strategy

* **Rival wedge:** LVGL dominates MCU and RTOS displays via `MIT` C portability, vendor BSP integrations, and drag-and-drop designers.
* **Prangri counter-wedge:** Serve Linux ARM SBCs (`512 MiB`) and desktop/Web companions with memory-safe `#![forbid(unsafe_code)]` Rust and Shulni (`.sn`) logic sharing one ABI.
* **Adoption hook:** Market single-codebase `SafetyCapsule` and `G13` `RGB565`/`C8` palettes shared identically from kiosk SBC to desktop ADE.
