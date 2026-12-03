//! `cg-bundler`: writes a bot and the workspace crates it uses as one Rust
//! file to paste into CodinGame.

use std::path::PathBuf;
use std::process::ExitCode;

use cg_bundler::{bundle_package_report, cg_size, Options, SIZE_LIMIT};
use clap::Parser;

/// Bundles a bot package and the workspace crates it uses into one Rust file
/// that CodinGame accepts.
#[derive(Parser)]
#[command(name = "cg-bundler")]
struct Args {
    /// The bot's package name, for example `uttt-bot-random`.
    package: String,

    /// Write the bundle to this file instead of stdout.
    #[arg(short, long, value_name = "FILE")]
    output: Option<PathBuf>,

    /// Cargo.toml of the workspace [default: the one of the current directory].
    #[arg(long, value_name = "PATH")]
    manifest_path: Option<PathBuf>,

    /// Skip formatting with rustfmt.
    #[arg(long)]
    no_format: bool,

    /// Write the readable bundle, with comments and rustfmt's layout, instead
    /// of the minified one (ADR 0045). Only the minified one needs rustc
    /// 1.90.0 (found with rustup, or named by CG_RUSTC).
    #[arg(long)]
    keep_comments: bool,
}

fn main() -> ExitCode {
    let args = Args::parse();
    let options = Options {
        format: !args.no_format,
        minify: !args.keep_comments,
    };
    let bundled = match bundle_package_report(&args.package, args.manifest_path.as_deref(), options)
    {
        Ok(bundled) => bundled,
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::FAILURE;
        }
    };
    if let Some(report) = &bundled.pruned {
        eprintln!("pruned: {report}");
    }
    if let Some(report) = &bundled.flattened {
        eprintln!("flattened: {report}");
        if let Some(why) = &report.skipped {
            eprintln!("warning: not flattened: {why}; the bundle keeps its modules and is larger");
        }
    }
    if let Some(report) = &bundled.renamed {
        eprintln!("renamed: {report}");
    }
    let bundle = bundled.code;
    if cg_size(&bundle) > SIZE_LIMIT {
        eprintln!(
            "warning: the bundle is {} characters (UTF-16 units), over CodinGame's limit of {SIZE_LIMIT}",
            cg_size(&bundle)
        );
    }
    match &args.output {
        Some(path) => {
            if let Err(err) = std::fs::write(path, &bundle) {
                eprintln!("error: cannot write {}: {err}", path.display());
                return ExitCode::FAILURE;
            }
            eprintln!(
                "wrote {} ({} characters, {} bytes)",
                path.display(),
                cg_size(&bundle),
                bundle.len()
            );
        }
        None => print!("{bundle}"),
    }
    ExitCode::SUCCESS
}
