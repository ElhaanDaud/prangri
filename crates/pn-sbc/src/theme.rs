//! `G13` 22-theme / 44-state hardware-quantized `C8` and `RGB565` palette audit.

use crate::abi::{RiskTier, sbc_safety_badge};
use crate::color::{BG_CANVAS_SLOT, C8Palette, MAX_PALETTE_ENTRIES, pack_rgb565, unpack_rgb565};

/// Number of canonical Trinity themes materialized for `srx-sbc`.
pub const THEME_COUNT: usize = 22;

/// Reserved `C8` slot for primary foreground text.
pub const SLOT_FG_PRIMARY: u8 = 32;
/// Reserved `C8` slot for muted secondary text.
pub const SLOT_FG_MUTED: u8 = 33;
/// Reserved `C8` slot for active accent highlights.
pub const SLOT_ACCENT: u8 = 34;
/// Reserved `C8` slot for recessed surfaces.
pub const SLOT_BG_RECESSED: u8 = 35;
/// Reserved `C8` slot for borders and dividers.
pub const SLOT_BORDER: u8 = 36;

/// Canonical 22-theme identifier aligned with Sharbh `brand/tokens.toml`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SbcThemeId {
    SharbhDark,
    SharbhLight,
    PatraDark,
    PatraLight,
    SandhyaDark,
    SandhyaLight,
    ShunyaDark,
    ShunyaLight,
    SutraDark,
    SutraLight,
    AranyaDark,
    AranyaLight,
    NalandaDark,
    NalandaLight,
    YantraDark,
    YantraLight,
    ShulniDark,
    ShulniLight,
    PrangriDark,
    PrangriLight,
    HcDark,
    HcLight,
}

/// Complete ordered list of all `22` canonical themes.
pub const ALL_THEMES: [SbcThemeId; THEME_COUNT] = [
    SbcThemeId::SharbhDark,
    SbcThemeId::SharbhLight,
    SbcThemeId::PatraDark,
    SbcThemeId::PatraLight,
    SbcThemeId::SandhyaDark,
    SbcThemeId::SandhyaLight,
    SbcThemeId::ShunyaDark,
    SbcThemeId::ShunyaLight,
    SbcThemeId::SutraDark,
    SbcThemeId::SutraLight,
    SbcThemeId::AranyaDark,
    SbcThemeId::AranyaLight,
    SbcThemeId::NalandaDark,
    SbcThemeId::NalandaLight,
    SbcThemeId::YantraDark,
    SbcThemeId::YantraLight,
    SbcThemeId::ShulniDark,
    SbcThemeId::ShulniLight,
    SbcThemeId::PrangriDark,
    SbcThemeId::PrangriLight,
    SbcThemeId::HcDark,
    SbcThemeId::HcLight,
];

impl SbcThemeId {
    /// Returns the stable kebab-case theme slug.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::SharbhDark => "sharbh-dark",
            Self::SharbhLight => "sharbh-light",
            Self::PatraDark => "patra-dark",
            Self::PatraLight => "patra-light",
            Self::SandhyaDark => "sandhya-dark",
            Self::SandhyaLight => "sandhya-light",
            Self::ShunyaDark => "shunya-dark",
            Self::ShunyaLight => "shunya-light",
            Self::SutraDark => "sutra-dark",
            Self::SutraLight => "sutra-light",
            Self::AranyaDark => "aranya-dark",
            Self::AranyaLight => "aranya-light",
            Self::NalandaDark => "nalanda-dark",
            Self::NalandaLight => "nalanda-light",
            Self::YantraDark => "yantra-dark",
            Self::YantraLight => "yantra-light",
            Self::ShulniDark => "shulni-dark",
            Self::ShulniLight => "shulni-light",
            Self::PrangriDark => "prangri-dark",
            Self::PrangriLight => "prangri-light",
            Self::HcDark => "hc-dark",
            Self::HcLight => "hc-light",
        }
    }

    /// Reports whether this theme uses a dark canvas polarity.
    #[must_use]
    pub const fn is_dark(self) -> bool {
        matches!(
            self,
            Self::SharbhDark
                | Self::PatraDark
                | Self::SandhyaDark
                | Self::ShunyaDark
                | Self::SutraDark
                | Self::AranyaDark
                | Self::NalandaDark
                | Self::YantraDark
                | Self::ShulniDark
                | Self::PrangriDark
                | Self::HcDark
        )
    }

    /// Reports whether this theme is a WCAG AAA high-contrast baseline.
    #[must_use]
    pub const fn is_high_contrast(self) -> bool {
        matches!(self, Self::HcDark | Self::HcLight)
    }

    /// Reports whether elevation drop shadows are permitted for this theme.
    ///
    /// Returns `false` for true-OLED `ShunyaDark` and WCAG AAA high-contrast baselines.
    #[must_use]
    pub const fn allows_elevation_shadow(self) -> bool {
        !matches!(self, Self::ShunyaDark | Self::HcDark | Self::HcLight)
    }

    /// Resolves a theme identifier from its stable kebab-case slug.
    #[must_use]
    pub fn from_slug(slug: &str) -> Option<Self> {
        ALL_THEMES.into_iter().find(|t| t.slug() == slug)
    }
}

/// Core `0xAARRGGBB` semantic colors for one Trinity theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemeSwatches {
    pub bg_canvas: u32,
    pub fg_primary: u32,
    pub fg_muted: u32,
    pub accent: u32,
    pub bg_recessed: u32,
    pub border: u32,
}

/// Returns the deterministic `0xAARRGGBB` swatch set for `id`.
#[must_use]
pub const fn theme_swatches(id: SbcThemeId) -> ThemeSwatches {
    match id {
        SbcThemeId::SharbhDark => ThemeSwatches {
            bg_canvas: 0xFF0E_1116,
            fg_primary: 0xFFF0_F3F8,
            fg_muted: 0xFF9E_A7B8,
            accent: 0xFFD9_7736,
            bg_recessed: 0xFF08_0A0E,
            border: 0xFF2D_3442,
        },
        SbcThemeId::SharbhLight => ThemeSwatches {
            bg_canvas: 0xFFF8_F6F1,
            fg_primary: 0xFF14_171E,
            fg_muted: 0xFF4E_5666,
            accent: 0xFFB3_4E12,
            bg_recessed: 0xFFEC_E8DF,
            border: 0xFFC5_BFA9,
        },
        SbcThemeId::PatraDark => ThemeSwatches {
            bg_canvas: 0xFF14_110E,
            fg_primary: 0xFFF5_EFE4,
            fg_muted: 0xFFB4_A896,
            accent: 0xFFD6_9E36,
            bg_recessed: 0xFF0D_0A08,
            border: 0xFF3A_3228,
        },
        SbcThemeId::PatraLight => ThemeSwatches {
            bg_canvas: 0xFFFB_F7EC,
            fg_primary: 0xFF1C_1610,
            fg_muted: 0xFF5A_4E3F,
            accent: 0xFF96_5D0E,
            bg_recessed: 0xFFF0_E9D8,
            border: 0xFFC9_BFA6,
        },
        SbcThemeId::SandhyaDark => ThemeSwatches {
            bg_canvas: 0xFF10_111D,
            fg_primary: 0xFFEC_EEFA,
            fg_muted: 0xFF9C_A2C2,
            accent: 0xFFB0_89FF,
            bg_recessed: 0xFF0A_0B14,
            border: 0xFF2E_3252,
        },
        SbcThemeId::SandhyaLight => ThemeSwatches {
            bg_canvas: 0xFFF4_F4FB,
            fg_primary: 0xFF16_1829,
            fg_muted: 0xFF4E_5370,
            accent: 0xFF5A_32A3,
            bg_recessed: 0xFFE6_E7F4,
            border: 0xFFB9_BCD4,
        },
        SbcThemeId::ShunyaDark => ThemeSwatches {
            bg_canvas: 0xFF00_0000,
            fg_primary: 0xFFF2_F2F2,
            fg_muted: 0xFF9E_9E9E,
            accent: 0xFFE0_C280,
            bg_recessed: 0xFF08_0808,
            border: 0xFF2C_2C2C,
        },
        SbcThemeId::ShunyaLight => ThemeSwatches {
            bg_canvas: 0xFFFC_FCFA,
            fg_primary: 0xFF12_1212,
            fg_muted: 0xFF52_5252,
            accent: 0xFF70_5010,
            bg_recessed: 0xFFEF_EFEA,
            border: 0xFFC8_C8C0,
        },
        SbcThemeId::SutraDark => ThemeSwatches {
            bg_canvas: 0xFF12_1410,
            fg_primary: 0xFFEC_EFE6,
            fg_muted: 0xFFA2_AA98,
            accent: 0xFFA8_C268,
            bg_recessed: 0xFF0B_0D09,
            border: 0xFF31_382B,
        },
        SbcThemeId::SutraLight => ThemeSwatches {
            bg_canvas: 0xFFF5_F7F0,
            fg_primary: 0xFF17_1C14,
            fg_muted: 0xFF4E_5746,
            accent: 0xFF45_611A,
            bg_recessed: 0xFFE8_ECE0,
            border: 0xFFBD_C6B2,
        },
        SbcThemeId::AranyaDark => ThemeSwatches {
            bg_canvas: 0xFF0D_1512,
            fg_primary: 0xFFE8_F4EE,
            fg_muted: 0xFF98_B2A6,
            accent: 0xFF4E_C990,
            bg_recessed: 0xFF07_0D0A,
            border: 0xFF25_3D33,
        },
        SbcThemeId::AranyaLight => ThemeSwatches {
            bg_canvas: 0xFFF1_F8F4,
            fg_primary: 0xFF10_2019,
            fg_muted: 0xFF42_5C50,
            accent: 0xFF17_6E47,
            bg_recessed: 0xFFE2_EFE8,
            border: 0xFFB0_C9BC,
        },
        SbcThemeId::NalandaDark => ThemeSwatches {
            bg_canvas: 0xFF17_110F,
            fg_primary: 0xFFF7_ECE6,
            fg_muted: 0xFFB8_9F94,
            accent: 0xFFE0_7A54,
            bg_recessed: 0xFF0F_0A08,
            border: 0xFF42_2F29,
        },
        SbcThemeId::NalandaLight => ThemeSwatches {
            bg_canvas: 0xFFFA_F3EE,
            fg_primary: 0xFF21_1510,
            fg_muted: 0xFF63_483E,
            accent: 0xFF9E_3D1C,
            bg_recessed: 0xFFF0_E4DC,
            border: 0xFFC9_B4A8,
        },
        SbcThemeId::YantraDark => ThemeSwatches {
            bg_canvas: 0xFF0C_1418,
            fg_primary: 0xFFE8_F4F8,
            fg_muted: 0xFF92_AEBA,
            accent: 0xFF42_B8C9,
            bg_recessed: 0xFF06_0C0F,
            border: 0xFF24_3A45,
        },
        SbcThemeId::YantraLight => ThemeSwatches {
            bg_canvas: 0xFFF0_F7FA,
            fg_primary: 0xFF0E_1E26,
            fg_muted: 0xFF3F_5A66,
            accent: 0xFF0E_6675,
            bg_recessed: 0xFFE0_ECF2,
            border: 0xFFAE_C6D1,
        },
        SbcThemeId::ShulniDark => ThemeSwatches {
            bg_canvas: 0xFF14_1018,
            fg_primary: 0xFFF4_ECF8,
            fg_muted: 0xFFB0_9EB8,
            accent: 0xFFE8_5E54,
            bg_recessed: 0xFF0C_090F,
            border: 0xFF3A_2D45,
        },
        SbcThemeId::ShulniLight => ThemeSwatches {
            bg_canvas: 0xFFF8_F3FA,
            fg_primary: 0xFF1C_1224,
            fg_muted: 0xFF5A_4769,
            accent: 0xFFA8_271E,
            bg_recessed: 0xFFEC_E3F0,
            border: 0xFFC4_B2CF,
        },
        SbcThemeId::PrangriDark => ThemeSwatches {
            bg_canvas: 0xFF05_1925,
            fg_primary: 0xFFEB_F3F9,
            fg_muted: 0xFF9E_ADB7,
            accent: 0xFFED_9C0A,
            bg_recessed: 0xFF03_0F17,
            border: 0xFF6C_7F8A,
        },
        SbcThemeId::PrangriLight => ThemeSwatches {
            bg_canvas: 0xFFE4_F4FF,
            fg_primary: 0xFF0D_171E,
            fg_muted: 0xFF47_555D,
            accent: 0xFF7F_5600,
            bg_recessed: 0xFFD5_ECFC,
            border: 0xFF4B_5961,
        },
        SbcThemeId::HcDark => ThemeSwatches {
            bg_canvas: 0xFF00_0000,
            fg_primary: 0xFFFF_FFFF,
            fg_muted: 0xFFD9_D9D9,
            accent: 0xFFFF_D400,
            bg_recessed: 0xFF00_0000,
            border: 0xFFFF_FFFF,
        },
        SbcThemeId::HcLight => ThemeSwatches {
            bg_canvas: 0xFFFF_FFFF,
            fg_primary: 0xFF00_0000,
            fg_muted: 0xFF26_2626,
            accent: 0xFF00_3399,
            bg_recessed: 0xFFF2_F2F2,
            border: 0xFF00_0000,
        },
    }
}

/// Builds a bounded `C8` palette for `id` with slot `0` reserved and sealed Safety Capsule banks.
///
/// Bank layout matches [`sbc_safety_badge`]:
/// * Slots `0..16`: normal Safety Capsule bank (`Low`, `Medium`, `High`, `Blocked`).
/// * Slots `16..32`: color-vision-deficiency (`CVD`) Safety Capsule bank.
/// * Slots `32..=36`: semantic theme slots (`fg_primary`, `fg_muted`, `accent`, `bg_recessed`, `border`).
#[must_use]
pub fn build_theme_palette(id: SbcThemeId) -> C8Palette {
    let sw = theme_swatches(id);
    let mut palette = C8Palette::new(sw.bg_canvas);

    // Bank 0 (normal): Low (0..4) reuses slot 0 as bg_canvas.
    let entries: [u32; 36] = [
        // 1..=3: Low normal fg, border, pad
        sw.fg_primary,
        sw.border,
        sw.border,
        // 4..=7: Medium normal bg, fg, border, pad
        0xFF3B_2A08,
        0xFFFF_E699,
        0xFFD4_A024,
        sw.border,
        // 8..=11: High normal bg, fg, border, pad
        0xFF4A_1218,
        0xFFFF_E0E4,
        0xFFE0_4F5F,
        sw.border,
        // 12..=15: Blocked normal bg, fg, border, pad
        0xFF1A_0A26,
        0xFFFF_FFFF,
        0xFFD0_80FF,
        sw.border,
        // 16..=19: Low CVD bg, fg, border, pad (navy / ice-white)
        0xFF0A_2540,
        0xFFE8_F4FF,
        0xFF4E_A1FF,
        sw.border,
        // 20..=23: Medium CVD bg, fg, border, pad (ochre / pale yellow)
        0xFF3D_2400,
        0xFFFF_F2B2,
        0xFFF5_B700,
        sw.border,
        // 24..=27: High CVD bg, fg, border, pad (burnt orange / pale peach)
        0xFF47_1A00,
        0xFFFF_E8D6,
        0xFFFF_7A29,
        sw.border,
        // 28..=31: Blocked CVD bg, fg, border, pad (black / white / yellow)
        0xFF00_0000,
        0xFFFF_FFFF,
        0xFFFF_D400,
        sw.border,
        // 32..=36: semantic theme slots
        sw.fg_primary,
        sw.fg_muted,
        sw.accent,
        sw.bg_recessed,
        sw.border,
    ];

    for color in entries {
        let _ = palette.push(color);
    }
    palette
}

/// Extracts `(r, g, b)` channels from a `0xAARRGGBB` word.
#[must_use]
pub const fn argb_to_rgb(argb: u32) -> (u8, u8, u8) {
    (
        ((argb >> 16) & 0xFF) as u8,
        ((argb >> 8) & 0xFF) as u8,
        (argb & 0xFF) as u8,
    )
}

/// Quantizes a `0xAARRGGBB` color through `RGB565` pack and unpack rounding.
#[must_use]
pub const fn quantize_rgb565_rgb(argb: u32) -> (u8, u8, u8) {
    let (r, g, b) = argb_to_rgb(argb);
    unpack_rgb565(pack_rgb565(r, g, b))
}

fn srgb_channel_to_linear(channel: u8) -> f64 {
    let c = f64::from(channel) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Computes WCAG 2.1 relative luminance for an 8-bit sRGB tuple.
#[must_use]
pub fn relative_luminance(rgb: (u8, u8, u8)) -> f64 {
    0.2126 * srgb_channel_to_linear(rgb.0)
        + 0.7152 * srgb_channel_to_linear(rgb.1)
        + 0.0722 * srgb_channel_to_linear(rgb.2)
}

/// Computes WCAG 2.1 contrast ratio (`1.0..=21.0`) between two sRGB tuples.
#[must_use]
pub fn contrast_ratio(a: (u8, u8, u8), b: (u8, u8, u8)) -> f64 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// Computes WCAG 2.1 contrast ratio after hardware `RGB565` quantization.
#[must_use]
pub fn quantized_contrast_ratio(fg_argb: u32, bg_argb: u32) -> f64 {
    contrast_ratio(quantize_rgb565_rgb(fg_argb), quantize_rgb565_rgb(bg_argb))
}

/// Aggregate result of the `G13` 22-theme / 44-state post-quantization audit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QuantizedPaletteAuditReport {
    pub states_checked: usize,
    pub min_fg_canvas_ratio: f64,
    pub min_capsule_ratio: f64,
    pub hc_aaa_passed: bool,
    pub all_aa_passed: bool,
    pub all_under_256_slots: bool,
    pub passed: bool,
}

/// Audits all `22` themes x `2` `cvd_safe` modes (`44` states) after `RGB565` quantization.
#[must_use]
pub fn audit_all_quantized_themes() -> QuantizedPaletteAuditReport {
    let tiers = [
        RiskTier::Low,
        RiskTier::Medium,
        RiskTier::High,
        RiskTier::Blocked,
    ];
    let mut states_checked = 0usize;
    let mut min_fg_canvas_ratio = 21.0_f64;
    let mut min_capsule_ratio = 21.0_f64;
    let mut hc_aaa_passed = true;
    let mut all_aa_passed = true;
    let mut all_under_256_slots = true;

    for id in ALL_THEMES {
        let swatches = theme_swatches(id);
        let palette = build_theme_palette(id);
        if palette.len() > MAX_PALETTE_ENTRIES
            || palette.get(BG_CANVAS_SLOT) != Some(swatches.bg_canvas)
        {
            all_under_256_slots = false;
        }
        let fg_ratio = quantized_contrast_ratio(swatches.fg_primary, swatches.bg_canvas);
        if fg_ratio < min_fg_canvas_ratio {
            min_fg_canvas_ratio = fg_ratio;
        }
        for cvd_safe in [false, true] {
            states_checked = states_checked.saturating_add(1);
            if fg_ratio < 4.5 {
                all_aa_passed = false;
            }
            if id.is_high_contrast() && fg_ratio < 7.0 {
                hc_aaa_passed = false;
            }
            for tier in tiers {
                let badge = sbc_safety_badge(tier as u32, cvd_safe);
                let (Some(bg), Some(fg)) =
                    (palette.get(badge.bg_lut_idx), palette.get(badge.fg_lut_idx))
                else {
                    all_aa_passed = false;
                    hc_aaa_passed = false;
                    continue;
                };
                let ratio = quantized_contrast_ratio(fg, bg);
                if ratio < min_capsule_ratio {
                    min_capsule_ratio = ratio;
                }
                if ratio < 4.5 {
                    all_aa_passed = false;
                }
                if id.is_high_contrast() && ratio < 7.0 {
                    hc_aaa_passed = false;
                }
            }
        }
    }

    let passed =
        states_checked == THEME_COUNT * 2 && all_under_256_slots && all_aa_passed && hc_aaa_passed;

    QuantizedPaletteAuditReport {
        states_checked,
        min_fg_canvas_ratio,
        min_capsule_ratio,
        hc_aaa_passed,
        all_aa_passed,
        all_under_256_slots,
        passed,
    }
}

#[cfg(test)]
mod shadow_tests {
    use super::SbcThemeId;

    #[test]
    fn elevation_shadows_blocked_for_shunya_dark_and_high_contrast() {
        assert!(!SbcThemeId::ShunyaDark.allows_elevation_shadow());
        assert!(!SbcThemeId::HcDark.allows_elevation_shadow());
        assert!(!SbcThemeId::HcLight.allows_elevation_shadow());
        assert!(SbcThemeId::SharbhDark.allows_elevation_shadow());
        assert!(SbcThemeId::SharbhLight.allows_elevation_shadow());
        assert!(SbcThemeId::PrangriDark.allows_elevation_shadow());
        assert!(SbcThemeId::ShulniDark.allows_elevation_shadow());
    }
}
