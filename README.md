<p align="left">
  <img src="./brand/assets/mark.svg" alt="Prangri geometric mark: left aegis-spear spine, upright crescent moon, and right cosmic sapphire wing blades" width="76" />
</p>

# Prangri

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Scaffold
* **Standard:** ASD-STE100 Issue 9

> [!NOTE]
> **Release status (`VERSION 0.0.1`):** This repository holds the Wave 0 SBC probe, Wave 2 `srx-sbc` core, ABI headers, specifications, brand assets, theme tokens, seven pure-Rust runtime crates, and the dedicated static website ([prangri.sharbh.dev](https://prangri.sharbh.dev/)) for **Prangri (`pg`)**. The Shulni compiler (`srx-sn`) lives in [SharbhDev/shulni](https://github.com/SharbhDev/shulni).

**Prangri (`pg`)** is the pure-Rust GPU GUI toolkit in the **Sharbh Trinity**. It forms the **Left Wing (*Vamacara / Aghora*)** paired with **Sharbh (`sr` / `srx`)** and **Shulni (`sn` / `.sn`)**.

---

## Core Design Pillars

* **Zero Electron bloat:** Render native desktop interfaces on the GPU with low idle RSS and deterministic frame timing.
* **Hostile-boundary defense:** Treat OS events, clipboard bytes, fonts, and embedded views as untrusted input. Isolate and validate fail-closed.
* **Accessible Safety Capsules:** Keep high-contrast, colorblind-safe, and keyboard-reachable security boundaries locked across all themes.
* **Clean-room license boundary:** Build in pure Rust under `MIT` with permissive dependencies only.

## Repository Structure

| Path | Purpose |
| :--- | :--- |
| `brand/assets/` | Official Prangri hero, face card, emblem, app icon, vector marks, and Trinity banners. |
| `brand/social/` | Platform-sized social media kits for X, YouTube, Instagram, Threads, and LinkedIn. |
| `brand/themes/prangri.toml` | Canonical `prangri-dark` and `prangri-light` OKLCH theme definitions. |
| `brand/drafts/` | Archived visual drafts and exploration renders for Prangri. |
| `design/` | Toolkit architecture briefs, layout studies, website design, and competitive audits (`gui.md`, `portal.md`, `renderer.md`, `sbc.md`). |
| `specs/` | Normative scene-graph, GPU compositor, input, accessibility, and SBC specifications (`renderer.md`, `sbc.md`). |
| `adr/` | Architecture Decision Records (`0001-toolkit.md`, `0002-sbc-architecture.md`). |
| `probes/sbc/` | Wave 0 throwaway KMS/DRM probe (`main.sn` and `main.c`, `<= 300 LOC`). |
| `wave2/sbc/` | Wave 2 `srx-sbc` core (`sbc.sn`), tracked ABI header (`abi/sbc.h`), and UBSan harness (`sbc_harness.c`). |
| `crates/` | Pure-Rust toolkit crates (`pg-core` display list IR, overlay stack, TV tile focus grid, `AccessKit` coalescer, telemetry sink; `pg-layout` integer Flex/Split tree, reactive `SignalGraph`, typed text offsets, `HeightIndex`; `pg-platform` clipboard quarantine, SHM seqlock, `UiStateStore`, CUJ 2 GPU recovery, `KeybindingResolver`, `GlyphRasterizer`; `pg-render` 3-band software compositor, LRU vector tile cache, frame pacer, `WebGPU` failover; `pg-sbc` blitter, font ROM, dirty-row grid, `W2` 4-pane scene, `G13` 44-state theme audit, `DisplaySurface`, `W1`–`W4`/`G14` gates, hostile input sanitizer, `FocusRing`, `SbcHost`, PPM export, `srx-sbc` CLI, Wave 2 ABI parity; `pg-seam` `StranglerSeam`, retained arenas, `AtlasSlab`, `SeamHost`; `pg-shell` integrated `PrangriWorkbench`, 16-gate suite, and `srx-gui` CLI; and `pg-web` zero-`wgpu` `GLYPH_GRID_WGSL` packer, `Canvas2dBackend`, DOM IME/ARIA/search bridge, and `VER-SURF-67` CSP guards), plus the isolated static site generator `pg-site` (`exclude = ["crates/pg-site"]`). |

## Why the Name Prangri?

<p align="center">
  <img src="./brand/assets/hero.jpg" alt="Prangri: Eight-armed cosmic sapphire-blue winged living-human goddess with hooked raptor wings, viewer-right silver crescent moon, bare-neck cobra, single Mundamala skull garland, and four winged companions over a burning coastal obsidian fortress and storm-ocean" width="100%" />
</p>

<p align="center">
  <img src="./brand/assets/face.jpg" alt="Prangri close-up dark-oil face card portrait in cosmic sapphire-blue living-human realism with viewer-right silver crescent moon and bare-neck cobra" width="360" />
</p>

In classical Indian iconography, **Pratyangira** (*Maha-Pratyangira*) forms the fierce second wing of Sharabheshwara. In the Sharbh Trinity, Prangri stands for the Left-Hand Path (*Vamacara / Aghora*): confronting untrusted external inputs directly and keeping every rendered surface strictly contained.

<p align="center">
  <img src="./brand/assets/trinity-banner.jpg" alt="Sharbh Trinity banner showing emerald-green winged Shulni on the viewer-left, marbled emerald-sapphire Sharbh at the center apex, and cosmic sapphire-blue winged Prangri on the viewer-right" width="100%" />
</p>

## Documentation, Community, and License

| Document | Contents |
| :--- | :--- |
| [AGENTS.md](./AGENTS.md) | Clean-room rules, license allowlist, naming, and ASD-STE100 standard. |
| [design/README.md](./design/README.md) | Design documents and toolkit architecture index. |
| [specs/README.md](./specs/README.md) | Normative `pg` toolkit specification index. |
| [adr/README.md](./adr/README.md) | Architecture Decision Records index. |
| [CONTRIBUTING.md](./CONTRIBUTING.md) | Contribution workflow, commit signing, and review rules. |
| [SECURITY.md](./SECURITY.md) | Vulnerability reporting process and security scope. |
| [CONDUCT.md](./CONDUCT.md) | Community code of conduct. |
| [SUPPORT.md](./SUPPORT.md) | Help channels and maintainer contact details. |
| [GOVERNANCE.md](./GOVERNANCE.md) | Project governance and maintainer model. |
| [MAINTAINERS.md](./MAINTAINERS.md) | Current maintainers and contact addresses. |
| [CHANGELOG.md](./CHANGELOG.md) | SemVer release and scaffold history. |
| [LICENSE](./LICENSE) | MIT License (`Copyright (c) 2026 Sarvex ☠ Jatasra`). |
