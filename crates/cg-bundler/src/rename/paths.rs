//! The std paths that may get an alias (see the documentation of
//! [`super`]): the paths written in full, `std::cmp::Ordering::Less`, that
//! the bundle repeats.

use std::collections::BTreeMap;

use super::Case;
use crate::cg_size;
use crate::minify::{Kind, Token};

/// A prefix of std paths that gets one alias, `use std::cmp::Ordering as
/// A;`, and the places where the alias replaces it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathAlias {
    /// The prefix, `std::cmp::Ordering`.
    pub path: String,
    /// The case of its last name, which the alias keeps.
    pub case: Case,
    /// The indices of the tokens of each place, the prefix's names and
    /// `::`s.
    pub places: Vec<Vec<usize>>,
}

/// The CamelCase names at the end of a std path that may get an alias: the
/// structs, enums and variants that are no trait. `use std::ops::Add as F;`
/// would bring the trait `Add` into scope, as `use std::ops::Add;` does, and
/// its methods would then win method calls that reach another trait's (the
/// bundle's own `add`), so a path that may end at a trait keeps its text.
/// The kinds in `std-names.txt` cannot tell a trait from a struct, so a
/// CamelCase name that is not listed here is not aliased.
pub const ALIASABLE: &[&str] = &[
    "Arc",
    "BTreeMap",
    "BTreeSet",
    "BinaryHeap",
    "BuildHasherDefault",
    "Cell",
    "DefaultHasher",
    "Duration",
    "Equal",
    "Greater",
    "HashMap",
    "HashSet",
    "Instant",
    "Less",
    "Lines",
    "Mutex",
    "OnceCell",
    "OnceLock",
    "Ordering",
    "Rc",
    "RefCell",
    "Reverse",
    "VecDeque",
    "Wrapping",
];

/// Whether a path that ends with `name` may get an alias: a lower-case name
/// is a function or a module, an upper-case one a constant, and neither
/// brings a trait into scope.
fn may_alias(name: &str) -> bool {
    match Case::of(name) {
        Case::Camel => ALIASABLE.contains(&name),
        _ => true,
    }
}

/// The declaration of the alias `alias` of `path`.
pub fn path_declaration(alias: &str, path: &str) -> String {
    format!("use {path} as {alias};")
}

/// Whether `uses` uses of `path` save room with the alias `alias`.
pub fn path_pays(uses: usize, path: &str, alias: &str) -> bool {
    let saved = uses * cg_size(path).saturating_sub(cg_size(alias));
    saved > cg_size(&path_declaration(alias, path))
}

/// The prefixes whose alias would save room if its name had one character,
/// chosen so that no place has two: where a path and one of its prefixes
/// would both pay, the better one. `blocked` marks the tokens that keep
/// their text (as in [`super::forms::blocked`]) and `owner` gives the
/// module of each token, since the aliases are declared at the root.
pub fn paths(tokens: &[Token], blocked: &[bool], owner: &[usize]) -> Vec<PathAlias> {
    let text = |at: usize| tokens.get(at).map(|t| t.text.as_str());
    let ident = |at: usize| tokens.get(at).is_some_and(|t| t.kind == Kind::Ident);
    // Each place of a path written in full: the indices of its tokens.
    let mut written: Vec<Vec<usize>> = Vec::new();
    for at in 0..tokens.len() {
        if !ident(at)
            || !matches!(text(at), Some("std" | "core" | "alloc"))
            || blocked[at]
            || owner[at] != 0
            || text(at + 1) != Some("::")
            || (at > 0 && matches!(text(at - 1), Some("::" | ".")))
        {
            continue;
        }
        let mut place = vec![at];
        let mut last = at;
        while text(last + 1) == Some("::") && ident(last + 2) {
            place.extend([last + 1, last + 2]);
            last += 2;
        }
        // A macro (`std::println!`) keeps its path.
        if place.len() < 3 || text(last + 1) == Some("!") {
            continue;
        }
        written.push(place);
    }

    // The tries of the prefixes: a prefix's places, by the number of names.
    let names = |place: &[usize], n: usize| -> String {
        (0..n)
            .map(|i| tokens[place[2 * i]].text.as_str())
            .collect::<Vec<_>>()
            .join("::")
    };
    let mut nodes: BTreeMap<String, Vec<(usize, usize)>> = BTreeMap::new();
    for (index, place) in written.iter().enumerate() {
        let count = place.len().div_ceil(2);
        for n in 2..=count {
            nodes.entry(names(place, n)).or_default().push((index, n));
        }
    }
    // The best choice for the places under a prefix: itself, or the best of
    // each longer prefix (a node's children), deepest first.
    let gain = |path: &str, uses: usize| -> i64 {
        let saved = uses as i64 * (cg_size(path) as i64 - 1);
        saved - cg_size(&path_declaration("A", path)) as i64
    };
    let mut best: BTreeMap<String, (i64, bool)> = BTreeMap::new();
    let mut order: Vec<&String> = nodes.keys().collect();
    order.sort_by_key(|path| std::cmp::Reverse(path.len()));
    for path in order {
        let uses = nodes[path].len();
        let last = path.rsplit("::").next().unwrap_or(path);
        let own = if may_alias(last) {
            gain(path, uses)
        } else {
            i64::MIN / 4
        };
        // The children: the prefixes one name longer that start with it.
        let children: i64 = nodes
            .keys()
            .filter(|other| {
                other.len() > path.len()
                    && other.starts_with(path.as_str())
                    && other[path.len()..].starts_with("::")
                    && !other[path.len() + 2..].contains("::")
            })
            .map(|other| best[other].0)
            .sum();
        best.insert(path.clone(), (own.max(children), own > children && own > 0));
    }

    // Walk from the shortest prefixes: a chosen one takes its places.
    let mut taken = vec![false; written.len()];
    let mut chosen: Vec<PathAlias> = Vec::new();
    for (path, (_, choose)) in &best {
        if !choose {
            continue;
        }
        let mut places = Vec::new();
        for &(index, n) in &nodes[path] {
            if !taken[index] {
                places.push(written[index][..2 * n - 1].to_vec());
            }
        }
        // A shorter prefix chosen first took the places of this one.
        if places.len() != nodes[path].len() {
            continue;
        }
        for &(index, _) in &nodes[path] {
            taken[index] = true;
        }
        let last = path.rsplit("::").next().unwrap_or(path);
        chosen.push(PathAlias {
            path: path.clone(),
            case: Case::of(last),
            places,
        });
    }
    chosen
}
