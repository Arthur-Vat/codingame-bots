//! Writes two things shorter, the minifier's stage after [`crate::rename`]
//! and before [`crate::minify`] (ADR 0045, ADR 0046). Both keep a program's
//! meaning, and both are made on tokens ([`crate::minify::tokens`]):
//!
//! - **Tail returns.** The last statement of the body of a `fn`, or of a
//!   closure with braces (`|x| { .. }`, after `=`, `(`, `,`, `move`... only),
//!   when it is `return e;` becomes `e`, and a last `return;` goes. Only
//!   that outermost block counts: a `return` in an `if`, a `match`, a loop
//!   or any nested block stays, and so does one that another statement
//!   follows. A `fn` inside a macro's definition is left alone, and so is
//!   one with no name token after `fn` (`fn(u8) -> u8` types). A function
//!   body's value is the value of its tail expression, which is what
//!   `return e;` as its last statement gives, so the two are the same
//!   program; a tail expression keeps its temporaries a little longer
//!   (edition 2021), which rustc rejects when it matters.
//! - **`for` loops over `.iter()`.** `for p in X.iter() {` becomes
//!   `for p in &X {`, and `.iter_mut()` becomes `&mut X`, where `X` is a
//!   path or field chain (`a`, `self.a`, `a.b.c`, `a::B`) that may be
//!   indexed (`a[i]`), and `.iter()` or `.iter_mut()` is right before the
//!   loop body's `{`. So `for (i, x) in v.iter().enumerate()` and
//!   `for x in f().iter()` are kept. For the collections, slices and arrays
//!   of std, `(&X).into_iter()` is the same iterator as `X.iter()` (and
//!   `&mut X` as `X.iter_mut()`), the one `for` calls on `&X`. The two can
//!   differ only in two ways. (a) A trait of the bundle declares or provides
//!   a method named `iter` or `iter_mut`, which it may implement for a std
//!   collection (`X.iter()` then calls that one, while `&X` does not). (b) The
//!   bundle implements `IntoIterator` for some type (`&X` then reaches that
//!   impl). So when a `trait` body holds a `fn iter` or `fn iter_mut`, or
//!   `IntoIterator` is followed by `for`, the loops of the whole bundle are
//!   left as they are. Without those, an inherent `fn iter` of the bundle's
//!   own type does not matter: when `X` is a std collection, slice or array,
//!   method lookup for `X.iter()` cannot reach an inherent method of a type
//!   of the bundle (the bundle cannot add inherent methods to a type of std),
//!   so it finds std's `iter`, which `(&X).into_iter()` is the same as. When
//!   `X` is a type of the bundle, `&X` has no `IntoIterator` (rule b, and a
//!   `Deref` to a `Vec` does not give `&X` one either), so the rewrite does
//!   not compile and is undone. With the two refusals absent, a rewrite that
//!   compiles is the same program, and one that does not (`X` is a type of
//!   the bundle, itself a reference or a smart pointer, or a type with no
//!   `IntoIterator` for `&X`) is undone.
//!
//! The result is compiled with rustc 1.90.0 ([`crate::prune`]'s compiler).
//! Each rewrite is one [`Unit`]. When the result does not compile, the units
//! are halved until those that rustc rejects are found; those are undone
//! and counted as refused in the [`Report`].

use std::collections::BTreeSet;

use crate::minify::{tokens, Kind, Token};
use crate::prune::{Compiler, Outcome, Rustc};

/// What the stage did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// Tail `return e;` rewritten as `e` (and `return;` dropped).
    pub tails: usize,
    /// `for` loops over `.iter()` or `.iter_mut()` rewritten.
    pub loops: usize,
    /// Why no loop was rewritten, when the bundle defines `iter`,
    /// `iter_mut` or an `IntoIterator`.
    pub loops_refused: Option<String>,
    /// Rewrites that rustc rejected, undone.
    pub refused: usize,
    /// Compiles asked for.
    pub compiles: usize,
}

impl std::fmt::Display for Report {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} tail returns, {} loops over iter, {} rewrites that do not compile undone, \
             {} compiles",
            self.tails, self.loops, self.refused, self.compiles
        )?;
        if let Some(why) = &self.loops_refused {
            write!(f, " (loops left as they are: {why})")?;
        }
        Ok(())
    }
}

/// The kinds of rewrite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Form {
    Tail,
    Loop,
}

/// One rewrite: replacements of byte ranges of the source.
#[derive(Clone, Debug)]
struct Unit {
    form: Form,
    /// `(start, end, text)`, in order and not overlapping.
    changes: Vec<(usize, usize, &'static str)>,
}

/// `source` with the tail returns and the `iter` loops rewritten, and what
/// was done. It fails if `source` cannot be lexed or rustc cannot be run.
pub fn shorten(source: &str, rustc: &Rustc) -> Result<(String, Report), String> {
    let tokens = tokens(source).map_err(|err| format!("cannot read the bundle: {err}"))?;
    let (units, loops_refused) = units(&tokens);
    let mut compiler = Compiler::new(rustc)?;
    let mut accepted = Vec::new();
    let all: Vec<usize> = (0..units.len()).collect();
    settle(&mut compiler, source, &units, &mut accepted, &all)?;
    let text = apply(source, &units, &accepted);
    let count = |form| accepted.iter().filter(|&&i| units[i].form == form).count();
    let report = Report {
        tails: count(Form::Tail),
        loops: count(Form::Loop),
        loops_refused,
        refused: units.len() - accepted.len(),
        compiles: compiler.compiles(),
    };
    Ok((text, report))
}

/// Adds to `accepted` the units of `candidates` that compile together with
/// it, by halving.
fn settle(
    compiler: &mut Compiler<'_>,
    source: &str,
    units: &[Unit],
    accepted: &mut Vec<usize>,
    candidates: &[usize],
) -> Result<(), String> {
    if candidates.is_empty() {
        return Ok(());
    }
    let mut trial = accepted.clone();
    trial.extend_from_slice(candidates);
    if let Outcome::Compiled(_) = compiler.compile(&apply(source, units, &trial))? {
        *accepted = trial;
        return Ok(());
    }
    if candidates.len() == 1 {
        return Ok(());
    }
    let (left, right) = candidates.split_at(candidates.len() / 2);
    settle(compiler, source, units, accepted, left)?;
    settle(compiler, source, units, accepted, right)
}

/// `source` with the changes of the units `chosen`.
fn apply(source: &str, units: &[Unit], chosen: &[usize]) -> String {
    let mut changes: Vec<(usize, usize, &str)> = chosen
        .iter()
        .flat_map(|&i| units[i].changes.iter().copied())
        .collect();
    changes.sort_by_key(|&(start, end, _)| (start, end));
    let mut out = String::with_capacity(source.len());
    let mut at = 0;
    for (start, end, text) in changes {
        out.push_str(&source[at..start]);
        out.push_str(text);
        at = end;
    }
    out.push_str(&source[at..]);
    out
}

/// Every rewrite that `tokens` allow, and why the loops are not among them
/// when the bundle defines `iter`, `iter_mut` or an `IntoIterator`.
fn units(tokens: &[Token]) -> (Vec<Unit>, Option<String>) {
    let text = |i: usize| tokens.get(i).map_or("", |t| t.text.as_str());
    let matching = matching(tokens);
    let skipped = macro_definitions(tokens, &matching);
    let mut units = Vec::new();
    let mut bodies = BTreeSet::new();
    for (i, token) in tokens.iter().enumerate() {
        if token.kind != Kind::Ident || skipped.iter().any(|&(a, b)| a <= i && i < b) {
            continue;
        }
        if token.text == "fn" && tokens.get(i + 1).is_some_and(|t| t.kind == Kind::Ident) {
            if let Some(open) = fn_body(tokens, i + 2) {
                bodies.insert(open);
            }
        }
    }
    for (i, token) in tokens.iter().enumerate() {
        if token.text == "{" && closure_body(tokens, i) && !is_skipped(&skipped, i) {
            bodies.insert(i);
        }
    }
    for open in bodies {
        if let Some(&close) = matching.get(open).and_then(|c| c.as_ref()) {
            if let Some(unit) = tail_return(tokens, open, close) {
                units.push(unit);
            }
        }
    }

    let refusal = trait_iter(tokens, &matching)
        .map(|name| format!("a trait of the bundle has `fn {name}`"))
        .or_else(|| {
            tokens
                .iter()
                .enumerate()
                .any(|(i, t)| t.text == "IntoIterator" && text(i + 1) == "for")
                .then(|| "the bundle implements `IntoIterator`".to_string())
        });
    if refusal.is_none() {
        for i in 0..tokens.len() {
            if text(i) == "in" && !is_skipped(&skipped, i) {
                if let Some(unit) = iter_loop(tokens, &matching, i) {
                    units.push(unit);
                }
            }
        }
    }
    units.sort_by_key(|u| u.changes[0].0);
    (units, refusal)
}

/// The name `iter` or `iter_mut`, when a `trait` body of `tokens` declares
/// or provides a method of that name.
fn trait_iter<'a>(tokens: &'a [Token], matching: &[Option<usize>]) -> Option<&'a str> {
    let text = |i: usize| tokens.get(i).map_or("", |t| t.text.as_str());
    for (i, t) in tokens.iter().enumerate() {
        if t.kind != Kind::Ident || t.text != "trait" {
            continue;
        }
        let Some(open) = (i + 1..tokens.len())
            .take_while(|&j| text(j) != ";")
            .find(|&j| text(j) == "{")
        else {
            continue;
        };
        let Some(close) = matching[open] else {
            continue;
        };
        for j in open..close {
            if text(j) == "fn" && matches!(text(j + 1), "iter" | "iter_mut") {
                return Some(&tokens[j + 1].text);
            }
        }
    }
    None
}

fn is_skipped(skipped: &[(usize, usize)], i: usize) -> bool {
    skipped.iter().any(|&(a, b)| a <= i && i < b)
}

/// For each opening bracket token, the index of its closing one.
fn matching(tokens: &[Token]) -> Vec<Option<usize>> {
    let mut out = vec![None; tokens.len()];
    let mut stack = Vec::new();
    for (i, t) in tokens.iter().enumerate() {
        if t.kind != Kind::Punct {
            continue;
        }
        match t.text.as_str() {
            "(" | "[" | "{" => stack.push(i),
            ")" | "]" | "}" => {
                if let Some(open) = stack.pop() {
                    out[open] = Some(i);
                }
            }
            _ => {}
        }
    }
    out
}

/// The token ranges of the `macro_rules!` definitions.
fn macro_definitions(tokens: &[Token], matching: &[Option<usize>]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for i in 0..tokens.len() {
        if tokens[i].text == "macro_rules" && tokens.get(i + 1).is_some_and(|t| t.text == "!") {
            let open = (i + 2..tokens.len().min(i + 4))
                .find(|&j| matches!(tokens[j].text.as_str(), "{" | "(" | "["));
            if let Some(end) = open.and_then(|o| matching[o]) {
                out.push((i, end + 1));
            }
        }
    }
    out
}

/// The `{` that opens the body of the `fn` whose name is before `from`, if
/// it has one: the first `{` outside parentheses and brackets, unless a `;`
/// comes first.
fn fn_body(tokens: &[Token], from: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (i, t) in tokens.iter().enumerate().skip(from) {
        if t.kind != Kind::Punct {
            continue;
        }
        match t.text.as_str() {
            "(" | "[" => depth += 1,
            ")" | "]" => depth = depth.checked_sub(1)?,
            "{" if depth == 0 => return Some(i),
            ";" if depth == 0 => return None,
            "}" => return None,
            _ => {}
        }
    }
    None
}

/// Whether the `{` at `open` is the body of a closure: it follows `||` or
/// `|params|`, and the closure starts where no operand could end (after
/// `=`, `(`, `,`, `move`...), so that `a || { b }` is not one.
fn closure_body(tokens: &[Token], open: usize) -> bool {
    let Some(bar) = open.checked_sub(1) else {
        return false;
    };
    let first = match tokens[bar].text.as_str() {
        "||" => bar,
        "|" => {
            let mut j = bar;
            loop {
                if j == 0 {
                    return false;
                }
                j -= 1;
                match tokens[j].text.as_str() {
                    "|" => break j,
                    ";" | "{" | "}" => return false,
                    _ => {}
                }
            }
        }
        _ => return false,
    };
    let mut before = first;
    if before > 0 && tokens[before - 1].text == "move" {
        before -= 1;
    }
    before > 0
        && matches!(
            tokens[before - 1].text.as_str(),
            "(" | "," | "=" | "{" | "[" | ";" | "=>" | ":"
        )
}

/// The rewrite of the tail `return` of the block `open..close`, if it has
/// one.
fn tail_return(tokens: &[Token], open: usize, close: usize) -> Option<Unit> {
    let last = close.checked_sub(1)?;
    if last <= open || tokens[last].text != ";" {
        return None;
    }
    // The start of the last statement: after the last `;` not inside
    // brackets, or after a block that a `return` follows.
    let mut start = open + 1;
    let mut depth = 0usize;
    for (i, t) in tokens.iter().enumerate().take(last).skip(open + 1) {
        if t.kind != Kind::Punct {
            continue;
        }
        match t.text.as_str() {
            "(" | "[" | "{" => depth += 1,
            ")" | "]" => depth = depth.checked_sub(1)?,
            "}" => {
                depth = depth.checked_sub(1)?;
                // Only a block that a `return` follows ends a statement here: a
                // `}` before a `;` or a `.` ends part of one.
                if depth == 0 && tokens.get(i + 1).is_some_and(|t| t.text == "return") {
                    start = i + 1;
                }
            }
            ";" if depth == 0 => start = i + 1,
            _ => {}
        }
    }
    if depth != 0 || start >= last {
        return None;
    }
    let keyword = &tokens[start];
    if keyword.kind != Kind::Ident || keyword.text != "return" {
        return None;
    }
    let (semicolon, end) = (&tokens[last], tokens[last].end);
    Some(Unit {
        form: Form::Tail,
        changes: vec![(keyword.start, keyword.end, ""), (semicolon.start, end, "")],
    })
}

/// The rewrite of the loop whose `in` is at `at`, if its iterable is `X`
/// then `.iter()` or `.iter_mut()` then `{`.
fn iter_loop(tokens: &[Token], matching: &[Option<usize>], at: usize) -> Option<Unit> {
    let text = |i: usize| tokens.get(i).map_or("", |t| t.text.as_str());
    let kind = |i: usize| tokens.get(i).map(|t| t.kind);
    let first = at + 1;
    let mut i = first;
    if kind(i) != Some(Kind::Ident) || is_keyword(text(i)) {
        return None;
    }
    i += 1;
    loop {
        match text(i) {
            "." | "::" if kind(i + 1) == Some(Kind::Ident) && !is_keyword(text(i + 1)) => {
                // `.iter` is the end, not a field, when `()` and `{` follow.
                if text(i) == "." && matches!(text(i + 1), "iter" | "iter_mut") {
                    if text(i + 2) == "(" && text(i + 3) == ")" && text(i + 4) == "{" {
                        let mutable = text(i + 1) == "iter_mut";
                        return Some(Unit {
                            form: Form::Loop,
                            changes: vec![
                                (
                                    tokens[first].start,
                                    tokens[first].start,
                                    if mutable { "&mut " } else { "&" },
                                ),
                                (tokens[i].start, tokens[i + 3].end, ""),
                            ],
                        });
                    }
                    return None;
                }
                i += 2;
            }
            "[" => i = matching.get(i).copied().flatten()? + 1,
            _ => return None,
        }
    }
}

fn is_keyword(word: &str) -> bool {
    matches!(
        word,
        "as" | "async"
            | "await"
            | "break"
            | "const"
            | "continue"
            | "crate"
            | "dyn"
            | "else"
            | "enum"
            | "extern"
            | "false"
            | "fn"
            | "for"
            | "if"
            | "impl"
            | "in"
            | "let"
            | "loop"
            | "match"
            | "mod"
            | "move"
            | "mut"
            | "pub"
            | "ref"
            | "return"
            | "static"
            | "struct"
            | "super"
            | "trait"
            | "true"
            | "type"
            | "unsafe"
            | "use"
            | "where"
            | "while"
    )
}

#[cfg(test)]
mod tests;
