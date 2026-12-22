use crate::core::error::SiteError;
use crate::core::png::{
    encode_indexed_c8, encode_rgb8, encode_rgba8, has_multiple_colors_c8, has_multiple_colors_rgb,
    has_multiple_colors_rgba,
};
use crate::core::url::fnv1a64;
use pg_core::{OverlayEntry, OverlayLayer, Rect};
use pg_diff::{render_diff_heatmap, render_theme_swatch_sheet};
use pg_sbc::{
    DisplaySurface, PaneId, PlaneCaps, QuantizedPaletteAuditReport, RiskTier, SbcHost, SbcThemeId,
    SbcViewModel, WorkspaceKind, audit_all_quantized_themes, unpack_rgb565,
};
use pg_shell::{GateSuiteReport, PrangriWorkbench, run_all_gates};
use std::fs;
use std::path::Path;

pub const PROOF_WIDTH: u32 = 640;
pub const PROOF_HEIGHT: u32 = 360;

#[derive(Debug, Clone)]
pub struct ProofArtifact {
    pub id: &'static str,
    pub filename: &'static str,
    pub rel_asset: String,
    pub title: &'static str,
    pub format_label: &'static str,
    pub producer: &'static str,
    pub caption: &'static str,
    pub alt: &'static str,
    pub width: u32,
    pub height: u32,
    pub bytes: usize,
    pub fnv1a64: String,
}

#[derive(Debug, Clone)]
pub struct ProofBundle {
    pub artifacts: Vec<ProofArtifact>,
    pub g13_audit: QuantizedPaletteAuditReport,
    pub gate_report: GateSuiteReport,
}

/// Runs Prangri's pure-CPU crates (`pg-sbc`, `pg-diff`, `pg-render`, `pg-shell`) to emit
/// real deterministic PNG proof images, G13 contrast audit, and all live gate verdicts.
pub fn generate_proofs(out_dir: &Path) -> Result<ProofBundle, SiteError> {
    let proofs_dir = out_dir.join("assets/proofs");
    fs::create_dir_all(&proofs_dir)?;

    let gate_report = run_all_gates();
    if !gate_report.all_passed {
        let failed: Vec<&str> = gate_report
            .gates
            .iter()
            .filter(|g| !g.passed)
            .map(|g| g.id)
            .collect();
        return Err(SiteError::GateFailure(format!(
            "pg-shell gate suite failed: {}",
            failed.join(", ")
        )));
    }
    let gates_total = gate_report.gates.len();

    let artifacts = vec![
        // 1. SBC W2 4-pane C8 Indexed (Dark)
        emit_sbc_c8(
            &proofs_dir,
            "c8-dark",
            "sbc-w2-c8-dark.png",
            "SBC 4-Pane Workspace (C8 Dark)",
            "pg-sbc::SbcHost (C8 indexed PLTE)",
            "Indexed-color PNG color type 3 encoded directly from hardware C8 LUT slots.",
            "Prangri SBC four-pane IDE rendered by pg-sbc in dark C8 indexed mode.",
            SbcThemeId::PrangriDark,
            RiskTier::High,
            false,
        )?,
        // 2. SBC W2 4-pane C8 Indexed (CVD-Safe)
        emit_sbc_c8(
            &proofs_dir,
            "c8-cvd",
            "sbc-w2-c8-cvd.png",
            "SBC 4-Pane Workspace (C8 CVD-Safe)",
            "pg-sbc::SbcHost (C8 CVD bank 16..32)",
            "Color-vision deficiency Safety Capsule palette bank locked in hardware slots 16..32.",
            "Prangri SBC four-pane IDE rendered by pg-sbc with colorblind-safe palette bank active.",
            SbcThemeId::PrangriDark,
            RiskTier::High,
            true,
        )?,
        // 3. SBC W2 4-pane C8 Indexed (Light)
        emit_sbc_c8(
            &proofs_dir,
            "c8-light",
            "sbc-w2-c8-light.png",
            "SBC 4-Pane Workspace (C8 Light)",
            "pg-sbc::SbcHost (C8 indexed PLTE)",
            "Light polarity quantized C8 palette rendered directly from brand/themes/prangri.toml.",
            "Prangri SBC four-pane IDE rendered by pg-sbc in light C8 indexed mode.",
            SbcThemeId::PrangriLight,
            RiskTier::Low,
            false,
        )?,
        // 4. SBC W2 4-pane RGB565 fallback (Dark)
        emit_sbc_rgb565(
            &proofs_dir,
            "rgb565-dark",
            "sbc-w2-rgb565-dark.png",
            "SBC 4-Pane Workspace (RGB565 Fallback)",
            "pg-sbc::SbcHost (RGB565 5-6-5)",
            "Double-buffered RGB565 fallback unpacked via hardware bit replication.",
            "Prangri SBC four-pane IDE rendered by pg-sbc in RGB565 fallback format.",
            SbcThemeId::PrangriDark,
            RiskTier::High,
            false,
        )?,
        // 5. Integrated 3-band SoftwareCompositor workbench (RGBA8)
        emit_workbench_rgba(
            &proofs_dir,
            "wb-dark",
            "workbench-rgba-dark.png",
            "3-Band Compositor Workbench (RGBA8)",
            "pg-shell::PrangriWorkbench + pg-render",
            "Integrated four-pane workbench rendered through the 3-band software compositor.",
            "PrangriWorkbench four-pane desktop layout rendered by pg-render in RGBA8.",
            false,
            gates_total,
        )?,
        // 6. Integrated 3-band SoftwareCompositor with SafetyModal overlay (INV-GUI-08)
        emit_workbench_rgba(
            &proofs_dir,
            "wb-overlay",
            "workbench-rgba-overlay.png",
            "SafetyModal Occlusion Proof (INV-GUI-08)",
            "pg-shell::PrangriWorkbench (Band 2 Overlay)",
            "Fail-closed modal overlay composited in Band 2 over the four-pane workspace.",
            "PrangriWorkbench showing a sealed SafetyModal overlay in compositor Band 2.",
            true,
            gates_total,
        )?,
        // 7. Curated CVD-safe swatch sheet (pg-diff, VER-SURF-66)
        emit_diff_swatch(
            &proofs_dir,
            "diff-swatch-cvd",
            "pg-diff-swatch-dark-cvd.png",
            "Theme & SafetyCapsule Swatch Sheet (CVD-Safe)",
            "pg-diff::render_theme_swatch_sheet",
            "Six core swatches and four sealed SafetyCapsule cards rendered from PrangriDark CVD bank.",
            "PrangriDark colorblind-safe swatch sheet emitted by pg-diff during site build.",
            SbcThemeId::PrangriDark,
            true,
        )?,
        // 8. Normal vs CVD-safe pixeldiff heatmap (pg-diff, VER-SURF-66)
        emit_diff_heatmap(
            &proofs_dir,
            "diff-heatmap-cvd",
            "pg-diff-heatmap-cvd.png",
            "Normal vs. CVD-Safe Pixeldiff Heatmap",
            "pg-diff::render_diff_heatmap",
            "Exact per-pixel regression heatmap isolating SafetyCapsule bank shifts between normal and CVD modes.",
            "High-contrast pixeldiff heatmap emitted by pg-diff comparing normal and CVD-safe swatch sheets.",
            SbcThemeId::PrangriDark,
        )?,
    ];

    let g13_audit = audit_all_quantized_themes();
    if !g13_audit.passed {
        return Err(SiteError::GateFailure(format!(
            "G13 quantized theme audit failed ({} states checked).",
            g13_audit.states_checked
        )));
    }

    Ok(ProofBundle {
        artifacts,
        g13_audit,
        gate_report,
    })
}

#[allow(clippy::too_many_arguments)]
fn emit_sbc_c8(
    proofs_dir: &Path,
    id: &'static str,
    filename: &'static str,
    title: &'static str,
    producer: &'static str,
    caption: &'static str,
    alt: &'static str,
    theme: SbcThemeId,
    risk_tier: RiskTier,
    cvd_safe: bool,
) -> Result<ProofArtifact, SiteError> {
    let caps = PlaneCaps {
        has_c8: 1,
        has_gamma_lut: 1,
        reserved: 0,
    };
    let mut host = SbcHost::new(
        PROOF_WIDTH,
        PROOF_HEIGHT,
        caps,
        theme,
        WorkspaceKind::IdeFull,
        risk_tier,
        cvd_safe,
    )
    .map_err(|e| SiteError::GateFailure(format!("SbcHost init ({id}): {e}")))?;
    let mut vm = SbcViewModel::sample_ide(theme, cvd_safe);
    vm.risk_tier = risk_tier;
    host.apply_view_model(&vm)
        .map_err(|e| SiteError::GateFailure(format!("SbcHost apply ({id}): {e}")))?;
    host.flush_to_idle()
        .map_err(|e| SiteError::GateFailure(format!("SbcHost flush ({id}): {e}")))?;

    let spec = host.display().spec();
    let front = host.display().framebuffer().front_bytes();
    let stride = spec.stride_bytes as usize;
    if !has_multiple_colors_c8(front, stride, spec.width, spec.height) {
        return Err(SiteError::GateFailure(format!(
            "Proof {id} produced a blank single-color C8 framebuffer."
        )));
    }
    let png = encode_indexed_c8(
        spec.width,
        spec.height,
        stride,
        front,
        host.palette().entries(),
    )?;
    let digest = format!("{:016x}", fnv1a64(&png));
    let bytes = png.len();
    fs::write(proofs_dir.join(filename), &png)?;

    Ok(ProofArtifact {
        id,
        filename,
        rel_asset: format!("proofs/{filename}"),
        title,
        format_label: "C8 Indexed (PNG PLTE)",
        producer,
        caption,
        alt,
        width: spec.width,
        height: spec.height,
        bytes,
        fnv1a64: digest,
    })
}

#[allow(clippy::too_many_arguments)]
fn emit_sbc_rgb565(
    proofs_dir: &Path,
    id: &'static str,
    filename: &'static str,
    title: &'static str,
    producer: &'static str,
    caption: &'static str,
    alt: &'static str,
    theme: SbcThemeId,
    risk_tier: RiskTier,
    cvd_safe: bool,
) -> Result<ProofArtifact, SiteError> {
    let caps = PlaneCaps {
        has_c8: 0,
        has_gamma_lut: 0,
        reserved: 0,
    };
    let mut host = SbcHost::new(
        PROOF_WIDTH,
        PROOF_HEIGHT,
        caps,
        theme,
        WorkspaceKind::IdeFull,
        risk_tier,
        cvd_safe,
    )
    .map_err(|e| SiteError::GateFailure(format!("SbcHost init ({id}): {e}")))?;
    let mut vm = SbcViewModel::sample_ide(theme, cvd_safe);
    vm.risk_tier = risk_tier;
    host.apply_view_model(&vm)
        .map_err(|e| SiteError::GateFailure(format!("SbcHost apply ({id}): {e}")))?;
    host.flush_to_idle()
        .map_err(|e| SiteError::GateFailure(format!("SbcHost flush ({id}): {e}")))?;

    let spec = host.display().spec();
    let front = host.display().framebuffer().front_bytes();
    let stride = spec.stride_bytes as usize;
    let w = spec.width as usize;
    let h = spec.height as usize;
    let mut rgb = Vec::with_capacity(w * h * 3);
    for y in 0..h {
        let row_start = y * stride;
        for x in 0..w {
            let off = row_start + x * 2;
            let lo = front.get(off).copied().unwrap_or(0);
            let hi = front.get(off + 1).copied().unwrap_or(0);
            let (r, g, b) = unpack_rgb565(u16::from_le_bytes([lo, hi]));
            rgb.push(r);
            rgb.push(g);
            rgb.push(b);
        }
    }
    if !has_multiple_colors_rgb(&rgb) {
        return Err(SiteError::GateFailure(format!(
            "Proof {id} produced a blank single-color RGB565 framebuffer."
        )));
    }
    let png = encode_rgb8(spec.width, spec.height, &rgb)?;
    let digest = format!("{:016x}", fnv1a64(&png));
    let bytes = png.len();
    fs::write(proofs_dir.join(filename), &png)?;

    Ok(ProofArtifact {
        id,
        filename,
        rel_asset: format!("proofs/{filename}"),
        title,
        format_label: "RGB565 -> RGB8 PNG",
        producer,
        caption,
        alt,
        width: spec.width,
        height: spec.height,
        bytes,
        fnv1a64: digest,
    })
}

#[allow(clippy::too_many_arguments)]
fn emit_workbench_rgba(
    proofs_dir: &Path,
    id: &'static str,
    filename: &'static str,
    title: &'static str,
    producer: &'static str,
    caption: &'static str,
    alt: &'static str,
    with_overlay: bool,
    gates_total: usize,
) -> Result<ProofArtifact, SiteError> {
    let mut wb = PrangriWorkbench::new(
        PROOF_WIDTH,
        PROOF_HEIGHT,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::High,
        false,
    )
    .map_err(|e| SiteError::GateFailure(format!("PrangriWorkbench init ({id}): {e}")))?;

    wb.set_pane_text(
        PaneId::Rail,
        "CRATES\npg-core\npg-diff\npg-layout\npg-platform\npg-render\npg-sbc\npg-seam\npg-shell\npg-web\npg-widgets",
    );
    wb.set_pane_text(
        PaneId::Editor,
        "//! PrangriWorkbench 3-band compositor\npub fn step() -> u32 {\n    0 // 0 Hz dormant idle\n}",
    );
    wb.set_pane_text(
        PaneId::Diff,
        "--- a/theme.rs\n+++ b/theme.rs\n+bg_canvas: 0xFF05_1925",
    );
    wb.set_pane_text(
        PaneId::Terminal,
        format!("$ srx-gui gates --json\nOK all_passed=true gates={gates_total}/{gates_total}"),
    );

    if with_overlay {
        wb.open_overlay(OverlayEntry {
            id: 999,
            layer: OverlayLayer::SafetyModal,
            title: "SAFETY POLICY: CONFIRM EGRESS".to_owned(),
            bounds: Rect::new(140, 108, 360, 144),
            traps_focus: true,
        })
        .map_err(|e| SiteError::GateFailure(format!("open_overlay ({id}): {e}")))?;
    }

    wb.step_frame(0)
        .map_err(|e| SiteError::GateFailure(format!("step_frame ({id}): {e}")))?;

    let surf = wb.compositor().surface();
    let pixels = surf.pixels();
    if !has_multiple_colors_rgba(pixels) {
        return Err(SiteError::GateFailure(format!(
            "Proof {id} produced a blank single-color RGBA8 surface."
        )));
    }
    let png = encode_rgba8(surf.width(), surf.height(), pixels)?;
    let digest = format!("{:016x}", fnv1a64(&png));
    let bytes = png.len();
    fs::write(proofs_dir.join(filename), &png)?;

    Ok(ProofArtifact {
        id,
        filename,
        rel_asset: format!("proofs/{filename}"),
        title,
        format_label: "RGBA8 3-Band PNG",
        producer,
        caption,
        alt,
        width: surf.width(),
        height: surf.height(),
        bytes,
        fnv1a64: digest,
    })
}

#[allow(clippy::too_many_arguments)]
fn emit_diff_swatch(
    proofs_dir: &Path,
    id: &'static str,
    filename: &'static str,
    title: &'static str,
    producer: &'static str,
    caption: &'static str,
    alt: &'static str,
    theme: SbcThemeId,
    cvd_safe: bool,
) -> Result<ProofArtifact, SiteError> {
    let (surf, _) = render_theme_swatch_sheet(theme, cvd_safe)
        .map_err(|e| SiteError::GateFailure(format!("swatch sheet ({id}): {e}")))?;
    let pixels = surf.pixels();
    if !has_multiple_colors_rgba(pixels) {
        return Err(SiteError::GateFailure(format!(
            "Proof {id} produced a blank single-color swatch PNG."
        )));
    }
    let png = encode_rgba8(surf.width(), surf.height(), pixels)?;
    let digest = format!("{:016x}", fnv1a64(&png));
    let bytes = png.len();
    fs::write(proofs_dir.join(filename), &png)?;
    Ok(ProofArtifact {
        id,
        filename,
        rel_asset: format!("proofs/{filename}"),
        title,
        format_label: "RGBA8 Swatch PNG",
        producer,
        caption,
        alt,
        width: surf.width(),
        height: surf.height(),
        bytes,
        fnv1a64: digest,
    })
}

#[allow(clippy::too_many_arguments)]
fn emit_diff_heatmap(
    proofs_dir: &Path,
    id: &'static str,
    filename: &'static str,
    title: &'static str,
    producer: &'static str,
    caption: &'static str,
    alt: &'static str,
    theme: SbcThemeId,
) -> Result<ProofArtifact, SiteError> {
    let (normal, _) = render_theme_swatch_sheet(theme, false)
        .map_err(|e| SiteError::GateFailure(format!("normal swatch ({id}): {e}")))?;
    let (cvd, _) = render_theme_swatch_sheet(theme, true)
        .map_err(|e| SiteError::GateFailure(format!("CVD swatch ({id}): {e}")))?;
    let heatmap = render_diff_heatmap(&normal, &cvd, 0)
        .map_err(|e| SiteError::GateFailure(format!("diff heatmap ({id}): {e}")))?;
    let pixels = heatmap.pixels();
    if !has_multiple_colors_rgba(pixels) {
        return Err(SiteError::GateFailure(format!(
            "Proof {id} produced a blank single-color heatmap PNG."
        )));
    }
    let png = encode_rgba8(heatmap.width(), heatmap.height(), pixels)?;
    let digest = format!("{:016x}", fnv1a64(&png));
    let bytes = png.len();
    fs::write(proofs_dir.join(filename), &png)?;
    Ok(ProofArtifact {
        id,
        filename,
        rel_asset: format!("proofs/{filename}"),
        title,
        format_label: "RGBA8 Diff Heatmap",
        producer,
        caption,
        alt,
        width: heatmap.width(),
        height: heatmap.height(),
        bytes,
        fnv1a64: digest,
    })
}
