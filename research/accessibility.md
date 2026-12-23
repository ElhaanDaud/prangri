# Accessibility and Colorimetry Research Brief

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Brief
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-23
* **References:** [Catalog](./catalog.yaml) | [Brand Design](../brand/DESIGN.md) | [P-03 Capsules](../principles/capsules.md) | [P-09 Ergonomics](../principles/ergonomics.md)

This brief documents the colorimetry, text segmentation, and assistive-technology evidence behind `G13`, `VER-SURF-06`, and `VER-SURF-36`.

## Key Findings

* **Contrast floors:** [W3C WCAG 2.1](https://www.w3.org/TR/WCAG21/) (`T2`) mandates `4.5:1` normal text, `7.0:1` high-contrast text, and `3.0:1` UI graphics ratios, enforced post-quantization on `RGB565` and `C8` LUTs.
* **Color-vision deficiency simulation:** [Machado et al. (2009)](https://doi.org/10.1109/TVCG.2009.113) (`T1`) supplies physiological matrices verifying `ΔE_OK >= 0.12` separation across all `44` theme states.
* **Perceptual ramps:** [Ottosson (2020)](https://bottosson.github.io/posts/oklab/) (`T3`) provides the Oklab/OKLCH lightness model used in `brand/tokens.toml`.
* **Grapheme and UTF-16 safety:** [Unicode UAX #29](https://unicode.org/reports/tr29/) (`T2`) separates bytes, code points, and grapheme clusters, driving typed offsets in `pn-layout`.
* **Retained OS accessibility trees:** [AccessKit](https://github.com/AccessKit/accesskit) (`T5`) motivates delta updates with `0 ms` input flush and `<= 15 Hz` stream coalescing.

## Operational Limits

Numerical LUT checks cannot simulate physical panel glare, viewing-angle washout, or OS-native CJK IME preedit timing. Real OS IME checks stay tracked under `PG-DEF-004`.
