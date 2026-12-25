//! Bundles a bot and the workspace crates it uses into one Rust file that
//! CodinGame accepts.
//!
//! The bundler works on text. By default it then minifies the result to
//! save room under CodinGame's size limit (ADR 0016, ADR 0045, ADR 0046),
//! in stages that are each checked: it drops the messages of panics
//! (module [`terse`]), folds the conditions that a constant decides, so that
//! the code a switch turns off is no longer used (module [`fold`], ADR 0068
//! "The bundler folds constant switches"), removes the items that rustc
//! 1.90.0 reports as never used, and the derived traits and std trait impls that
//! the code compiles without (module [`prune`]), puts every item at the root
//! without modules, `use` declarations of its own items, module paths and
//! `pub` (module [`flatten`]), gives the names the bundle
//! defines the shortest names not otherwise used and writes `self` and some
//! types shorter (module [`rename`]), then reads the code token by token
//! and writes back only the whitespace Rust needs, without comments (module
//! [`minify`]); the result is compiled once more. The minifier runs rustc
//! 1.90.0 whatever the session's compiler, found with rustup or named by
//! `CG_RUSTC`, and fails without it. `--keep-comments` gives the readable
//! bundle instead, with comments and rustfmt's layout, which a release keeps
//! beside its minified file (ADR 0045); it needs no rustc 1.90.0. Both come
//! from the same expanded and rewritten code, but only the readable bundle
//! puts `#[allow(dead_code, unused_imports)]` on the library modules. The
//! bundler relies on these conventions, which keep the text transformations
//! safe:
//!
//! - Modules live in files declared with `mod name;` on a line of their own
//!   (optionally `pub` or `pub(...)`). `#[path]` attributes are not allowed.
//! - A `mod name;` line preceded by a `#[cfg(test)]` line is dropped, so tests
//!   belong in their own files (`#[cfg(test)] mod tests;`).
//! - A line that is exactly `#[cfg(feature = "analysis")]` is dropped with
//!   the line after it, which must be the item itself on one line (a field,
//!   a field initializer, a `mod name;`, a `use`, a statement ending on that
//!   line), with no attribute, comment or blank line between. Analysis-only
//!   code goes there, so bots do not carry it. The bundler rejects, with the
//!   file and line, a marker whose next line is blank, an attribute (another
//!   marker included), a comment, or has unbalanced `()`, `[]` or `{}`. It
//!   reads lines, not Rust, so it cannot tell a marker inside a multi-line
//!   string literal from code: markers belong on lines of code. Rustc
//!   ignores the marked item when the feature is off, so a wrong drop of a
//!   plain line can only stop the bundle from compiling.
//! - A bot may only depend on workspace crates, and those crates may only
//!   depend on other workspace crates: CodinGame offers no crates.io. An
//!   optional dependency (of `analysis`) is left out of the bundle.
//! - Code refers to other workspace crates by their crate name (`cg_core::`)
//!   and to its own crate with `crate::` or `$crate::`.
//!
//! Each library becomes a module at the root of the bundle (`mod cg_core
//! { ... }`), and paths are rewritten to match: `cg_core::x` becomes
//! `crate::cg_core::x`, and `crate::x` inside `cg_core` becomes
//! `crate::cg_core::x`.
//!
//! `--size-report FILE` also writes a Markdown report of where the
//! characters of the minified bundle go, per origin module and per item
//! (module [`size`]); the bundle is the same with and without it.

pub mod expand;
pub mod flatten;
pub mod fold;
pub mod minify;
pub mod plan;
pub mod prune;
pub mod rename;
pub mod rewrite;
pub mod size;
pub mod terse;

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::plan::Plan;

/// CodinGame's code size limit, in characters counted as UTF-16 units
/// (ADR 0037).
pub const SIZE_LIMIT: usize = 100_000;

/// The size of `code` as CodinGame counts it: UTF-16 units, so a character
/// above U+FFFF counts as two (ADR 0037).
pub fn cg_size(code: &str) -> usize {
    code.encode_utf16().count()
}

/// How a bundle is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    /// Formats the code with `rustfmt`, which also checks that it parses.
    pub format: bool,
    /// Minifies the bundle, which needs rustc 1.90.0; `false` gives the
    /// readable bundle, with its comments and layout (ADR 0045, ADR 0046).
    pub minify: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            format: true,
            minify: true,
        }
    }
}

/// A bundle and what the minifier did to it.
#[derive(Clone, Debug)]
pub struct Bundled {
    pub code: String,
    /// What the minifier did to the panic messages, when it ran.
    pub terse: Option<terse::Report>,
    /// What the minifier folded, when it ran.
    pub folded: Option<fold::Report>,
    /// What the minifier removed, when it ran.
    pub pruned: Option<prune::Report>,
    /// What the minifier did to the modules, when it ran.
    pub flattened: Option<flatten::Report>,
    /// What the minifier renamed and shortened, when it ran.
    pub renamed: Option<rename::Report>,
    /// The code after each stage of the minifier, when it ran, so that the
    /// tests check the bundler's own stages instead of running them again.
    pub stages: Option<Stages>,
    /// The bot's package, its crate and the workspace crates it uses, for
    /// [`Bundled::size_report`].
    pub package: String,
    pub bot_crate: String,
    pub libraries: Vec<String>,
}

impl Bundled {
    /// Where the characters of the minified bundle go ([`size`]). It reads
    /// the bundle and the stages, and changes neither. It fails for a
    /// readable bundle, which has no stages.
    pub fn size_report(&self) -> Result<size::Report, String> {
        let stages = self
            .stages
            .as_ref()
            .ok_or("a size report needs the minified bundle (not --keep-comments)")?;
        size::report(
            &self.package,
            &self.bot_crate,
            &self.libraries,
            self.renamed.as_ref().map_or(&[], |r| &r.aliases),
            &stages.pruned,
            &self.code,
        )
    }
}

/// The code after each stage of the minifier, without the header.
#[derive(Clone, Debug)]
pub struct Stages {
    /// The joined code without the messages of its panics.
    pub terse: String,
    /// The code with the conditions that constants decide folded.
    pub folded: String,
    /// The joined code without its unused items.
    pub pruned: String,
    /// The pruned code with every item at the root.
    pub flattened: String,
    /// The flattened code with names, `self`, types and numbers shortened.
    pub renamed: String,
}

/// Builds the bundled source of `plan`. Its first line is a comment that
/// names the package, minified or not (the release checks read it).
pub fn bundle(plan: &Plan, options: Options) -> Result<String, String> {
    bundle_report(plan, options).map(|bundled| bundled.code)
}

/// The code of `plan` joined into one file, before the minifier and without
/// the header: what the readable bundle holds after its header, and, without
/// the `allow` on library modules, what the minifier starts from.
pub fn joined(plan: &Plan, options: Options) -> Result<String, String> {
    let libraries: Vec<String> = plan.libraries.iter().map(|lib| lib.name.clone()).collect();
    let bot = expand::expand_crate(&plan.bot.root)?;
    let mut code = rewrite::rewrite(&bot, None, &libraries);
    for library in &plan.libraries {
        let source = expand::expand_crate(&library.root)?;
        // A bot rarely uses all of a library. The minifier removes what it
        // does not use, so its output needs no `allow`.
        code.push('\n');
        if !options.minify {
            code.push_str("#[allow(dead_code, unused_imports)]\n");
        }
        code.push_str(&format!("mod {} {{\n", library.name));
        code.push_str(&rewrite::rewrite(&source, Some(&library.name), &libraries));
        code.push_str("}\n");
    }
    if options.format {
        code = rustfmt(&code)?;
    }
    Ok(code)
}

/// As [`bundle`], with what the minifier did.
pub fn bundle_report(plan: &Plan, options: Options) -> Result<Bundled, String> {
    // Before bundling, so that a missing compiler fails early.
    let rustc = match options.minify {
        true => Some(prune::Rustc::find()?),
        false => None,
    };
    let code = joined(plan, options)?;

    if let Some(rustc) = &rustc {
        let header = format!(
            "// Bundled by cg-bundler from the `{}` package. Minified (ADR 0045).\n",
            plan.package
        );
        let (terse_code, terse) = terse::terse(&code, rustc)
            .map_err(|err| format!("cannot shorten the panic messages: {err}"))?;
        let (folded_code, folded) = fold::fold(&terse_code, rustc)
            .map_err(|err| format!("cannot fold the constant switches: {err}"))?;
        let (pruned_code, pruned) = prune::prune(&folded_code, rustc)
            .map_err(|err| format!("cannot remove unused items: {err}"))?;
        let (flattened_code, flattened) = flatten::flatten(&pruned_code, rustc)
            .map_err(|err| format!("cannot flatten the modules: {err}"))?;
        let (renamed_code, renamed) = rename::rename(&flattened_code, rustc)
            .map_err(|err| format!("cannot rename: {err}"))?;
        let code = minify::minify(&renamed_code)
            .map_err(|err| format!("cannot minify the bundle: {err}"))?;
        prune::check(&code, rustc).map_err(|err| format!("the minified bundle is wrong: {err}"))?;
        return Ok(Bundled {
            code: header + &code,
            terse: Some(terse),
            folded: Some(folded),
            pruned: Some(pruned),
            flattened: Some(flattened),
            renamed: Some(renamed),
            stages: Some(Stages {
                terse: terse_code,
                folded: folded_code,
                pruned: pruned_code,
                flattened: flattened_code,
                renamed: renamed_code,
            }),
            package: plan.package.clone(),
            bot_crate: plan.bot.name.clone(),
            libraries: plan.libraries.iter().map(|lib| lib.name.clone()).collect(),
        });
    }
    let mut header = format!(
        "// Bundled by cg-bundler from the `{}` package. Do not edit this file:\n\
         // change the sources in the repository and bundle again.\n",
        plan.package
    );
    if !plan.libraries.is_empty() {
        let names: Vec<&str> = plan.libraries.iter().map(|lib| lib.name.as_str()).collect();
        header.push_str(&format!(
            "// Workspace crates included below: {}.\n",
            names.join(", ")
        ));
    }
    header.push('\n');
    Ok(Bundled {
        code: header + &code,
        terse: None,
        folded: None,
        pruned: None,
        flattened: None,
        renamed: None,
        stages: None,
        package: plan.package.clone(),
        bot_crate: plan.bot.name.clone(),
        libraries: plan.libraries.iter().map(|lib| lib.name.clone()).collect(),
    })
}

/// Formats Rust source with `rustfmt`, 2021 edition.
fn rustfmt(source: &str) -> Result<String, String> {
    let mut child = Command::new("rustfmt")
        .args(["--edition", "2021", "--emit", "stdout"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| format!("cannot run rustfmt ({err}); use --no-format to skip it"))?;
    let mut stdin = child.stdin.take().expect("stdin is piped");
    let input = source.to_string();
    // Write from another thread so a large output cannot block the input.
    let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
    let output = child
        .wait_with_output()
        .map_err(|err| format!("rustfmt failed: {err}"))?;
    writer
        .join()
        .map_err(|_| "rustfmt input thread panicked".to_string())?
        .map_err(|err| format!("cannot send the bundle to rustfmt: {err}"))?;
    if !output.status.success() {
        return Err(format!(
            "rustfmt rejected the bundle, so it would not compile either:\n{}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    String::from_utf8(output.stdout).map_err(|err| format!("rustfmt output is not UTF-8: {err}"))
}

/// Bundles the bot package `package` of the workspace containing `manifest`.
pub fn bundle_package(
    package: &str,
    manifest: Option<&Path>,
    options: Options,
) -> Result<String, String> {
    bundle_package_report(package, manifest, options).map(|bundled| bundled.code)
}

/// As [`bundle_package`], with what the minifier did.
pub fn bundle_package_report(
    package: &str,
    manifest: Option<&Path>,
    options: Options,
) -> Result<Bundled, String> {
    let plan = plan::plan(package, manifest)?;
    bundle_report(&plan, options)
}
