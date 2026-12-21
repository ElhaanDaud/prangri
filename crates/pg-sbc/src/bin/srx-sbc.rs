//! Zero-dependency pure-Rust CLI for Prangri `pg-sbc` audits, workloads, and PPM frames.

#![forbid(unsafe_code)]

use std::env;
use std::fs;
use std::process::ExitCode;

use pg_sbc::{
    G14BudgetSample, PlaneCaps, RiskTier, SbcHost, SbcThemeId, SbcViewModel, WorkspaceKind,
    audit_all_quantized_themes, evaluate_g14_budget, run_sbc_workloads,
};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_help();
        return ExitCode::SUCCESS;
    }

    let first = args[0].as_str();
    match first {
        "--help" | "-h" | "help" => {
            print_help();
            ExitCode::SUCCESS
        }
        "--version" | "-V" => {
            println!("srx-sbc {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        "audit-themes" => cmd_audit_themes(&args[1..]),
        "workloads" => cmd_workloads(&args[1..]),
        "g14-check" => cmd_g14_check(&args[1..]),
        "render-ppm" => cmd_render_ppm(&args[1..]),
        other => {
            eprintln!("ERR unknown command: {other}");
            print_help();
            ExitCode::FAILURE
        }
    }
}

fn print_help() {
    println!(
        "srx-sbc — Prangri pure-Rust SBC renderer and gate CLI\n\
         \n\
         USAGE:\n\
         \tsrx-sbc audit-themes [--json]\n\
         \tsrx-sbc workloads [--json]\n\
         \tsrx-sbc g14-check --width W --height H --rss-bytes N --cpu-millipct N [--idle-timers N] [--busy-rejects N] [--json]\n\
         \tsrx-sbc render-ppm --out PATH [--width W] [--height H] [--theme SLUG] [--cvd] [--rgb565]\n\
         \tsrx-sbc --help | --version"
    );
}

fn cmd_audit_themes(args: &[String]) -> ExitCode {
    let mut json = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json = true,
            other => {
                eprintln!("ERR unknown flag for audit-themes: {other}");
                return ExitCode::FAILURE;
            }
        }
    }

    let report = audit_all_quantized_themes();
    if json {
        println!(
            "{{\"states_checked\":{},\"min_fg_canvas_ratio\":{:.4},\"min_capsule_ratio\":{:.4},\"hc_aaa_passed\":{},\"all_aa_passed\":{},\"all_under_256_slots\":{},\"passed\":{}}}",
            report.states_checked,
            report.min_fg_canvas_ratio,
            report.min_capsule_ratio,
            report.hc_aaa_passed,
            report.all_aa_passed,
            report.all_under_256_slots,
            report.passed
        );
    } else if report.passed {
        println!(
            "OK states={} min_fg={:.2} min_capsule={:.2} hc_aaa={} all_aa={} slots_ok={}",
            report.states_checked,
            report.min_fg_canvas_ratio,
            report.min_capsule_ratio,
            report.hc_aaa_passed,
            report.all_aa_passed,
            report.all_under_256_slots
        );
    } else {
        eprintln!(
            "FAIL states={} min_fg={:.2} min_capsule={:.2} hc_aaa={} all_aa={} slots_ok={}",
            report.states_checked,
            report.min_fg_canvas_ratio,
            report.min_capsule_ratio,
            report.hc_aaa_passed,
            report.all_aa_passed,
            report.all_under_256_slots
        );
    }

    if report.passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn cmd_workloads(args: &[String]) -> ExitCode {
    let mut json = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json = true,
            other => {
                eprintln!("ERR unknown flag for workloads: {other}");
                return ExitCode::FAILURE;
            }
        }
    }

    let report = match run_sbc_workloads() {
        Ok(r) => r,
        Err(err) => {
            eprintln!("ERR workloads failed: {err}");
            return ExitCode::FAILURE;
        }
    };

    if json {
        println!(
            "{{\"w1_idle_timers\":{},\"w2_keystrokes\":{},\"w2_editor_repaints\":{},\"w2_untouched_pane_repaints\":{},\"w3_pty_lines\":{},\"w4_frames_presented\":{},\"w4_morph_cycles\":{},\"w4_busy_write_rejects\":{},\"theme_audit_passed\":{},\"all_passed\":{}}}",
            report.w1_idle_timers,
            report.w2_keystrokes,
            report.w2_editor_repaints,
            report.w2_untouched_pane_repaints,
            report.w3_pty_lines,
            report.w4_frames_presented,
            report.w4_morph_cycles,
            report.w4_busy_write_rejects,
            report.theme_audit.passed,
            report.all_passed
        );
    } else if report.all_passed {
        println!(
            "OK w1_idle={} w2_repaints={}/{} untouched={} w3_lines={} w4_frames={} morph={} busy_rejects={}",
            report.w1_idle_timers,
            report.w2_editor_repaints,
            report.w2_keystrokes,
            report.w2_untouched_pane_repaints,
            report.w3_pty_lines,
            report.w4_frames_presented,
            report.w4_morph_cycles,
            report.w4_busy_write_rejects
        );
    } else {
        eprintln!(
            "FAIL w1_idle={} w2_repaints={}/{} untouched={} w3_lines={} w4_frames={} morph={} busy_rejects={} theme_ok={}",
            report.w1_idle_timers,
            report.w2_editor_repaints,
            report.w2_keystrokes,
            report.w2_untouched_pane_repaints,
            report.w3_pty_lines,
            report.w4_frames_presented,
            report.w4_morph_cycles,
            report.w4_busy_write_rejects,
            report.theme_audit.passed
        );
    }

    if report.all_passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn cmd_g14_check(args: &[String]) -> ExitCode {
    let mut width: Option<u32> = None;
    let mut height: Option<u32> = None;
    let mut rss_bytes: Option<u64> = None;
    let mut cpu_millipct: Option<u32> = None;
    let mut idle_timers: u32 = 0;
    let mut busy_rejects: u32 = 0;
    let mut json = false;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--width" => match parse_next_u32(args, &mut i, "--width") {
                Ok(v) => width = Some(v),
                Err(code) => return code,
            },
            "--height" => match parse_next_u32(args, &mut i, "--height") {
                Ok(v) => height = Some(v),
                Err(code) => return code,
            },
            "--rss-bytes" => match parse_next_u64(args, &mut i, "--rss-bytes") {
                Ok(v) => rss_bytes = Some(v),
                Err(code) => return code,
            },
            "--cpu-millipct" => match parse_next_u32(args, &mut i, "--cpu-millipct") {
                Ok(v) => cpu_millipct = Some(v),
                Err(code) => return code,
            },
            "--idle-timers" => match parse_next_u32(args, &mut i, "--idle-timers") {
                Ok(v) => idle_timers = v,
                Err(code) => return code,
            },
            "--busy-rejects" => match parse_next_u32(args, &mut i, "--busy-rejects") {
                Ok(v) => busy_rejects = v,
                Err(code) => return code,
            },
            "--json" => json = true,
            other => {
                eprintln!("ERR unknown flag for g14-check: {other}");
                return ExitCode::FAILURE;
            }
        }
        i += 1;
    }

    let (Some(w), Some(h), Some(rss), Some(cpu)) = (width, height, rss_bytes, cpu_millipct) else {
        eprintln!("ERR g14-check requires --width, --height, --rss-bytes, and --cpu-millipct");
        return ExitCode::FAILURE;
    };

    let sample = G14BudgetSample {
        width: w,
        height: h,
        idle_rss_bytes: rss,
        dormant_cpu_millipct: cpu,
        idle_timers,
        busy_write_rejects: busy_rejects,
    };
    let verdict = evaluate_g14_budget(&sample);

    if json {
        println!(
            "{{\"within_probe_rss_target\":{},\"within_dormant_cpu_target\":{},\"within_1080p_cap\":{},\"stop_loss_triggered\":{},\"passed\":{}}}",
            verdict.within_probe_rss_target,
            verdict.within_dormant_cpu_target,
            verdict.within_1080p_cap,
            verdict.stop_loss_triggered,
            verdict.passed
        );
    } else if verdict.passed {
        println!(
            "OK rss_target={} cpu_target={} cap_1080p={} stop_loss={}",
            verdict.within_probe_rss_target,
            verdict.within_dormant_cpu_target,
            verdict.within_1080p_cap,
            verdict.stop_loss_triggered
        );
    } else {
        eprintln!(
            "FAIL rss_target={} cpu_target={} cap_1080p={} stop_loss={}",
            verdict.within_probe_rss_target,
            verdict.within_dormant_cpu_target,
            verdict.within_1080p_cap,
            verdict.stop_loss_triggered
        );
    }

    if verdict.passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn cmd_render_ppm(args: &[String]) -> ExitCode {
    let mut out_path: Option<String> = None;
    let mut width: u32 = 1280;
    let mut height: u32 = 720;
    let mut theme = SbcThemeId::PrangriDark;
    let mut cvd_safe = false;
    let mut rgb565 = false;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--out" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("ERR missing value for --out");
                    return ExitCode::FAILURE;
                };
                out_path = Some(val.clone());
            }
            "--width" => match parse_next_u32(args, &mut i, "--width") {
                Ok(v) => width = v,
                Err(code) => return code,
            },
            "--height" => match parse_next_u32(args, &mut i, "--height") {
                Ok(v) => height = v,
                Err(code) => return code,
            },
            "--theme" => {
                i += 1;
                let Some(slug) = args.get(i) else {
                    eprintln!("ERR missing value for --theme");
                    return ExitCode::FAILURE;
                };
                let Some(parsed) = SbcThemeId::from_slug(slug) else {
                    eprintln!("ERR unknown theme slug: {slug}");
                    return ExitCode::FAILURE;
                };
                theme = parsed;
            }
            "--cvd" => cvd_safe = true,
            "--rgb565" => rgb565 = true,
            other => {
                eprintln!("ERR unknown flag for render-ppm: {other}");
                return ExitCode::FAILURE;
            }
        }
        i += 1;
    }

    let Some(path) = out_path else {
        eprintln!("ERR render-ppm requires --out PATH");
        return ExitCode::FAILURE;
    };

    let caps = if rgb565 {
        PlaneCaps::new(false, false)
    } else {
        PlaneCaps::new(true, true)
    };
    let mut host = match SbcHost::new(
        width,
        height,
        caps,
        theme,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        cvd_safe,
    ) {
        Ok(h) => h,
        Err(err) => {
            eprintln!("ERR host init failed: {err}");
            return ExitCode::FAILURE;
        }
    };

    let vm = SbcViewModel::sample_ide(theme, cvd_safe);
    if let Err(err) = host.apply_view_model(&vm) {
        eprintln!("ERR apply view model failed: {err}");
        return ExitCode::FAILURE;
    }
    if let Err(err) = host.flush_to_idle() {
        eprintln!("ERR frame render failed: {err}");
        return ExitCode::FAILURE;
    }

    let ppm = host.encode_front_ppm();
    let digest = host.front_fnv1a64();
    if let Err(err) = fs::write(&path, ppm) {
        eprintln!("ERR write failed for {path}: {err}");
        return ExitCode::FAILURE;
    }

    let fmt_label = if rgb565 { "rgb565" } else { "c8" };
    println!(
        "OK ppm={path} width={width} height={height} format={fmt_label} theme={} fnv1a64=0x{digest:016x}",
        theme.slug()
    );
    ExitCode::SUCCESS
}

fn parse_next_u32(args: &[String], index: &mut usize, flag: &str) -> Result<u32, ExitCode> {
    *index += 1;
    let Some(raw) = args.get(*index) else {
        eprintln!("ERR missing value for {flag}");
        return Err(ExitCode::FAILURE);
    };
    raw.parse::<u32>().map_err(|_| {
        eprintln!("ERR invalid u32 for {flag}: {raw}");
        ExitCode::FAILURE
    })
}

fn parse_next_u64(args: &[String], index: &mut usize, flag: &str) -> Result<u64, ExitCode> {
    *index += 1;
    let Some(raw) = args.get(*index) else {
        eprintln!("ERR missing value for {flag}");
        return Err(ExitCode::FAILURE);
    };
    raw.parse::<u64>().map_err(|_| {
        eprintln!("ERR invalid u64 for {flag}: {raw}");
        ExitCode::FAILURE
    })
}
