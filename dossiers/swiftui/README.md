# SwiftUI — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** A — Language / DSL + GUI Co-Evolution
* **Canonical Verdict:** `Disqualified`
* **License:** Proprietary (Apple)
* **Upstream:** https://developer.apple.com/xcode/swiftui/

## Overview and Evolutionary Lineage

Apple co-designed **SwiftUI** directly with **Swift** compiler features: result builders, opaque return types, and property wrappers. Instead of passing a generic widget tree, SwiftUI encodes view structure inside static generic value types for minimal diffing overhead and native OS accessibility across Apple devices.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | None | GUI framework only. |
| TUI | None | Not applicable. |
| Desktop GUI | macOS only | Tightly bound to AppKit/Metal. |
| IDE | Xcode only | Live previews locked to macOS Xcode. |
| Web | None | No official browser target. |
| Mobile / Tablet | iOS / iPadOS | Flagship native parity. |
| TV | tvOS | First-class `10-foot` focus engine. |
| SBC / MCU | None | Closed proprietary OS runtime. |

## How Prangri Surpasses or Uses This

### 1. What Makes SwiftUI Effective Today
Value-type view identity, compile-time layout DSLs, and tight OS accessibility/IME integration deliver smooth native UX with minimal boilerplate.

### 2. How Prangri Outperforms or Uses It
Prangri rejects proprietary single-vendor lock-in (`P-01`). It studies SwiftUI's value-type diffing and predictable focus model as clean-room concepts while shipping portable `MIT` crates and Shulni (`.sn`) across Linux, Windows, macOS, Web, TV, and `512 MiB` SBCs.

### 3. Structural Weaknesses Prangri Refuses to Inherit
Closed source implementation, undocumented runtime diff heuristics, and zero Linux/Windows/Web/SBC portability.

## SWOT Analysis

* **Strengths:** Best-in-class Apple OS integration, crisp CoreText shaping, strong accessibility defaults.
* **Weaknesses:** Single-vendor lock-in, opaque runtime bugs tied to OS upgrades, proprietary license.
* **Opportunities:** Demonstrates why co-designing Shulni (`.sn`) types with Prangri layout reduces boilerplate.
* **Threats:** On macOS alone, native SwiftUI sets high polish expectations for IME and text fidelity.

## STRIDE Threat Model

* **Repudiation / Opacity:** Closed binary framework prevents auditing focus, clipboard, or modal occlusion internals.
* **Platform lock-in risk:** OS-coupled behavior shifts silently across major macOS/iOS releases.

## Competitive Positioning and TCO

Zero runtime fee on Apple hardware, but infinite TCO for cross-platform Linux, Windows, Web, and embedded products.

## Jobs-to-be-Done, Personas, and Switching Costs

Serves Apple-only app teams. Prangri does not target Apple-only apps; it targets cross-platform developer tools, Sharbh, and embedded Linux.

## Failure-Mode and Effects Analysis (FMEA)

* **Vendor lock-in:** Eliminated by `MIT` licensing and `StranglerSeam` portability.
* **Opaque layout bugs:** Mitigated in Prangri by integer Flex/Split trees and deterministic `pn-diff` tests.

## Go-to-Market (GTM) Strategy

* **Rival wedge:** Apple ties SwiftUI directly to Xcode, macOS/iOS SDK distribution, and first-party hardware defaults.
* **Prangri counter-wedge:** Win cross-platform Linux, Windows, Web, TV, and embedded SBC teams excluded by Apple lock-in and proprietary terms.
* **Adoption hook:** Offer permissive `MIT` licensing, reproducible CLI builds, and automated `G13`/`G14` gates on open hardware.
