# Dioxus / Blitz — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** C — Misery-Floor, Embedded, and Multi-Surface Toolkits
* **Canonical Verdict:** `Supersede`
* **License:** `MIT OR Apache-2.0` (`Blitz` pulls **`MPL-2.0` `Stylo`** CSS engine)
* **Upstream:** https://github.com/DioxusLabs/blitz

## Overview and Evolutionary Lineage

**Dioxus** offers a full-stack React-like `rsx!` macro across Web, Desktop, Mobile, and TUI. To escape heavy Chromium WebViews on desktop, Dioxus created **Blitz**: a modular native HTML/CSS engine combining **`taffy`** (Flex/Grid), Servo's **`Stylo`** (CSS cascade), and `wgpu`/`Vello` rendering.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | Tooling | `dx` CLI bundler and hot reload. |
| TUI | Separate | Dioxus TUI renderer (experimental). |
| Desktop GUI | Evolving | Blitz native HTML/CSS or OS WebView. |
| IDE | Weak | Not engineered for `120 Hz` PTY floods or `100,000`-line code editors. |
| Web | Flagship | Native browser DOM (`wasm32`) with small core. |
| Mobile / Tablet | Active | WebView or evolving native renderer. |
| TV | Limited | CSS-based layouts possible; no SCC focus proofs. |
| SBC / MCU | Poor | HTML/CSS cascade + `Stylo` + `wgpu` misses `<= 32 MiB` SBC floor. |

## How Prangri Surpasses or Uses This

### 1. What Makes Dioxus / Blitz Effective Today
Native browser DOM efficiency on Web validates Prangri's own `pn-web` DOM-chrome choice. Blitz proves modular HTML/CSS rendering (`taffy` + GPU) can shrink desktop footprints relative to Electron.

### 2. How Prangri Outperforms or Uses It
Prangri strictly excludes **`Stylo` (`MPL-2.0`)** under its closed SPDX allowlist (`P-01`). It drops full HTML/CSS parsing overhead entirely, using a closed `10`-primitive `SrxDisplayList`, integer Flex/Split layouts, sealed `44`-state Safety Capsules, zero-`wgpu` Web (`pn-web`), and `<= 32 MiB` SBC KMS/DRM rendering (`pn-sbc`).

### 3. Structural Weaknesses Prangri Refuses to Inherit
Transitive **`MPL-2.0`** licensing from Servo `Stylo`, broad HTML/CSS parser attack surface, and reliance on OS WebViews for mature desktop compatibility.

## SWOT Analysis

* **Strengths:** Familiar React-like DX, strong Web DOM target, modular `taffy` + `Vello` ambition, active community.
* **Weaknesses:** **`MPL-2.0` `Stylo` dependency**, large CSS/HTML complexity surface, immature desktop IME/`AccessKit` on Blitz.
* **Opportunities:** Validates native browser DOM chrome for Web instead of shipping heavy WASM canvas engines.
* **Threats:** Fast web-developer adoption for cross-platform CRUD dashboards.

## STRIDE Threat Model

* **License contamination:** Pulling `Stylo` (`MPL-2.0`) violates clean-room `MIT`/`Apache-2.0` allowlists.
* **Tampering / DoS:** Parsing arbitrary HTML/CSS expands attack surface relative to a closed 10-primitive display list.

## Competitive Positioning and TCO

Low onboarding cost for React developers; higher license-audit and security-hardening TCO for strict `MIT` or embedded/ADE targets.

## Jobs-to-be-Done, Personas, and Switching Costs

Targets web-first Rust teams building CRUD apps across Web and Desktop. Prangri serves systems/ADE/embedded teams who want zero CSS/HTML parser overhead and strict `MIT` licensing.

## Failure-Mode and Effects Analysis (FMEA)

* **SPDX CI rejection (`MPL-2.0`):** Prevented in Prangri by `cargo-deny` and zero external runtime deps (`P-01`).
* **Parser bloat on SBC:** Eliminated by integer `LayoutTree` and closed 10-primitive IR.

## Go-to-Market (GTM) Strategy

* **Rival wedge:** Dioxus attracts Web developers to Rust with HTML/CSS familiarity and cross-platform Blitz experiments.
* **Prangri counter-wedge:** Avoid `MPL-2.0` `Stylo` license risk and CSS layout complexity for security-critical ADE and `512 MiB` SBC interfaces.
* **Adoption hook:** Offer closed-allowlist `MIT` crates, predictable integer Flex/Split geometry, and deterministic pixel-diff testing via `pn-diff`.
