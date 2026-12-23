pub use crate::core::edge::SiteTarget;
use crate::core::error::SiteError;
use std::path::PathBuf;

pub const DEFAULT_ORIGIN: &str = "https://prangri.sharbh.dev";
pub const DEFAULT_BASE_PATH: &str = "/";

#[derive(Debug, Clone)]
pub struct BuildOptions {
    pub repo: PathBuf,
    pub out: PathBuf,
    pub origin: String,
    pub base_path: String,
    pub arcade_dir: Option<PathBuf>,
    pub target: SiteTarget,
}

#[derive(Debug, Clone)]
pub struct CheckOptions {
    pub repo: PathBuf,
    pub out: Option<PathBuf>,
    pub origin: String,
    pub base_path: String,
    pub arcade_dir: Option<PathBuf>,
    pub target: SiteTarget,
}

#[derive(Debug, Clone)]
pub enum Command {
    Build(BuildOptions),
    Check(CheckOptions),
    Help,
    Version,
}

pub fn usage_text() -> &'static str {
    "Usage:
  pn-site build --repo <dir> --out <dir> [--origin <url>] [--base-path <path>] [--arcade-dir <dir>] [--target <website|gh-pages>]
  pn-site check --repo <dir> [--out <dir>] [--origin <url>] [--base-path <path>] [--arcade-dir <dir>] [--target <website|gh-pages>]
  pn-site --help | --version"
}

fn next_value(args: &[String], idx: &mut usize, flag: &str) -> Result<String, SiteError> {
    *idx += 1;
    args.get(*idx)
        .cloned()
        .ok_or_else(|| SiteError::CliUsage(format!("Missing value for flag '{flag}'.")))
}

pub fn parse_args(args: &[String]) -> Result<Command, SiteError> {
    let Some(first) = args.first().map(String::as_str) else {
        return Err(SiteError::CliUsage(format!(
            "Missing subcommand.\n{}",
            usage_text()
        )));
    };
    match first {
        "-h" | "--help" | "help" => Ok(Command::Help),
        "-V" | "--version" | "version" => Ok(Command::Version),
        "build" => parse_build(&args[1..]),
        "check" => parse_check(&args[1..]),
        other => Err(SiteError::CliUsage(format!(
            "Unknown subcommand '{other}'.\n{}",
            usage_text()
        ))),
    }
}

fn parse_build(args: &[String]) -> Result<Command, SiteError> {
    let mut repo = PathBuf::from(".");
    let mut out: Option<PathBuf> = None;
    let mut origin = DEFAULT_ORIGIN.to_owned();
    let mut base_path = DEFAULT_BASE_PATH.to_owned();
    let mut arcade_dir: Option<PathBuf> = None;
    let mut target = SiteTarget::Website;

    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        match flag {
            "-h" | "--help" => return Ok(Command::Help),
            "--repo" => repo = PathBuf::from(next_value(args, &mut i, flag)?),
            "--out" => out = Some(PathBuf::from(next_value(args, &mut i, flag)?)),
            "--origin" => origin = next_value(args, &mut i, flag)?,
            "--base-path" => base_path = next_value(args, &mut i, flag)?,
            "--arcade-dir" => arcade_dir = Some(PathBuf::from(next_value(args, &mut i, flag)?)),
            "--target" => target = SiteTarget::parse(&next_value(args, &mut i, flag)?)?,
            other => {
                return Err(SiteError::CliUsage(format!(
                    "Unknown flag '{other}' for build."
                )));
            }
        }
        i += 1;
    }

    let resolved_out =
        out.ok_or_else(|| SiteError::CliUsage("build requires '--out <dir>'.".to_owned()))?;
    Ok(Command::Build(BuildOptions {
        repo,
        out: resolved_out,
        origin,
        base_path,
        arcade_dir,
        target,
    }))
}

fn parse_check(args: &[String]) -> Result<Command, SiteError> {
    let mut repo = PathBuf::from(".");
    let mut out: Option<PathBuf> = None;
    let mut origin = DEFAULT_ORIGIN.to_owned();
    let mut base_path = DEFAULT_BASE_PATH.to_owned();
    let mut arcade_dir: Option<PathBuf> = None;
    let mut target = SiteTarget::Website;

    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        match flag {
            "-h" | "--help" => return Ok(Command::Help),
            "--repo" => repo = PathBuf::from(next_value(args, &mut i, flag)?),
            "--out" => out = Some(PathBuf::from(next_value(args, &mut i, flag)?)),
            "--origin" => origin = next_value(args, &mut i, flag)?,
            "--base-path" => base_path = next_value(args, &mut i, flag)?,
            "--arcade-dir" => arcade_dir = Some(PathBuf::from(next_value(args, &mut i, flag)?)),
            "--target" => target = SiteTarget::parse(&next_value(args, &mut i, flag)?)?,
            other => {
                return Err(SiteError::CliUsage(format!(
                    "Unknown flag '{other}' for check."
                )));
            }
        }
        i += 1;
    }

    Ok(Command::Check(CheckOptions {
        repo,
        out,
        origin,
        base_path,
        arcade_dir,
        target,
    }))
}
