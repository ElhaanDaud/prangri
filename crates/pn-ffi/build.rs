//! Zero-dependency build script compiling and linking all nine Wave 2 Shulni C11 modules
//! when the opt-in `link-wave2` Cargo feature is active.
//!
//! Default builds stay standalone and require neither `srx-sn` nor a C compiler.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const WAVE2_MODULES: &[&str] = &[
    "sbc", "runtime", "layout", "seam", "render", "web", "platform", "widgets", "text", "slab",
];

fn main() {
    if let Err(err) = run() {
        eprintln!("pn-ffi build.rs error: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    println!("cargo:rerun-if-env-changed=SRX_SN_BIN");
    println!("cargo:rerun-if-env-changed=CC");

    if env::var_os("CARGO_FEATURE_LINK_WAVE2").is_none() {
        return Ok(());
    }

    let sn_bin_os = env::var_os("SRX_SN_BIN").ok_or_else(|| {
        "feature `link-wave2` requires SRX_SN_BIN pointing to the `srx-sn` binary".to_string()
    })?;
    let sn_bin = PathBuf::from(sn_bin_os);
    if !sn_bin.is_file() {
        return Err(format!(
            "SRX_SN_BIN does not point to an existing file: {}",
            sn_bin.display()
        ));
    }

    let manifest_dir = env::var_os("CARGO_MANIFEST_DIR")
        .map(PathBuf::from)
        .ok_or_else(|| "CARGO_MANIFEST_DIR is not set".to_string())?;
    let repo_root = manifest_dir
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| {
            format!(
                "cannot resolve repository root from {}",
                manifest_dir.display()
            )
        })?;
    let out_dir = env::var_os("OUT_DIR")
        .map(PathBuf::from)
        .ok_or_else(|| "OUT_DIR is not set".to_string())?;
    let cc = env::var_os("CC").unwrap_or_else(|| "cc".into());

    let mut objects = Vec::with_capacity(WAVE2_MODULES.len());
    for module in WAVE2_MODULES {
        let src = repo_root
            .join("wave2")
            .join(module)
            .join(format!("{module}.sn"));
        let tracked_hdr = repo_root
            .join("wave2")
            .join(module)
            .join("abi")
            .join(format!("{module}.h"));
        println!("cargo:rerun-if-changed={}", src.display());
        println!("cargo:rerun-if-changed={}", tracked_hdr.display());

        let mod_dir = out_dir.join("wave2").join(module);
        let c_out_dir = mod_dir.join("out");
        let abi_out_dir = mod_dir.join("abi");
        fs::create_dir_all(&c_out_dir)
            .map_err(|e| format!("create dir {}: {e}", c_out_dir.display()))?;
        fs::create_dir_all(&abi_out_dir)
            .map_err(|e| format!("create dir {}: {e}", abi_out_dir.display()))?;

        let status = Command::new(&sn_bin)
            .arg("emit-c11")
            .arg("--out-dir")
            .arg(&c_out_dir)
            .arg("--abi-dir")
            .arg(&abi_out_dir)
            .arg(&src)
            .status()
            .map_err(|e| format!("run {} for {module}: {e}", sn_bin.display()))?;
        if !status.success() {
            return Err(format!("srx-sn emit-c11 failed for {module}: {status}"));
        }

        let emitted_hdr_path = abi_out_dir.join(format!("{module}.h"));
        let emitted_hdr = fs::read(&emitted_hdr_path)
            .map_err(|e| format!("read {}: {e}", emitted_hdr_path.display()))?;
        let tracked_hdr_bytes =
            fs::read(&tracked_hdr).map_err(|e| format!("read {}: {e}", tracked_hdr.display()))?;
        if emitted_hdr != tracked_hdr_bytes {
            return Err(format!(
                "ABI header drift detected for wave2/{module}/abi/{module}.h; regenerate and commit header"
            ));
        }

        let c_file = c_out_dir.join(format!("{module}.c"));
        let obj_file = mod_dir.join(format!("{module}.o"));
        let cc_status = Command::new(&cc)
            .args([
                "-std=c11",
                "-pedantic-errors",
                "-Wall",
                "-Wextra",
                "-Werror",
                "-ffp-contract=off",
                "-O2",
                "-I",
            ])
            .arg(&abi_out_dir)
            .arg("-c")
            .arg(&c_file)
            .arg("-o")
            .arg(&obj_file)
            .status()
            .map_err(|e| format!("run C compiler for {module}: {e}"))?;
        if !cc_status.success() {
            return Err(format!("C compilation failed for {module}: {cc_status}"));
        }

        objects.push(obj_file);
    }

    let archive = out_dir.join("libprangri_wave2.a");
    if archive.exists() {
        fs::remove_file(&archive).map_err(|e| format!("remove {}: {e}", archive.display()))?;
    }

    let mut ar_cmd = Command::new("ar");
    ar_cmd.arg("rcs").arg(&archive);
    for obj in &objects {
        ar_cmd.arg(obj);
    }
    let ar_status = ar_cmd
        .status()
        .map_err(|e| format!("run ar for {}: {e}", archive.display()))?;
    if !ar_status.success() {
        return Err(format!("ar failed for {}: {ar_status}", archive.display()));
    }

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=prangri_wave2");
    Ok(())
}
