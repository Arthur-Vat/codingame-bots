//! The member names that the bundle owns: names that std also defines as
//! members, but that the bundle defines for its own types, so that every
//! place where they are read as members may be renamed with them (see the
//! documentation of [`super`]).

use std::collections::BTreeSet;

use super::forms::angle_end;
use super::kept::Fields;
use super::{group_end, STD_TRAIT_ITEMS};
use crate::minify::{Kind, Token};

/// The types and traits that the bundle defines.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Own {
    /// The names of its structs, enums and unions.
    pub types: BTreeSet<String>,
    /// The names of its traits.
    pub traits: BTreeSet<String>,
}

impl Own {
    pub fn of(tokens: &[Token]) -> Own {
        let mut own = Own::default();
        for (at, token) in tokens.iter().enumerate() {
            let Some(name) = tokens.get(at + 1).filter(|t| t.kind == Kind::Ident) else {
                continue;
            };
            if token.kind != Kind::Ident {
                continue;
            }
            match token.text.as_str() {
                "struct" | "enum" | "union" => own.types.insert(name.text.clone()),
                "trait" => own.traits.insert(name.text.clone()),
                _ => false,
            };
        }
        own
    }

    /// Whether a path that starts with `name` and `::` names an item of the
    /// bundle's own types and traits: `Self` too, in an impl for one of
    /// them (an impl for a std type has no member that renaming could
    /// reach, since it defines none of the owned names).
    pub fn leads(&self, name: &str) -> bool {
        name == "Self" || self.types.contains(name) || self.traits.contains(name)
    }
}

/// One `impl` or `trait` block, with where its members are.
struct Block {
    /// The index of its `{`.
    open: usize,
    /// Whether its members may be renamed: an inherent impl of a type of
    /// the bundle, an impl for such a type of a trait of the bundle, or a
    /// trait of the bundle (see [`owned`] for the traits that are
    /// implemented for other types).
    own: bool,
    /// The bundle's trait that it defines or implements.
    tr: Option<String>,
}

/// The names that std defines as members and the bundle defines, only in
/// ways that renaming may follow:
///
/// - as a field of one of its structs, a variant of one of its enums, or a
///   `fn`, `const` or `type` in an inherent impl of one of its types or in
///   an impl for one of its types of a trait of its own;
/// - not in an impl of a std trait, in an impl of a trait of the bundle for
///   another type (a std type, a generic parameter), in a trait of the
///   bundle that is implemented for another type, or in an impl of a type
///   that the bundle does not define;
/// - and not among [`STD_TRAIT_ITEMS`], the methods of std's traits, which
///   may apply to a type of the bundle that has a method of that name.
pub fn owned(tokens: &[Token], fields: &Fields<'_>, own: &Own) -> BTreeSet<String> {
    let text = |at: usize| tokens.get(at).map(|t| t.text.as_str());
    let ident = |at: usize| tokens.get(at).is_some_and(|t| t.kind == Kind::Ident);
    let mut blocks: Vec<Block> = Vec::new();
    // The bundle's traits that are implemented for another type.
    let mut bad_traits: BTreeSet<String> = BTreeSet::new();

    for at in 0..tokens.len() {
        if !ident(at) || !matches!(text(at), Some("impl" | "trait")) {
            continue;
        }
        if at > 0 && matches!(text(at - 1), Some("::" | ".")) {
            continue;
        }
        let Some(open) = header_end(tokens, at) else {
            continue;
        };
        if text(at) == Some("trait") {
            let tr = tokens.get(at + 1).filter(|_| ident(at + 1));
            blocks.push(Block {
                open,
                own: true,
                tr: tr.map(|t| t.text.clone()),
            });
            continue;
        }
        // `impl<T> Trait for Target {`: where the generics, the `for` and
        // the target are.
        let mut start = at + 1;
        if text(start) == Some("<") {
            match angle_end(tokens, start) {
                Some(end) => start = end,
                None => continue,
            }
        }
        let mut depth = 0i32;
        let mut split = None;
        for i in start..open {
            match text(i) {
                Some("<") => depth += 1,
                Some("<<") => depth += 2,
                Some(">") => depth -= 1,
                Some(">>") => depth -= 2,
                Some("for") if depth == 0 && text(i + 1) != Some("<") => {
                    split = Some(i);
                    break;
                }
                Some("where") if depth == 0 => break,
                _ => {}
            }
        }
        let target = split.map_or(start, |i| i + 1);
        let target_own = first_ident(tokens, target, open)
            .is_some_and(|name| own.types.contains(name) && !is_std_root(name));
        let (own_block, tr) = match split {
            None => (target_own, None),
            Some(i) => match path_last(tokens, start, i) {
                Some((first, last)) if !is_std_root(first) && own.traits.contains(last) => {
                    if !target_own {
                        bad_traits.insert(last.to_string());
                    }
                    (target_own, Some(last.to_string()))
                }
                _ => (false, None),
            },
        };
        blocks.push(Block {
            open,
            own: own_block,
            tr,
        });
    }

    let mut evidence: BTreeSet<String> = BTreeSet::new();
    let mut bad: BTreeSet<String> = BTreeSet::new();
    for block in &blocks {
        let ok = block.own && block.tr.as_ref().is_none_or(|t| !bad_traits.contains(t));
        let end = group_end(tokens, block.open).unwrap_or(tokens.len());
        for i in block.open + 1..end.saturating_sub(1) {
            if fields.parent_of(i) != Some(block.open) || !ident(i) {
                continue;
            }
            let (def, name) = match text(i) {
                Some("fn" | "type") => (true, i + 1),
                Some("const")
                    if !matches!(text(i + 1), Some("fn" | "unsafe" | "async" | "extern")) =>
                {
                    (true, i + 1)
                }
                _ => (false, 0),
            };
            if !def || !ident(name) {
                continue;
            }
            let name = tokens[name].text.clone();
            if ok {
                evidence.insert(name);
            } else {
                bad.insert(name);
            }
        }
    }

    // Fields and variants.
    for at in 0..tokens.len() {
        if !ident(at) || !matches!(text(at), Some("struct" | "union" | "enum")) {
            continue;
        }
        let Some(open) = header_end(tokens, at) else {
            continue;
        };
        let end = group_end(tokens, open).unwrap_or(tokens.len());
        let is_enum = text(at) == Some("enum");
        let inside = tokens
            .iter()
            .enumerate()
            .take(end.saturating_sub(1))
            .skip(open + 1);
        for (i, token) in inside {
            if fields.parent_of(i) != Some(open) || token.kind != Kind::Ident {
                continue;
            }
            let variant = is_enum && matches!(text(i - 1), Some("{" | "," | "]"));
            if variant || (!is_enum && fields.is_field(i)) {
                evidence.insert(tokens[i].text.clone());
            }
        }
    }

    evidence
        .into_iter()
        .filter(|name| !bad.contains(name) && !STD_TRAIT_ITEMS.contains(&name.as_str()))
        .collect()
}

fn is_std_root(name: &str) -> bool {
    matches!(name, "std" | "core" | "alloc")
}

/// The index of the `{` that ends the header of the item that starts at
/// `at`, outside angle brackets and groups, or `None` if a `;` comes first
/// (a unit or tuple struct, a trait alias).
fn header_end(tokens: &[Token], at: usize) -> Option<usize> {
    let mut depth = 0i32;
    let mut i = at + 1;
    while let Some(token) = tokens.get(i) {
        match token.text.as_str() {
            "<" => depth += 1,
            "<<" => depth += 2,
            ">" => depth -= 1,
            ">>" => depth -= 2,
            "(" | "[" => {
                i = group_end(tokens, i)?;
                continue;
            }
            "{" if depth <= 0 => return Some(i),
            "{" => {
                i = group_end(tokens, i)?;
                continue;
            }
            ";" => return None,
            _ => {}
        }
        i += 1;
    }
    None
}

/// The first name in `tokens[from..to]`, past `&`, `mut`, `dyn`, `*`,
/// `const` and lifetimes.
fn first_ident(tokens: &[Token], from: usize, to: usize) -> Option<&str> {
    tokens[from..to.min(tokens.len())]
        .iter()
        .find(|t| {
            t.kind != Kind::Lifetime
                && !matches!(t.text.as_str(), "&" | "&&" | "*" | "mut" | "dyn" | "const")
        })
        .filter(|t| t.kind == Kind::Ident)
        .map(|t| t.text.as_str())
}

/// The first and the last name of the path that starts at `from` (`a::b::C`
/// gives `a` and `C`), within `to`.
fn path_last(tokens: &[Token], from: usize, to: usize) -> Option<(&str, &str)> {
    let mut at = from;
    if tokens.get(at)?.text == "::" {
        at += 1;
    }
    let first = tokens.get(at).filter(|t| t.kind == Kind::Ident)?;
    let mut last = first;
    while at + 2 < to && tokens[at + 1].text == "::" && tokens[at + 2].kind == Kind::Ident {
        at += 2;
        last = &tokens[at];
    }
    Some((first.text.as_str(), last.text.as_str()))
}
