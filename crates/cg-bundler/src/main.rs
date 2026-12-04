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

    /// Also write a Markdown report of where the characters of the minified
    /// bundle go, per origin module and per item, with the size limit and
    /// what is left. The bundle is the same with or without it.
    #[arg(long, value_name = "FILE", conflicts_with = "keep_comments")]
    size_report: Option<PathBuf>,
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
    if let Some(report) = &bundled.terse {
        eprintln!("terse: {report}");
        if let Some(why) = &report.undone {
            eprintln!("warning: panic messages kept: {why}");
        }
    }
    if let Some(report) = &bundled.folded {
        eprintln!("folded: {report}");
        for (name, why) in &report.skipped {
            eprintln!("note: constant `{name}` not folded: {why}");
        }
        if let Some(why) = &report.undone {
            eprintln!("warning: constant switches kept: {why}");
        }
    }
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
    let bundle = bundled.code.clone();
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
    // After the bundle, so that a failing report never keeps it from
    // being written.
    if let Some(path) = &args.size_report {
        let written = bundled.size_report().and_then(|report| {
            std::fs::write(path, report.markdown())
                .map_err(|err| format!("cannot write {}: {err}", path.display()))
        });
        if let Err(err) = written {
            eprintln!("error: size report: {err}");
            return ExitCode::FAILURE;
        }
        eprintln!("wrote the size report {}", path.display());
    }
    ExitCode::SUCCESS
}
