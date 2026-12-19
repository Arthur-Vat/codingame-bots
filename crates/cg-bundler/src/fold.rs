//! Folds the conditions that a constant decides out of the minified bundle,
//! the minifier's second stage, between [`crate::terse`] and
//! [`crate::prune`] (ADR 0068, "The bundler folds constant switches"). It
//! never runs for the readable bundle (`--keep-comments`).
//!
//! A bot keeps its experiment switches as constants (`const X: bool =
//! false;`, `const N: u8 = 0;`, `const K: Option<usize> = None;`), and what
//! a switch turns off is still compiled, so [`crate::prune`] cannot remove
//! it: the code that reads the switch uses it. This stage rewrites the
//! conditions that read a constant, so that the switched-off code is no
//! longer used and the pruner removes it.
//!
//! **Constants.** A constant item `const NAME: TYPE = EXPR;` at module level
//! (not in an `impl`, a `trait` or a function) is known when `EXPR` is made
//! of `true` and `false`, integer literals, `None`, `Some(..)`, `u8::MAX`
//! and the like (`MAX`, `MIN`, `BITS` of the integer types up to 64 bits),
//! parentheses, paths ending in a known constant, the operators `!`, unary
//! `-`, `==`, `!=`, `<`, `<=`, `>`, `>=`, `&&`, `||`, `+`, `-`, `*` on
//! integers, and `.is_some()` and `.is_none()` on an option; its type is
//! `bool`, an integer type or `Option<..>`, and the value must have that
//! shape. Anything else is not known and nothing reads it.
//!
//! **Scope.** The stage works on text and does not resolve names, so it
//! reads a constant only when its name cannot mean anything else in the
//! bundle: the name is defined once, and every other place where it
//! appears is a plain use. A name that appears after `let`, `mut`, `ref`,
//! `fn`, `struct`, `enum`, `union`, `mod`, `type`, `trait`, `const`,
//! `static`, `as`, `.`, `$` or `|`, or before `:`, `::`, `=`, `@`, `(`,
//! `!` or `|`, or between the `<` and the `>` of a generic, is not read, and
//! the [`Report`] says where the name appears. A path (`crate::search::X`,
//! `strategy::STRATEGY`) is a use of the constant when its last segment
//! matches.
//!
//! **Conditions.** Only the condition of an `if` (and of an `else if`) is
//! rewritten, and `if let` is left alone. The condition is split on its
//! `||` and `&&` outside brackets (a condition with a closure, a range, an
//! assignment, `return`, `match`, `if` or `let` at that level is left
//! alone), and each operand that is a known constant (`!X`, `TURN != 0`,
//! `X.is_some()`) has its value. Then, as Rust evaluates it: an operand
//! that is `true` in a `&&` chain, or `false` in a `||` chain, goes; what
//! follows a `false` in a `&&` chain, or a `true` in a `||` chain, goes
//! (the operands before it are still evaluated); an operand in parentheses
//! (and `!(..)`) is simplified in turn. A condition that becomes `true` or
//! `false` leaves the `if` to its branch: `if true { A } else { B }`
//! becomes `{ A }`, `if false { A } else { B }` becomes `{ B }` (or the
//! `if` of an `else if`), and `if false { A }` goes (a statement) or
//! becomes `{}` (anywhere else), with the `else` before it when it
//! follows one. When `{ A }` ends with `return`, what follows it in the
//! enclosing block can never run and goes too, which frees what only that
//! code used. The rewrites repeat until none is left. `match`, `while` and
//! `if let` are not folded.
//!
//! [`fold`] checks its work with rustc 1.90.0: when the result does not
//! compile, it tries again without cutting what follows a `return`, and
//! when that does not compile either, the code comes back unchanged and the
//! [`Report`] says why. The constants themselves stay; when nothing reads
//! them any more, [`crate::prune`] removes them.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::minify::{tokens, Kind, Token};
use crate::prune::{self, Rustc};

/// What a stage did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// `if`s decided by a constant: replaced by a branch, or removed.
    pub ifs: usize,
    /// Conditions made shorter without being decided.
    pub conditions: usize,
    /// Blocks whose code after a `return` was cut.
    pub cut: usize,
    /// The constants whose reads were folded, with the number of reads.
    pub consts: BTreeMap<String, usize>,
    /// Constants that are known but not read, with the reason.
    pub skipped: Vec<(String, String)>,
    /// Characters (UTF-16 units) the stage saved.
    pub saved: usize,
    /// Why the stage was undone, when it was.
    pub undone: Option<String>,
}

impl std::fmt::Display for Report {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let names: Vec<String> = self
            .consts
            .iter()
            .map(|(name, reads)| format!("{name} x{reads}"))
            .collect();
        write!(
            f,
            "folded {} ifs, shortened {} conditions and cut {} dead tails (constants read: {}), \
             saving {} characters",
            self.ifs,
            self.conditions,
            self.cut,
            if names.is_empty() {
                "none".to_string()
            } else {
                names.join(", ")
            },
            self.saved
        )?;
        if let Some(why) = &self.undone {
            write!(f, " (undone: {why})")?;
        }
        Ok(())
    }
}

/// `source` with the conditions that constants decide folded, checked by
/// compiling it. It fails only when `source` cannot be lexed; a result that
/// does not compile gives `source` back with the reason in the report.
pub fn fold(source: &str, rustc: &Rustc) -> Result<(String, Report), String> {
    let (text, report) = reduce(source, true)?;
    if text == source {
        return Ok((text, report));
    }
    let Err(why) = prune::check(&text, rustc) else {
        return Ok((text, report));
    };
    let first = |why: &str| {
        why.lines()
            .find(|l| l.starts_with("error"))
            .unwrap_or("")
            .to_string()
    };
    // Cutting the code after a `return` is the riskier part.
    if report.cut > 0 {
        let (text, report) = reduce(source, false)?;
        if prune::check(&text, rustc).is_ok() {
            return Ok((text, report));
        }
    }
    let report = Report {
        undone: Some(format!("the folded code does not compile: {}", first(&why))),
        skipped: report.skipped,
        ..Report::default()
    };
    Ok((source.to_string(), report))
}

/// [`fold`] without the compile check; `cut` says whether the code after a
/// `return` goes.
pub fn reduce(source: &str, cut: bool) -> Result<(String, Report), String> {
    let mut report = Report::default();
    let mut text = source.to_string();
    for round in 0..32 {
        let (next, found) = round_of(&text, cut)?;
        if round == 0 {
            report.skipped = found.skipped.clone();
        }
        if next == text {
            break;
        }
        report.ifs += found.ifs;
        report.conditions += found.conditions;
        report.cut += found.cut;
        for (name, reads) in found.consts {
            *report.consts.entry(name).or_default() += reads;
        }
        text = next;
    }
    report.saved = crate::cg_size(source).saturating_sub(crate::cg_size(&text));
    Ok((text, report))
}

/// An edit: `source[start..end]` becomes `with`.
struct Edit {
    start: usize,
    end: usize,
    with: String,
}

/// One pass over `source`: the text and what was found.
fn round_of(source: &str, cut: bool) -> Result<(String, Report), String> {
    let toks = tokens(source)?;
    let table = Table::new(&toks);
    let mut eval = Eval {
        toks: &toks,
        defs: &table.defs,
        by_name: &table.by_name,
        allowed: Some(&table.safe),
        module: 0,
        memo: HashMap::new(),
        touched: Vec::new(),
    };
    let mut report = Report {
        skipped: table.skipped.clone(),
        ..Report::default()
    };
    if table.safe.is_empty() {
        return Ok((source.to_string(), report));
    }
    let macros = macro_bodies(&toks);
    let mut simp = Simplifier {
        toks: &toks,
        source,
        eval: &mut eval,
        changed: false,
        used: Vec::new(),
    };
    let mut edits: Vec<Edit> = Vec::new();
    let mut covered = 0;
    for i in 0..toks.len() {
        if toks[i].kind != Kind::Ident
            || toks[i].text != "if"
            || toks[i].start < covered
            || macros.iter().any(|&(a, b)| a < i && i < b)
        {
            continue;
        }
        let Some(open) = body_open(&toks, i) else {
            continue;
        };
        if toks[i + 1].text == "let" {
            continue;
        }
        let Some(end) = if_end(&toks, i) else {
            continue;
        };
        simp.changed = false;
        simp.used.clear();
        simp.eval.module = table.module_of[i];
        let Some(result) = simp.condition(i + 1, open) else {
            continue;
        };
        let prev = i.checked_sub(1).map(|p| toks[p].text.as_str());
        let statement = matches!(prev, Some(";" | "{" | "}"));
        let close = matching(&toks, open).expect("body_open found the close");
        match result {
            Simp::Text(new) => {
                if !simp.changed {
                    continue;
                }
                edits.push(Edit {
                    start: toks[i + 1].start,
                    end: toks[open - 1].end,
                    with: new,
                });
                covered = toks[open].start;
                report.conditions += 1;
            }
            Simp::Const(true) => {
                let mut stop = toks[end - 1].end;
                if cut && statement && diverges(&toks, open, close) {
                    if let Some(block_end) = enclosing_close(&toks, end) {
                        stop = toks[block_end].start;
                        report.cut += 1;
                    }
                }
                edits.push(Edit {
                    start: toks[i].start,
                    end: stop,
                    with: source[toks[open].start..toks[close].end].to_string(),
                });
                covered = stop;
                report.ifs += 1;
            }
            Simp::Const(false) => {
                let (start, with) = if toks.get(close + 1).is_some_and(|t| t.text == "else") {
                    (
                        toks[i].start,
                        source[toks[close + 2].start..toks[end - 1].end].to_string(),
                    )
                } else if prev == Some("else") {
                    (toks[i - 1].start, String::new())
                } else if statement {
                    (toks[i].start, String::new())
                } else {
                    (toks[i].start, "{}".to_string())
                };
                edits.push(Edit {
                    start,
                    end: toks[end - 1].end,
                    with,
                });
                covered = toks[end - 1].end;
                report.ifs += 1;
            }
        }
        for name in simp.used.drain(..) {
            *report.consts.entry(name).or_default() += 1;
        }
    }
    edits.sort_by_key(|e| e.start);
    let mut out = String::with_capacity(source.len());
    let mut at = 0;
    for edit in &edits {
        out.push_str(&source[at..edit.start]);
        out.push_str(&edit.with);
        at = edit.end;
    }
    out.push_str(&source[at..]);
    Ok((out, report))
}

/// The token ranges of the bodies of `macro_rules!`, where `$` names stand
/// for code.
fn macro_bodies(toks: &[Token]) -> Vec<(usize, usize)> {
    let mut bodies = Vec::new();
    for i in 0..toks.len().saturating_sub(3) {
        if toks[i].text == "macro_rules" && toks[i + 1].text == "!" {
            if let Some(close) = matching(toks, i + 3) {
                bodies.push((i + 3, close));
            }
        }
    }
    bodies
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
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// The index of the `{` that opens the body of the `if` at `at`: the first
/// one outside brackets.
fn body_open(toks: &[Token], at: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (i, t) in toks.iter().enumerate().skip(at + 1) {
        if t.kind != Kind::Punct {
            continue;
        }
        match t.text.as_str() {
            "(" | "[" => depth += 1,
            ")" | "]" => depth = depth.checked_sub(1)?,
            "{" if depth == 0 => {
                return (i > at + 1 && matching(toks, i).is_some()).then_some(i);
            }
            ";" | "}" if depth == 0 => return None,
            _ => {}
        }
    }
    None
}

/// The index after the last token of the `if` chain that starts at `at`.
fn if_end(toks: &[Token], at: usize) -> Option<usize> {
    let open = body_open(toks, at)?;
    let close = matching(toks, open)?;
    if toks.get(close + 1).is_some_and(|t| t.text == "else") {
        match toks.get(close + 2)?.text.as_str() {
            "if" => if_end(toks, close + 2),
            "{" => matching(toks, close + 2).map(|c| c + 1),
            _ => None,
        }
    } else {
        Some(close + 1)
    }
}

/// Whether the block `{ .. }` at `open..=close` ends with a `return`
/// statement.
fn diverges(toks: &[Token], open: usize, close: usize) -> bool {
    let mut depth = 0usize;
    let mut last_return = None;
    let mut after_semicolons = 0;
    for i in open + 1..close {
        match toks[i].text.as_str() {
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" => depth = depth.saturating_sub(1),
            "return" if depth == 0 && toks[i].kind == Kind::Ident => {
                let before = toks[i - 1].text.as_str();
                if i == open + 1 || matches!(before, ";" | "}") {
                    last_return = Some(i);
                    after_semicolons = 0;
                }
            }
            ";" if depth == 0 => after_semicolons += 1,
            _ => {}
        }
    }
    // Only the final `;` may follow the `return`'s value.
    last_return.is_some() && after_semicolons == 1 && toks[close - 1].text == ";"
}

/// The index of the `}` that closes the block that contains token `from`.
fn enclosing_close(toks: &[Token], from: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (i, t) in toks.iter().enumerate().skip(from) {
        if t.kind != Kind::Punct {
            continue;
        }
        match t.text.as_str() {
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" => {
                if depth == 0 {
                    return (t.text == "}").then_some(i);
                }
                depth -= 1;
            }
            _ => {}
        }
    }
    None
}

/// The condition of an `if`, simplified.
enum Simp {
    Const(bool),
    Text(String),
}

/// The words after which a name is a definition or a binding, or something
/// else than a use of a constant.
const BEFORE: [&str; 15] = [
    "let", "mut", "ref", "fn", "struct", "enum", "union", "mod", "type", "trait", "const",
    "static", "as", ".", "$",
];

/// The tokens after which a name is something else than a use of a constant.
const AFTER: [&str; 7] = [":", "::", "=", "@", "(", "!", "|"];

/// A constant: the module that defines it (see [`Table::module_of`]) and its
/// name.
type Key = (usize, String);

/// The constants of a bundle that the stage can read.
struct Table {
    /// The module-level constants whose value is known, with their type and
    /// their value.
    defs: HashMap<Key, Def>,
    /// The modules that define each name.
    by_name: HashMap<String, Vec<usize>>,
    /// The constants that nothing else in the bundle can be mistaken for.
    safe: HashSet<Key>,
    /// For each token, the module it is in.
    module_of: Vec<usize>,
    skipped: Vec<(String, String)>,
}

struct Def {
    /// Token range of the type.
    ty: (usize, usize),
    /// Token range of the value.
    expr: (usize, usize),
    /// The token of the name.
    at: usize,
}

impl Table {
    fn new(toks: &[Token]) -> Table {
        let text = |i: usize| toks.get(i).map_or("", |t| t.text.as_str());
        // The module of each token, and the constants at module level: every
        // block around them is a `mod`.
        let mut stack: Vec<Option<&str>> = Vec::new();
        let mut modules: HashMap<Vec<&str>, usize> = HashMap::new();
        let mut module_of = Vec::with_capacity(toks.len());
        let mut defs: HashMap<Key, Def> = HashMap::new();
        for i in 0..toks.len() {
            match text(i) {
                "{" if toks[i].kind == Kind::Punct => {
                    let named = i >= 2 && text(i - 2) == "mod" && toks[i - 1].kind == Kind::Ident;
                    stack.push(named.then(|| text(i - 1)));
                }
                "}" if toks[i].kind == Kind::Punct => {
                    stack.pop();
                }
                _ => {}
            }
            let path: Vec<&str> = stack.iter().flatten().copied().collect();
            let next = modules.len();
            let module = *modules.entry(path).or_insert(next);
            module_of.push(module);
            if text(i) == "const"
                && toks[i].kind == Kind::Ident
                && toks.get(i + 1).is_some_and(|t| t.kind == Kind::Ident)
                && text(i + 2) == ":"
                && !matches!(text(i.wrapping_sub(1)), "<" | ",")
                && stack.iter().all(Option::is_some)
            {
                if let Some(def) = definition(toks, i) {
                    defs.insert((module, toks[i + 1].text.clone()), def);
                }
            }
        }
        let mut by_name: HashMap<String, Vec<usize>> = HashMap::new();
        let mut keys: Vec<&Key> = defs.keys().collect();
        keys.sort();
        for (module, name) in keys {
            by_name.entry(name.clone()).or_default().push(*module);
        }
        // Where each name appears, and which places are definitions.
        let mut places: HashMap<&str, Vec<usize>> = HashMap::new();
        for (i, t) in toks.iter().enumerate() {
            if t.kind == Kind::Ident && by_name.contains_key(&t.text) {
                places.entry(t.text.as_str()).or_default().push(i);
            }
        }
        let def_tokens: HashSet<usize> = defs.values().map(|d| d.at).collect();
        // The constants that are known, whatever the scope.
        let mut probe = Eval {
            toks,
            defs: &defs,
            by_name: &by_name,
            allowed: None,
            module: 0,
            memo: HashMap::new(),
            touched: Vec::new(),
        };
        let mut known: Vec<Key> = defs.keys().cloned().collect();
        known.sort();
        known.retain(|key| probe.constant(key).is_some());
        let mut safe = HashSet::new();
        let mut skipped = Vec::new();
        for key in known {
            let bad = places[key.1.as_str()].iter().find_map(|&k| {
                if def_tokens.contains(&k) {
                    return None;
                }
                let (before, after) = (text(k.wrapping_sub(1)), text(k + 1));
                let generic = before == "<" && matches!(after, ">" | "," | ":");
                let first = BEFORE.contains(&before) || AFTER.contains(&after) || generic;
                if first {
                    return Some(format!(
                        "it also appears on line {} after `{before}` and before `{after}`",
                        toks[k].line
                    ));
                }
                if by_name[&key.1].len() > 1 && in_use(toks, k) {
                    return Some(format!(
                        "on line {} a `use` names it, and more than one module defines it",
                        toks[k].line
                    ));
                }
                binds(toks, k).then(|| {
                    format!(
                        "on line {} it may be a name bound by a pattern",
                        toks[k].line
                    )
                })
            });
            match bad {
                Some(why) => skipped.push((key.1, why)),
                None => {
                    safe.insert(key);
                }
            }
        }
        skipped.sort();
        skipped.dedup();
        // A constant that depends on one that is not safe is not either:
        // the second evaluation, with the safe names only, drops it.
        let mut checked = Eval {
            toks,
            defs: &defs,
            by_name: &by_name,
            allowed: Some(&safe),
            module: 0,
            memo: HashMap::new(),
            touched: Vec::new(),
        };
        let keep: HashSet<Key> = safe
            .iter()
            .filter(|key| checked.constant(key).is_some())
            .cloned()
            .collect();
        Table {
            defs,
            by_name,
            safe: keep,
            module_of,
            skipped,
        }
    }
}

/// Whether the name at token `k` is part of a `use` declaration. Such a
/// `use` may sit in a function body, where it brings another module's
/// constant of the same name into scope: the stage only knows the imports
/// at module level, so a name defined in several modules and imported
/// anywhere is left alone.
fn in_use(toks: &[Token], k: usize) -> bool {
    for t in toks[..k].iter().rev() {
        match (t.kind, t.text.as_str()) {
            (Kind::Punct, ";" | "}") => return false,
            (Kind::Punct, "{") => continue,
            (Kind::Ident, "use") => return true,
            _ => {}
        }
    }
    false
}

/// Whether the name at token `k` may be bound by a pattern (`let`, `for` or
/// a `match` arm), which Rust reads as the constant only when it is in
/// scope, and the stage does not know scopes.
fn binds(toks: &[Token], k: usize) -> bool {
    // Backwards to the start of the statement: a `let` or `for` before any `=`.
    for t in toks[..k].iter().rev() {
        match (t.kind, t.text.as_str()) {
            (Kind::Punct, ";" | "{" | "}" | "=") => break,
            (Kind::Ident, "let" | "for") => return true,
            _ => {}
        }
    }
    // Forwards: a `=>` that this name is in front of.
    let enclosed = {
        let mut open = 0isize;
        let mut inside = false;
        for t in toks[..k].iter().rev() {
            match (t.kind, t.text.as_str()) {
                (Kind::Punct, ")" | "]" | "}") => open += 1,
                (Kind::Punct, "(" | "[") if open == 0 => {
                    inside = true;
                    break;
                }
                (Kind::Punct, "{") if open == 0 => break,
                (Kind::Punct, "(" | "[" | "{") => open -= 1,
                _ => {}
            }
        }
        inside
    };
    let mut depth = 0isize;
    for t in &toks[k + 1..] {
        if t.kind != Kind::Punct {
            continue;
        }
        match t.text.as_str() {
            "=>" => return true,
            "(" | "[" => depth += 1,
            ")" | "]" => depth -= 1,
            "," if depth < 0 || (depth == 0 && !enclosed) => return false,
            ";" | "{" | "}" | "=" => return false,
            _ => {}
        }
    }
    false
}

/// The type and the value of the constant whose `const` is token `at`.
fn definition(toks: &[Token], at: usize) -> Option<Def> {
    let mut depth = 0usize;
    let mut eq = None;
    for (i, t) in toks.iter().enumerate().skip(at + 3) {
        match t.text.as_str() {
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" => depth = depth.checked_sub(1)?,
            "=" if depth == 0 && eq.is_none() && t.kind == Kind::Punct => eq = Some(i),
            ";" if depth == 0 => {
                let eq = eq?;
                return Some(Def {
                    ty: (at + 3, eq),
                    expr: (eq + 1, i),
                    at: at + 1,
                });
            }
            _ => {}
        }
    }
    None
}

/// A value that a constant can have.
#[derive(Clone, Debug, PartialEq)]
enum Value {
    Bool(bool),
    Int(i128),
    None,
    Some(Box<Value>),
}

const INT_TYPES: [&str; 12] = [
    "u8", "u16", "u32", "u64", "usize", "i8", "i16", "i32", "i64", "isize", "u128", "i128",
];

/// Evaluates expressions made of constants.
struct Eval<'a> {
    toks: &'a [Token],
    defs: &'a HashMap<Key, Def>,
    by_name: &'a HashMap<String, Vec<usize>>,
    /// The constants that may be read (all when `None`).
    allowed: Option<&'a HashSet<Key>>,
    /// The module of the code being read.
    module: usize,
    memo: HashMap<Key, Option<Value>>,
    /// The names read by the last evaluation, directly.
    touched: Vec<String>,
}

impl Eval<'_> {
    fn text(&self, i: usize, end: usize) -> &str {
        if i < end {
            self.toks.get(i).map_or("", |t| t.text.as_str())
        } else {
            ""
        }
    }

    /// The value of the constant `key`, checked against its type.
    fn constant(&mut self, key: &Key) -> Option<Value> {
        if let Some(known) = self.memo.get(key) {
            return known.clone();
        }
        // A cycle is an error of the program; it is not known here.
        self.memo.insert(key.clone(), None);
        let defs = self.defs;
        let def = defs.get(key)?;
        let saved = std::mem::take(&mut self.touched);
        let before = std::mem::replace(&mut self.module, key.0);
        let value = self.range(def.expr.0, def.expr.1);
        self.module = before;
        self.touched = saved;
        let ty: Vec<&str> = self.toks[def.ty.0..def.ty.1]
            .iter()
            .map(|t| t.text.as_str())
            .collect();
        let value = value.filter(|v| fits(&ty, v));
        self.memo.insert(key.clone(), value.clone());
        value
    }

    /// The value of the tokens `a..b`, which must be all one expression.
    fn range(&mut self, a: usize, b: usize) -> Option<Value> {
        let mut at = a;
        let value = self.or(&mut at, b)?;
        (at == b).then_some(value)
    }

    fn or(&mut self, at: &mut usize, end: usize) -> Option<Value> {
        let mut value = self.and(at, end)?;
        while self.text(*at, end) == "||" {
            *at += 1;
            let right = self.and(at, end)?;
            value = Value::Bool(boolean(&value)? || boolean(&right)?);
        }
        Some(value)
    }

    fn and(&mut self, at: &mut usize, end: usize) -> Option<Value> {
        let mut value = self.compare(at, end)?;
        while self.text(*at, end) == "&&" {
            *at += 1;
            let right = self.compare(at, end)?;
            value = Value::Bool(boolean(&value)? && boolean(&right)?);
        }
        Some(value)
    }

    fn compare(&mut self, at: &mut usize, end: usize) -> Option<Value> {
        let left = self.sum(at, end)?;
        let op = self.text(*at, end).to_string();
        if !matches!(op.as_str(), "==" | "!=" | "<" | "<=" | ">" | ">=") {
            return Some(left);
        }
        *at += 1;
        let right = self.sum(at, end)?;
        let order = match (&left, &right) {
            (Value::Int(a), Value::Int(b)) => a.cmp(b),
            (Value::Bool(a), Value::Bool(b)) if matches!(op.as_str(), "==" | "!=") => a.cmp(b),
            _ => return None,
        };
        use std::cmp::Ordering::*;
        Some(Value::Bool(match op.as_str() {
            "==" => order == Equal,
            "!=" => order != Equal,
            "<" => order == Less,
            "<=" => order != Greater,
            ">" => order == Greater,
            _ => order != Less,
        }))
    }

    fn sum(&mut self, at: &mut usize, end: usize) -> Option<Value> {
        let mut value = self.product(at, end)?;
        loop {
            let op = self.text(*at, end).to_string();
            if op != "+" && op != "-" {
                return Some(value);
            }
            *at += 1;
            let right = self.product(at, end)?;
            let (Value::Int(a), Value::Int(b)) = (&value, &right) else {
                return None;
            };
            value = Value::Int(if op == "+" {
                a.checked_add(*b)?
            } else {
                a.checked_sub(*b)?
            });
        }
    }

    fn product(&mut self, at: &mut usize, end: usize) -> Option<Value> {
        let mut value = self.unary(at, end)?;
        while self.text(*at, end) == "*" {
            *at += 1;
            let right = self.unary(at, end)?;
            let (Value::Int(a), Value::Int(b)) = (&value, &right) else {
                return None;
            };
            value = Value::Int(a.checked_mul(*b)?);
        }
        Some(value)
    }

    fn unary(&mut self, at: &mut usize, end: usize) -> Option<Value> {
        match self.text(*at, end) {
            "!" => {
                *at += 1;
                match self.unary(at, end)? {
                    Value::Bool(b) => Some(Value::Bool(!b)),
                    _ => None,
                }
            }
            "-" => {
                *at += 1;
                match self.unary(at, end)? {
                    Value::Int(n) => Some(Value::Int(n.checked_neg()?)),
                    _ => None,
                }
            }
            _ => self.postfix(at, end),
        }
    }

    fn postfix(&mut self, at: &mut usize, end: usize) -> Option<Value> {
        let mut value = self.primary(at, end)?;
        while self.text(*at, end) == "." {
            let method = self.text(*at + 1, end).to_string();
            if !matches!(method.as_str(), "is_some" | "is_none")
                || self.text(*at + 2, end) != "("
                || self.text(*at + 3, end) != ")"
            {
                return None;
            }
            *at += 4;
            let some = match value {
                Value::Some(_) => true,
                Value::None => false,
                _ => return None,
            };
            value = Value::Bool(some == (method == "is_some"));
        }
        Some(value)
    }

    fn primary(&mut self, at: &mut usize, end: usize) -> Option<Value> {
        let toks = self.toks;
        if *at >= end {
            return None;
        }
        let token = &toks[*at];
        match (token.kind, token.text.as_str()) {
            (Kind::Punct, "(") => {
                *at += 1;
                let value = self.or(at, end)?;
                (self.text(*at, end) == ")").then_some(())?;
                *at += 1;
                Some(value)
            }
            (Kind::Number, text) => {
                *at += 1;
                integer(text).map(Value::Int)
            }
            (Kind::Ident, "true") => {
                *at += 1;
                Some(Value::Bool(true))
            }
            (Kind::Ident, "false") => {
                *at += 1;
                Some(Value::Bool(false))
            }
            (Kind::Ident, "None") if self.text(*at + 1, end) != "::" => {
                *at += 1;
                Some(Value::None)
            }
            (Kind::Ident, "Some") if self.text(*at + 1, end) == "(" => {
                *at += 2;
                let value = self.or(at, end)?;
                (self.text(*at, end) == ")").then_some(())?;
                *at += 1;
                Some(Value::Some(Box::new(value)))
            }
            (Kind::Ident, _) => {
                let mut segments = vec![token.text.as_str()];
                *at += 1;
                while self.text(*at, end) == "::"
                    && toks.get(*at + 1).is_some_and(|t| t.kind == Kind::Ident)
                    && *at + 1 < end
                {
                    segments.push(toks[*at + 1].text.as_str());
                    *at += 2;
                }
                if matches!(self.text(*at, end), "(" | "!") {
                    return None;
                }
                if let [ty, limit] = segments[..] {
                    if INT_TYPES.contains(&ty) {
                        return int_limit(ty, limit);
                    }
                }
                let name = *segments.last()?;
                if segments[0] == "Self" || segments[0] == "self" && segments.len() == 1 {
                    return None;
                }
                // A plain name is the constant of its own module, whatever
                // else is called so; any other form needs a name that one
                // module defines.
                let modules = self.by_name.get(name)?;
                let module = if segments.len() == 1 && modules.contains(&self.module) {
                    self.module
                } else if modules.len() == 1 {
                    modules[0]
                } else {
                    return None;
                };
                let key = (module, name.to_string());
                if self.allowed.is_some_and(|set| !set.contains(&key)) {
                    return None;
                }
                let value = self.constant(&key)?;
                self.touched.push(name.to_string());
                Some(value)
            }
            _ => None,
        }
    }
}

fn boolean(value: &Value) -> Option<bool> {
    match value {
        Value::Bool(b) => Some(*b),
        _ => None,
    }
}

/// An integer literal, without float forms.
fn integer(text: &str) -> Option<i128> {
    let text: String = text.chars().filter(|&c| c != '_').collect();
    let (digits, radix) = match text.get(..2) {
        Some("0x") => (&text[2..], 16),
        Some("0o") => (&text[2..], 8),
        Some("0b") => (&text[2..], 2),
        _ => (&text[..], 10),
    };
    let mut digits = digits;
    for suffix in INT_TYPES {
        if let Some(rest) = digits.strip_suffix(suffix) {
            // `0x1u8`: the suffix is not hexadecimal digits.
            digits = rest;
            break;
        }
    }
    i128::from_str_radix(digits, radix).ok()
}

/// `u8::MAX` and the like, for the types up to 64 bits.
fn int_limit(ty: &str, limit: &str) -> Option<Value> {
    let bits: u32 = match ty {
        "u8" | "i8" => 8,
        "u16" | "i16" => 16,
        "u32" | "i32" => 32,
        "u64" | "i64" | "usize" | "isize" => 64,
        _ => return None,
    };
    let signed = ty.starts_with('i');
    match limit {
        "BITS" => Some(Value::Int(bits.into())),
        "MAX" if signed => Some(Value::Int((1i128 << (bits - 1)) - 1)),
        "MAX" => Some(Value::Int((1i128 << bits) - 1)),
        "MIN" if signed => Some(Value::Int(-(1i128 << (bits - 1)))),
        "MIN" => Some(Value::Int(0)),
        _ => None,
    }
}

/// Whether `value` has the shape of the type `ty`.
fn fits(ty: &[&str], value: &Value) -> bool {
    match value {
        Value::Bool(_) => ty == ["bool"],
        Value::Int(_) => ty.len() == 1 && INT_TYPES.contains(&ty[0]),
        Value::None => ty.first() == Some(&"Option"),
        Value::Some(inner) => {
            ty.first() == Some(&"Option") && ty.get(1) == Some(&"<") && {
                let inner_ty = &ty[2..ty.len().saturating_sub(1)];
                fits(inner_ty, inner)
            }
        }
    }
}

/// Simplifies conditions.
struct Simplifier<'a, 'b> {
    toks: &'a [Token],
    source: &'a str,
    eval: &'b mut Eval<'a>,
    /// Whether something was dropped since the last reset.
    changed: bool,
    /// The constants read by the operands that became values.
    used: Vec<String>,
}

/// Words that stop a condition from being split on its `&&` and `||`.
const STOPPERS: [&str; 10] = [
    "return", "break", "continue", "move", "let", "if", "else", "match", "loop", "while",
];

impl Simplifier<'_, '_> {
    /// The text of the tokens `a..b`.
    fn raw(&self, a: usize, b: usize) -> String {
        self.source[self.toks[a].start..self.toks[b - 1].end].to_string()
    }

    /// The condition in tokens `a..b`, or `None` when it cannot be read.
    fn condition(&mut self, a: usize, b: usize) -> Option<Simp> {
        let groups = self.split(a, b, "||")?;
        let mut out: Vec<String> = Vec::new();
        for (n, &(ga, gb)) in groups.iter().enumerate() {
            let more = n + 1 < groups.len();
            match self.group(ga, gb)? {
                Simp::Const(true) => {
                    if out.is_empty() {
                        // Nothing before it ran: `true || ..`.
                        return Some(Simp::Const(true));
                    }
                    out.push("true".to_string());
                    self.changed |= more;
                    break;
                }
                Simp::Const(false) => self.changed = true,
                Simp::Text(text) => out.push(text),
            }
        }
        if out.is_empty() {
            return Some(Simp::Const(false));
        }
        Some(Simp::Text(out.join(" || ")))
    }

    /// An `&&` chain.
    fn group(&mut self, a: usize, b: usize) -> Option<Simp> {
        let operands = self.split(a, b, "&&")?;
        let mut out: Vec<String> = Vec::new();
        for (n, &(oa, ob)) in operands.iter().enumerate() {
            let more = n + 1 < operands.len();
            match self.operand(oa, ob)? {
                Simp::Const(true) => self.changed = true,
                Simp::Const(false) => {
                    if out.is_empty() {
                        return Some(Simp::Const(false));
                    }
                    out.push("false".to_string());
                    self.changed |= more;
                    break;
                }
                Simp::Text(text) => out.push(text),
            }
        }
        if out.is_empty() {
            return Some(Simp::Const(true));
        }
        Some(Simp::Text(out.join(" && ")))
    }

    /// One operand of an `&&` chain.
    fn operand(&mut self, a: usize, b: usize) -> Option<Simp> {
        if let Some(Value::Bool(value)) = self.eval.range(a, b) {
            self.used.append(&mut self.eval.touched);
            return Some(Simp::Const(value));
        }
        self.eval.touched.clear();
        let negated = self.toks[a].text == "!";
        let open = a + usize::from(negated);
        if open < b && self.toks[open].text == "(" && matching(self.toks, open) == Some(b - 1) {
            let before = std::mem::replace(&mut self.changed, false);
            let inner = self.condition(open + 1, b - 1);
            let inner_changed = std::mem::replace(&mut self.changed, before);
            match inner {
                Some(Simp::Const(value)) => {
                    self.changed = true;
                    return Some(Simp::Const(value != negated));
                }
                Some(Simp::Text(text)) if inner_changed => {
                    self.changed = true;
                    let bang = if negated { "!" } else { "" };
                    return Some(Simp::Text(format!("{bang}({text})")));
                }
                _ => {}
            }
        }
        Some(Simp::Text(self.raw(a, b)))
    }

    /// The parts of the tokens `a..b` around the binary operator `op` outside
    /// brackets; one part when there is none. `None` when the range holds
    /// something that makes the split unsafe, or an empty part.
    fn split(&self, a: usize, b: usize, op: &str) -> Option<Vec<(usize, usize)>> {
        let mut parts = Vec::new();
        let mut depth = 0usize;
        let mut from = a;
        for i in a..b {
            let t = &self.toks[i];
            match (t.kind, t.text.as_str()) {
                (Kind::Punct, "(" | "[" | "{") => depth += 1,
                (Kind::Punct, ")" | "]" | "}") => depth = depth.checked_sub(1)?,
                (Kind::Punct, "|" | ".." | "..=" | "=" | "=>" | ";") if depth == 0 => return None,
                (Kind::Ident, word) if depth == 0 && STOPPERS.contains(&word) => return None,
                (Kind::Punct, text) if depth == 0 && text == op && i > a => {
                    if operand_end(&self.toks[i - 1]) {
                        parts.push((from, i));
                        from = i + 1;
                    }
                }
                _ => {}
            }
        }
        parts.push((from, b));
        parts.iter().all(|&(x, y)| x < y).then_some(parts)
    }
}

/// Whether a token can end an operand, so that `&&` and `||` after it are
/// binary.
fn operand_end(token: &Token) -> bool {
    match token.kind {
        Kind::Ident => !matches!(
            token.text.as_str(),
            "return"
                | "break"
                | "continue"
                | "in"
                | "if"
                | "else"
                | "match"
                | "while"
                | "let"
                | "mut"
                | "move"
                | "ref"
        ),
        Kind::Number | Kind::Str | Kind::Char => true,
        Kind::Punct => matches!(token.text.as_str(), ")" | "]" | "}" | "?"),
        Kind::Lifetime => false,
    }
}

#[cfg(test)]
mod tests;
