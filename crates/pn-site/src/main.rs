#![forbid(unsafe_code)]

use pn_site::prangri::cli::{Command, parse_args, usage_text};
use pn_site::{build_site, check_site, deploy_pages};
use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match parse_args(&args) {
        Ok(Command::Help) => {
            println!("{}", usage_text());
            ExitCode::SUCCESS
        }
        Ok(Command::Version) => {
            println!("pn-site {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Ok(Command::Build(opts)) => match build_site(&opts) {
            Ok(m) => {
                println!(
                    "Built {} routes to {} (origin={}, js={}, wasm={}, broken_links={}, max_gzip={}B, total={}B)",
                    m.route_count,
                    opts.out.display(),
                    m.origin,
                    m.js_file_count,
                    m.wasm_file_count,
                    m.broken_link_count,
                    m.max_page_gzip_bytes,
                    m.total_bytes
                );
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("ERROR: {err}");
                ExitCode::FAILURE
            }
        },
        Ok(Command::Check(opts)) => match check_site(&opts) {
            Ok(m) => {
                println!(
                    "Check passed: {} routes (js={}, wasm={}, broken_links={}, max_gzip={}B, total={}B)",
                    m.route_count,
                    m.js_file_count,
                    m.wasm_file_count,
                    m.broken_link_count,
                    m.max_page_gzip_bytes,
                    m.total_bytes
                );
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("ERROR: {err}");
                ExitCode::FAILURE
            }
        },
        Ok(Command::Deploy(opts)) => match deploy_pages(&opts) {
            Ok(r) => {
                if r.dry_run {
                    println!(
                        "Dry-run OK: project={} branch={} files={} unique={} batches={} headers={} redirects={}",
                        r.project,
                        r.branch,
                        r.total_files,
                        r.unique_assets,
                        r.batch_count,
                        r.has_headers,
                        r.has_redirects
                    );
                } else {
                    println!(
                        "Deployed project={} branch={} files={} unique={} uploaded={} batches={} id={} url={}",
                        r.project,
                        r.branch,
                        r.total_files,
                        r.unique_assets,
                        r.uploaded_assets,
                        r.batch_count,
                        r.deployment_id.as_deref().unwrap_or("unknown"),
                        r.deployment_url.as_deref().unwrap_or("unknown")
                    );
                }
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("ERROR: {err}");
                ExitCode::FAILURE
            }
        },
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
}
