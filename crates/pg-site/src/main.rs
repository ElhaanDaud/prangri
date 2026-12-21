#![forbid(unsafe_code)]

use pg_site::prangri::cli::{Command, parse_args, usage_text};
use pg_site::{build_site, check_site};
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
            println!("pg-site {}", env!("CARGO_PKG_VERSION"));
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
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
}
