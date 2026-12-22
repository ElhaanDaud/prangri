# Prangri Sensible Defaults

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Specification
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-22
* **References:** [Principles P-09](../principles/ergonomics.md) | [Principles P-02](../principles/confinement.md) | [Brand Design](../brand/DESIGN.md)

Prangri ships fail-closed, accessible, low-memory defaults with zero configuration files required.

## 1. Built-In Default Table

| Area | Built-In Default | Rationale | Explicit Override |
| :--- | :--- | :--- | :--- |
| Theme polarity | `prangri-dark` (auto-switches with OS polarity) | High contrast (`>= 4.5:1`) with `Indranila` abyss canvas. | `prangri-light`, `hc-dark`, `hc-light` |
| Color-vision safety | `CVD` overlays compiled and verified (`ΔE_OK >= 0.12`) | Safe status and diff reading across protanopia, deuteranopia, tritanopia. | `cvd_safe = true` |
| Motion pacing | `120/200 ms`, `<= 3 Hz` flash, `0 ms` reduced motion | Respects OS accessibility flags automatically. | OS `prefers-reduced-motion` |
| Dormant refresh | `0 Hz`, `0` periodic idle timers | Eliminates background CPU and battery drain (`W1`, `G14`). | Active input or animation event |
| Clipboard handling | Quarantine ON (`64 KiB` SBC cap, no `SVG`, strip HTML/scripts) | Blocks injection vectors by default (`INV-GUI-02`). | Explicit user opt-in only |
| SBC display format | Probe `DRM_FORMAT_C8` + `GAMMA_LUT`; fall back to `RGB565` | Uses lowest VRAM while keeping Safety Capsules legible (`G13`). | Manual format override flag |
| Web rendering | Semantic DOM + static WGSL `GlyphGrid` + `Canvas2D` failover | Preserves native `Cmd+F`, IME, ARIA, and `<= 2.0 MiB` cap (`Target`). | Disable WebGPU for `Canvas2D` |
| Typography | Native OS fonts (`0 B` bundled `OFL-1.1`); `8x16` ROM on SBC | Avoids font license traps and WASM bloat. | User-global font profile |
| TV kiosk mode | Read-only, `<= 2 Hz`, `5%` overscan, OLED shift, `64 pt` focus | Prevents accidental mutations and burn-in (`VER-SURF-49`/`50`). | None on kiosk surface |
| Safety Capsules | Band 2 unoccludable with `[LOW]`/`[MED]`/`[HIGH]`/`[BLKD]` sigils | Repo configs can never hide or spoof risk prompts (`INV-GUI-08`). | Never overridable |

## 2. Fail-Closed Precedence Rules

1. Untrusted repository configs must never weaken clipboard quarantine, CSP headers, Safety Capsule palettes, focus traps, or reduced-motion settings.
2. When an external graphics backend or `GAMMA_LUT` probe fails, step down automatically to the safest deterministic fallback without dropping active sessions.
3. Honor `NO_COLOR`, `TERM=dumb`, and OS reduced-motion/high-contrast flags automatically.
