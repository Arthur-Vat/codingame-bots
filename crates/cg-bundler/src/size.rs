//! Says where the characters of a minified bundle go (`--size-report`), so
//! that an experiment sees what its code costs before the bundle nears
//! CodinGame's limit of [`SIZE_LIMIT`] characters (ADR 0037).
//!
//! **Attribution.** After the minifier's stages the items are at the root
//! with new names, so the report reads the origin from the code *before*
//! flattening (the pruned code, which still has its `mod` blocks and its
//! source names) and pairs it with the final text by position: the
//! flattener, the renamer and the minifier never add, drop (but for `use`
//! declarations and `mod` wrappers), merge or reorder items, so the n-th
//! item of the final text is the n-th item of the pruned code, walking
//! modules in place. Both texts are cut into items by one reader
//! ([`walk`]) that sees the top-level items of each module: `fn`, `impl`,
//! `struct`, `enum`, `union`, `trait`, `type`, `const`, `static` and macro
//! items, with their attributes. The pairing is checked: the two lists must
//! have the same length and the same kinds in the same order, or the report
//! fails with the first difference, and the bundle is not affected. The one
//! stage that adds items is the renamer, with the `type U=usize;` aliases it
//! declares: they are found by their text (the renamer's report lists them
//! and how many it declared, which must be the number found) and shown
//! apart. When
//! the flattener left the modules in place (`flattened: not flattened`),
//! the final text has them too, and the same walk pairs the items.
//!
//! **Sizes.** The final text is cut at the first token of each element
//! (an item, a `use` declaration, an inner attribute, a `mod name {` or a
//! closing `}`); each piece, up to the next one, is counted in UTF-16 units
//! like the limit. Every character of the bundle is in exactly one piece,
//! or in the header comment, so the totals add up to [`cg_size`] of the
//! bundle. Items are labelled with their module (`crate_name::module`, the
//! bot's own items under the bot's crate name) and their source name; what
//! is not an item is shown apart as a remainder.
//!
//! The report is made from the stages' output after the bundle is final, so
//! the bundle is the same with and without it.

use std::collections::BTreeMap;
use std::fmt::Write;

use crate::flatten::{Shape, NONE};
use crate::minify::{tokens, Kind, Token};
use crate::{cg_size, SIZE_LIMIT};

/// What is not an item, in the report.
pub const HEADER: &str = "header comment";
pub const USES: &str = "`use` declarations";
pub const ATTRIBUTES: &str = "inner attributes";
pub const WRAPPERS: &str = "`mod` wrappers";
pub const ALIASES: &str = "type aliases of the renamer";

/// A top-level item and what it costs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The module it came from: the crate, then the modules, `::` between.
    pub module: String,
    /// `fn`, `impl`, `struct`, ...
    pub kind: String,
    /// Its source name; for an `impl`, its header.
    pub name: String,
    /// Its size in the minified text, UTF-16 units.
    pub size: usize,
}

/// Where the characters of a bundle go.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub package: String,
    /// The size of the whole bundle, UTF-16 units.
    pub total: usize,
    pub items: Vec<Entry>,
    /// What is not an item: the header and the root's `use` declarations,
    /// attributes and module wrappers, with their sizes.
    pub other: Vec<(&'static str, usize)>,
}

impl Report {
    /// The size of each module, largest first (ties by name), with its
    /// number of items.
    pub fn modules(&self) -> Vec<(String, usize, usize)> {
        let mut by: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
        for entry in &self.items {
            let slot = by.entry(&entry.module).or_default();
            slot.0 += entry.size;
            slot.1 += 1;
        }
        let mut modules: Vec<_> = by
            .into_iter()
            .map(|(name, (size, count))| (name.to_string(), size, count))
            .collect();
        modules.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        modules
    }

    /// The Markdown report.
    pub fn markdown(&self) -> String {
        let left = SIZE_LIMIT as i64 - self.total as i64;
        let share = |n: usize| format!("{:.1}%", 100.0 * n as f64 / self.total.max(1) as f64);
        let mut out = format!("# Size report: `{}`\n\n", self.package);
        let _ = writeln!(
            out,
            "Sizes are UTF-16 units of the minified bundle, as CodinGame counts them (ADR 0037).\n"
        );
        let _ = writeln!(out, "- Total: {}", self.total);
        let _ = writeln!(out, "- Limit: {SIZE_LIMIT}");
        if left >= 0 {
            let _ = writeln!(out, "- Left: {left}");
        } else {
            let _ = writeln!(out, "- Left: {left} (over the limit)");
        }
        out.push_str(
            "\n## Per module\n\n| Module | Characters | Share | Items |\n|---|---:|---:|---:|\n",
        );
        for (module, size, count) in self.modules() {
            let _ = writeln!(out, "| `{module}` | {size} | {} | {count} |", share(size));
        }
        for (what, size) in &self.other {
            if *size > 0 {
                let _ = writeln!(out, "| (remainder: {what}) | {size} | {} | |", share(*size));
            }
        }
        let _ = writeln!(out, "| **Total** | **{}** | 100.0% | |", self.total);
        out.push_str(
            "\n## Per item\n\n| Module | Item | Characters | Share |\n|---|---|---:|---:|\n",
        );
        let mut items: Vec<&Entry> = self.items.iter().collect();
        items.sort_by(|a, b| b.size.cmp(&a.size));
        for entry in items {
            let name = format!("{} {}", entry.kind, entry.name).replace('|', "\\|");
            let _ = writeln!(
                out,
                "| `{}` | `{name}` | {} | {} |",
                entry.module,
                entry.size,
                share(entry.size)
            );
        }
        out
    }
}

/// An element at the top level of a module, cut from the tokens.
struct Element {
    path: Vec<String>,
    /// `Some` for an item; the other elements are the remainder.
    kind: Option<String>,
    /// The remainder's name.
    other: &'static str,
    name: String,
    /// Its first token, attributes included.
    first: usize,
}

/// The elements of `tokens` in order, modules entered in place.
fn walk(tokens: &[Token]) -> Result<Vec<Element>, String> {
    let shape = Shape::of(tokens)?;
    let mut out = Vec::new();
    walk_level(
        tokens,
        &shape,
        0,
        tokens.len(),
        NONE,
        &mut Vec::new(),
        &mut out,
    )?;
    Ok(out)
}

fn walk_level(
    tokens: &[Token],
    shape: &Shape,
    lo: usize,
    hi: usize,
    level: usize,
    path: &mut Vec<String>,
    out: &mut Vec<Element>,
) -> Result<(), String> {
    let text = |i: usize| tokens.get(i).map_or("", |t| t.text.as_str());
    let other = |path: &[String], what, first| Element {
        path: path.to_vec(),
        kind: None,
        other: what,
        name: String::new(),
        first,
    };
    let mut i = lo;
    while i < hi {
        let first = i;
        // Attributes: an inner one is an element of its own.
        let mut inner = false;
        while i < hi && text(i) == "#" && shape.attribute[i] {
            let open = if text(i + 1) == "!" { i + 2 } else { i + 1 };
            inner = open == i + 2;
            i = shape.pair[open] + 1;
            if inner {
                break;
            }
        }
        if inner {
            out.push(other(path, ATTRIBUTES, first));
            continue;
        }
        // Qualifiers.
        loop {
            match text(i) {
                "pub" => {
                    i += 1;
                    if text(i) == "(" {
                        i = shape.pair[i] + 1;
                    }
                }
                "unsafe" | "async" | "default" => i += 1,
                "const" if matches!(text(i + 1), "fn" | "unsafe" | "async") => i += 1,
                "extern" if tokens.get(i + 1).is_some_and(|t| t.kind == Kind::Str) => i += 2,
                _ => break,
            }
        }
        let line = tokens.get(i).map_or(0, |t| t.line);
        let keyword = text(i).to_string();
        // The end of the item: its `;`, or for most also its closing `}`
        // at this level.
        let end_at = |brace_ends: bool| -> Result<usize, String> {
            (i..hi)
                .find(|&j| {
                    shape.parent[j] == level
                        && (text(j) == ";" || (brace_ends && text(j) == "}"))
                        && tokens[j].kind == Kind::Punct
                })
                .ok_or_else(|| format!("line {line}: the item `{keyword}` does not end"))
        };
        match keyword.as_str() {
            "mod" => {
                let open = i + 2;
                if text(open) != "{" {
                    return Err(format!("line {line}: a `mod` without a body"));
                }
                let close = shape.pair[open];
                out.push(other(path, WRAPPERS, first));
                path.push(text(i + 1).to_string());
                walk_level(tokens, shape, open + 1, close, open, path, out)?;
                path.pop();
                out.push(other(path, WRAPPERS, close));
                i = close + 1;
            }
            "use" => {
                out.push(other(path, USES, first));
                i = end_at(false)? + 1;
            }
            "fn" | "struct" | "enum" | "union" | "trait" | "type" | "const" | "static" | "impl" => {
                let end = end_at(!matches!(keyword.as_str(), "type" | "const" | "static"))?;
                let name = if keyword == "impl" {
                    let stop = (i..end).find(|&j| text(j) == "{").unwrap_or(end);
                    header(&tokens[i + 1..stop])
                } else if text(i + 1) == "mut" {
                    text(i + 2).to_string()
                } else {
                    text(i + 1).to_string()
                };
                out.push(Element {
                    path: path.clone(),
                    kind: Some(keyword),
                    other: "",
                    name,
                    first,
                });
                i = end + 1;
            }
            _ if tokens.get(i).is_some_and(|t| t.kind == Kind::Ident) && text(i + 1) == "!" => {
                let end = end_at(true)?;
                let name = if keyword == "macro_rules" {
                    text(i + 2).to_string()
                } else {
                    keyword.clone()
                };
                out.push(Element {
                    path: path.clone(),
                    kind: Some("macro".to_string()),
                    other: "",
                    name,
                    first,
                });
                i = end + 1;
            }
            _ => {
                return Err(format!(
                    "line {line}: an item that the size report cannot read: `{keyword}`"
                ))
            }
        }
    }
    Ok(())
}

/// The tokens of an `impl` header as text.
fn header(tokens: &[Token]) -> String {
    let mut out = String::new();
    for (i, token) in tokens.iter().enumerate() {
        let word = |t: &Token| matches!(t.kind, Kind::Ident | Kind::Number | Kind::Lifetime);
        if i > 0 && word(&tokens[i - 1]) && word(token) {
            out.push(' ');
        }
        out.push_str(&token.text);
    }
    out
}

/// Where the characters of `bundle` (the minifier's output with its header
/// line) go, from `before`, the code before flattening. `bot` is the bot's
/// crate name and `libraries` those of the workspace crates it uses.
pub fn report(
    package: &str,
    bot: &str,
    libraries: &[String],
    aliases: &[(String, String, usize)],
    before: &str,
    bundle: &str,
) -> Result<Report, String> {
    let (header, body) = match bundle.split_once('\n') {
        Some((line, body)) if line.starts_with("//") => (&bundle[..=line.len()], body),
        _ => ("", bundle),
    };
    let old = walk(&tokens(before)?)?;
    let new_tokens = tokens(body)?;
    let mut new = walk(&new_tokens)?;

    // The aliases that the renamer declared, by their text.
    let declarations: usize = aliases.iter().map(|(_, _, n)| n).sum();
    let mut found = 0;
    for element in new.iter_mut().filter(|e| e.kind.as_deref() == Some("type")) {
        let words: Vec<&str> = new_tokens[element.first..]
            .iter()
            .map(|t| t.text.as_str())
            .take_while(|&text| text != ";")
            .collect();
        let declared = aliases.iter().any(|(ty, alias, _)| {
            let plain = words == ["type", alias, "=", ty];
            // `type V<T>=Vec<T>;` lexes with `>=` as one token.
            let generic = words.len() == 9
                && words[..3] == ["type", alias, "<"]
                && words[4..7] == [">=", ty, "<"]
                && words[7] == words[3]
                && words[8] == ">";
            plain || generic
        });
        if declared {
            element.kind = None;
            element.other = ALIASES;
            found += 1;
        }
    }
    if found != declarations {
        return Err(format!(
            "the renamer declared {declarations} type aliases and {found} were found"
        ));
    }

    let pairing = |elements: &[Element]| -> Vec<usize> {
        (0..elements.len())
            .filter(|&n| elements[n].kind.is_some())
            .collect()
    };
    let (old_items, new_items) = (pairing(&old), pairing(&new));
    if old_items.len() != new_items.len() {
        return Err(format!(
            "the items before flattening ({}) and in the bundle ({}) do not pair up",
            old_items.len(),
            new_items.len()
        ));
    }
    for (n, (&a, &b)) in old_items.iter().zip(&new_items).enumerate() {
        if old[a].kind != new[b].kind {
            return Err(format!(
                "item {n}: `{} {}` before flattening is a `{}` in the bundle",
                old[a].kind.as_deref().unwrap_or(""),
                old[a].name,
                new[b].kind.as_deref().unwrap_or("")
            ));
        }
    }

    // The text of each element runs to the first token of the next.
    let size = |n: usize| -> usize {
        let from = new_tokens[new[n].first].start;
        let to = new
            .get(n + 1)
            .map_or(body.len(), |e| new_tokens[e.first].start);
        cg_size(&body[from..to])
    };
    let mut origin: BTreeMap<usize, &Element> = BTreeMap::new();
    for (&a, &b) in old_items.iter().zip(&new_items) {
        origin.insert(b, &old[a]);
    }
    let mut items = Vec::new();
    let mut other: Vec<(&'static str, usize)> = vec![
        (HEADER, cg_size(header)),
        (USES, 0),
        (ATTRIBUTES, 0),
        (WRAPPERS, 0),
        (ALIASES, 0),
    ];
    for (n, element) in new.iter().enumerate() {
        match origin.get(&n) {
            Some(from) => {
                let mut module = from.path.clone();
                if module
                    .first()
                    .is_none_or(|first| !libraries.contains(first))
                {
                    module.insert(0, bot.to_string());
                }
                items.push(Entry {
                    module: module.join("::"),
                    kind: from.kind.clone().unwrap_or_default(),
                    name: from.name.clone(),
                    size: size(n),
                });
            }
            None => {
                let slot = other.iter_mut().find(|(what, _)| *what == element.other);
                if let Some(slot) = slot {
                    slot.1 += size(n);
                }
            }
        }
    }
    // Whatever precedes the first element is not in any piece.
    let before_first = new.first().map_or(cg_size(body), |e| {
        cg_size(&body[..new_tokens[e.first].start])
    });
    other[0].1 += before_first;
    Ok(Report {
        package: package.to_string(),
        total: cg_size(bundle),
        items,
        other,
    })
}

#[cfg(test)]
mod tests;
