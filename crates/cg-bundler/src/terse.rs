//! Drops the messages of panics from the minified bundle, the minifier's
//! first stage, so that the paste-ready file is shorter. It never runs for
//! the readable bundle (`--keep-comments`), which keeps every message.
//!
//! Only what a panic says changes, never what a bot prints when it does not
//! panic. The stage works on tokens ([`crate::minify::tokens`]) and edits
//! the text at their places:
//!
//! - `panic!(...)`, `unreachable!(...)`, `todo!(...)` and
//!   `unimplemented!(...)` lose their arguments: `panic!()`.
//! - `assert!(c, ...)` and `debug_assert!(c, ...)` keep the condition;
//!   `assert_eq!(a, b, ...)`, `assert_ne!(a, b, ...)` and their `debug_`
//!   forms keep the two values and drop the rest.
//! - `.expect("literal")` becomes `.unwrap()`, only when the argument is one
//!   string literal (`.expect(format!(..))` and `.expect(msg)` stay).
//!
//! `eprintln!`, `println!`, `print!`, `write!` and every other output stay
//! as they are. The arguments that go only run on the panic path, so
//! dropping them changes nothing before a panic. A variable that only they
//! used becomes an unused one: a warning, not an error.
//!
//! A name is left alone when the bundle could mean something else by it: no
//! `expect` is rewritten when the bundle defines a `fn expect` (a method of
//! its own types), and a macro the bundle defines with `macro_rules!` under
//! one of the names above is not touched. A macro inside a `macro_rules!`
//! body is rewritten like any other. The first top-level comma of the
//! arguments ends the part that stays; commas inside brackets, and inside
//! the `<...>` of a turbofish (`f::<A, B>()`), do not count.
//!
//! A program could read a panic's message itself, by catching the panic
//! (`std::panic::catch_unwind`) or with a panic hook (`set_hook`,
//! `take_hook`, `update_hook`): a bundle that names one of them is left
//! whole, and the [`Report`] says why. No bot does today.
//!
//! [`terse`] checks its work with rustc 1.90.0: when the result does not
//! compile, the code comes back unchanged, and the [`Report`] says why.

use crate::minify::{tokens, Kind, Token};
use crate::prune::{self, Rustc};

/// What a stage did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// Panic macros that lost their arguments.
    pub panics: usize,
    /// `assert` family macros that lost their message.
    pub asserts: usize,
    /// `.expect("..")` calls that became `.unwrap()`.
    pub expects: usize,
    /// Characters (UTF-16 units) the stage saved.
    pub saved: usize,
    /// Why the stage was undone, when it was.
    pub undone: Option<String>,
}

impl std::fmt::Display for Report {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "shortened {} panics, {} assertions and {} expects, saving {} characters",
            self.panics, self.asserts, self.expects, self.saved
        )?;
        if let Some(why) = &self.undone {
            write!(f, " (undone: {why})")?;
        }
        Ok(())
    }
}

const PANICS: [&str; 4] = ["panic", "unreachable", "todo", "unimplemented"];

/// How many arguments an assertion keeps, by name.
fn kept(name: &str) -> Option<usize> {
    match name {
        "assert" | "debug_assert" => Some(1),
        "assert_eq" | "assert_ne" | "debug_assert_eq" | "debug_assert_ne" => Some(2),
        _ => None,
    }
}

/// An edit: `source[start..end]` becomes `with`.
struct Edit {
    start: usize,
    end: usize,
    with: &'static str,
    kind: u8,
}

/// `source` with the messages of panics dropped, checked by compiling it.
/// It fails only when `source` itself cannot be lexed; a result that does
/// not compile gives `source` back with the reason in the report.
pub fn terse(source: &str, rustc: &Rustc) -> Result<(String, Report), String> {
    let (text, mut report) = shorten(source)?;
    if text == source {
        return Ok((text, report));
    }
    if let Err(why) = prune::check(&text, rustc) {
        let first = why.lines().find(|l| l.starts_with("error")).unwrap_or("");
        report = Report {
            undone: Some(format!("the shortened code does not compile: {first}")),
            ..Report::default()
        };
        return Ok((source.to_string(), report));
    }
    Ok((text, report))
}

/// The std functions through which a program can read a panic's message:
/// a bundle that names one keeps every message.
const PANIC_READERS: [&str; 4] = ["catch_unwind", "set_hook", "take_hook", "update_hook"];

/// [`terse`] without the compile check.
pub fn shorten(source: &str) -> Result<(String, Report), String> {
    let toks = tokens(source)?;
    let text = |i: usize| toks.get(i).map_or("", |t| t.text.as_str());
    // A bundle that catches panics or hooks them may read their messages.
    if let Some(name) = toks
        .iter()
        .map(|t| t.text.as_str())
        .find(|t| PANIC_READERS.contains(t))
    {
        let report = Report {
            undone: Some(format!(
                "the bundle uses `{name}`, which may read a panic's message"
            )),
            ..Report::default()
        };
        return Ok((source.to_string(), report));
    }
    // Names the bundle defines.
    let own_expect = (0..toks.len()).any(|i| text(i) == "fn" && text(i + 1) == "expect");
    let mut own_macros = Vec::new();
    for i in 0..toks.len() {
        if text(i) == "macro_rules" && text(i + 1) == "!" {
            own_macros.push(text(i + 2));
        }
    }
    let mut edits: Vec<Edit> = Vec::new();
    for i in 0..toks.len() {
        let t = &toks[i];
        if t.kind != Kind::Ident {
            continue;
        }
        let name = t.text.as_str();
        let after_dot = i > 0 && text(i - 1) == ".";
        if name == "expect" && after_dot && !own_expect {
            if text(i + 1) == "("
                && toks.get(i + 2).is_some_and(is_plain_string)
                && text(i + 3) == ")"
            {
                edits.push(Edit {
                    start: t.start,
                    end: toks[i + 3].end,
                    with: "unwrap()",
                    kind: 2,
                });
            }
            continue;
        }
        let is_panic = PANICS.contains(&name);
        let keep = kept(name);
        if after_dot
            || !(is_panic || keep.is_some())
            || own_macros.contains(&name)
            || text(i + 1) != "!"
            || !matches!(text(i + 2), "(" | "[" | "{")
        {
            continue;
        }
        let open = i + 2;
        let Some(close) = matching(&toks, open) else {
            continue;
        };
        if is_panic {
            if close > open + 1 {
                edits.push(Edit {
                    start: toks[open].end,
                    end: toks[close].start,
                    with: "",
                    kind: 0,
                });
            }
        } else if let Some(keep) = keep {
            // The end of the last argument that stays, if more follow.
            let mut seen = 0;
            let mut cut = None;
            for comma in top_level_commas(&toks, open, close) {
                seen += 1;
                if seen == keep {
                    // Only a comma followed by something is a message.
                    if comma + 1 < close {
                        cut = Some(comma);
                    }
                    break;
                }
            }
            if let Some(comma) = cut {
                edits.push(Edit {
                    start: toks[comma].start,
                    end: toks[close].start,
                    with: "",
                    kind: 1,
                });
            }
        }
    }
    // An edit inside another one goes with it.
    edits.sort_by_key(|e| e.start);
    let mut out = String::with_capacity(source.len());
    let mut report = Report::default();
    let mut at = 0;
    for edit in &edits {
        if edit.start < at {
            continue;
        }
        out.push_str(&source[at..edit.start]);
        out.push_str(edit.with);
        at = edit.end;
        match edit.kind {
            0 => report.panics += 1,
            1 => report.asserts += 1,
            _ => report.expects += 1,
        }
    }
    out.push_str(&source[at..]);
    report.saved = crate::cg_size(source) - crate::cg_size(&out);
    Ok((out, report))
}

/// Whether `token` is a string literal that is not a byte or C string.
fn is_plain_string(token: &Token) -> bool {
    token.kind == Kind::Str && (token.text.starts_with('"') || token.text.starts_with('r'))
}

/// The index of the delimiter that closes the one at `open`.
fn matching(toks: &[Token], open: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (i, t) in toks.iter().enumerate().skip(open) {
        if t.kind != Kind::Punct {
            continue;
        }
        match t.text.as_str() {
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// The indexes of the commas between the delimiters at `open` and `close`
/// that are not inside brackets or a turbofish.
fn top_level_commas(toks: &[Token], open: usize, close: usize) -> Vec<usize> {
    let mut commas = Vec::new();
    let mut depth = 0usize;
    // Open `<` of turbofishes, in `depth` terms.
    let mut angle = 0usize;
    for i in open + 1..close {
        let t = &toks[i];
        if t.kind != Kind::Punct {
            continue;
        }
        match t.text.as_str() {
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" => depth = depth.saturating_sub(1),
            "<" if angle > 0 || (i > 0 && toks[i - 1].text == "::") => angle += 1,
            ">" if angle > 0 => angle -= 1,
            ">>" if angle > 0 => angle = angle.saturating_sub(2),
            "," if depth == 0 && angle == 0 => commas.push(i),
            _ => {}
        }
    }
    commas
}

#[cfg(test)]
mod tests;
