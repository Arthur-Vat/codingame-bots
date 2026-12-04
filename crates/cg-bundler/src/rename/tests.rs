//! Tests of the renaming. Those of [`rename`] run rustc 1.90.0, as the
//! minifier does; the others need no compiler.

use std::collections::{BTreeMap, BTreeSet};

use super::{
    apply, assign, braced_words, calls, kept, rename, Analysis, Case, Report, StdNames, CJK_FIRST,
};
use crate::minify::tokens;
use crate::prune::Rustc;

fn rustc() -> Rustc {
    Rustc::find().expect("these tests need rustc 1.90.0: `rustup toolchain install 1.90.0`")
}

/// The names `source` keeps everywhere.
fn kept_in(source: &str) -> BTreeSet<String> {
    kept(&tokens(source).unwrap(), StdNames::get()).names
}

/// The new name of each name of `source`, with no compiler.
fn mapping(source: &str) -> BTreeMap<String, String> {
    let tokens = tokens(source).unwrap();
    let std = StdNames::get();
    let analysis = Analysis::of(&tokens, std);
    assign(&analysis, &analysis.units(), std).names
}

/// `source` renamed, with no compiler.
fn renamed(source: &str) -> String {
    let tokens = tokens(source).unwrap();
    let std = StdNames::get();
    let analysis = Analysis::of(&tokens, std);
    let edits = assign(&analysis, &analysis.units(), std);
    apply(source, &analysis, &edits).text
}

/// Asserts that `source` keeps each of `names`, everywhere or at the places
/// where std may be meant, and renames each of `renamed_names` everywhere.
fn assert_kept(source: &str, names: &[&str], renamed_names: &[&str]) {
    let tokens = tokens(source).unwrap();
    let all = kept(&tokens, StdNames::get());
    let mut somewhere = all.names.clone();
    somewhere.extend(all.positions.iter().map(|&at| tokens[at].text.clone()));
    for name in names {
        assert!(
            somewhere.contains(*name),
            "{name} should be kept in {source}"
        );
    }
    let kept = kept_in(source);
    for name in renamed_names {
        assert!(
            !kept.contains(*name),
            "{name} should be renamed in {source}"
        );
    }
}

#[test]
fn new_names_are_shortest_first_and_keep_the_case() {
    assert_eq!(Case::Lower.name(0), "a");
    assert_eq!(Case::Lower.name(25), "z");
    assert_eq!(Case::Lower.name(26), "aa");
    assert_eq!(Case::Lower.name(26 + 35), "a9");
    assert_eq!(Case::Lower.name(26 + 36), "ba");
    assert_eq!(Case::Lower.name(26 + 26 * 36), "aaa");
    assert_eq!(Case::Camel.name(0), "A");
    assert_eq!(Case::Camel.name(26), "Aa");
    assert_eq!(Case::Upper.name(26), "AA");
    assert_eq!(Case::Upper.name(26 + 26), "A0");

    assert_eq!(Case::of("score"), Case::Lower);
    assert_eq!(Case::of("legal_moves"), Case::Lower);
    assert_eq!(Case::of("Board"), Case::Camel);
    assert_eq!(Case::of("MAX_DEPTH"), Case::Upper);
    assert_eq!(Case::of("T"), Case::Upper);
}

#[test]
fn the_std_names_are_read_from_the_list() {
    let std = StdNames::get();
    assert!(std.member("len") && std.member("checked_add") && std.member("fmt"));
    assert!(std.member("MAX") && std.member("Item") && std.member("start"));
    assert!(std.has("HashMap") && !std.member("HashMap"));
    assert!(std.prelude("Vec") && std.prelude("Some") && std.prelude("drop"));
    assert!(std.prelude("size_of") && !std.prelude("HashMap"));
    // Private names of std are not members: no code outside std reaches them.
    assert!(!std.has("score") && !std.has("legal_moves"));

    // The list is sorted, without repeats.
    let names: Vec<&str> = super::STD_NAMES
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| line.split_once(' ').unwrap().1)
        .collect();
    let mut sorted = names.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(names, sorted);

    assert!(StdNames::parse("m len\nx bad\n").is_err());
    assert!(StdNames::parse("m len\nm len\n").is_err());
    assert!(StdNames::parse("mlen\n").is_err());
    assert!(StdNames::parse("# a comment\nim Item\n").is_ok());
}

#[test]
fn std_members_are_kept_where_std_may_be_meant() {
    let source = "struct Board { cells: Vec<u8> }
        impl Board {
            fn len(&self) -> usize { self.cells.len() }
            fn evaluate(&self) -> usize { self.len() }
        }
        impl std::fmt::Display for Board {
            fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, \"\") }
        }
        fn main() { let x = u32::MAX; let it: Box<dyn Iterator<Item = u8>> = Box::new(0..1); }";
    assert_kept(
        source,
        &[
            "len",
            "fmt",
            "MAX",
            "Item",
            "Formatter",
            "Display",
            "Result",
            "write",
            "main",
        ],
        &["Board", "cells", "evaluate", "it"],
    );
    // Each member place keeps its name.
    let (out, report) = rename(source, &rustc()).unwrap();
    assert_eq!(report.refused, 0, "{out}");
    for place in [
        "fn len(&self)",
        ".len() }",
        "fn fmt(&self",
        "::Formatter",
        "u32::MAX",
        "Item = u8",
    ] {
        assert!(out.contains(place), "{place} in {out}");
    }
    // The field is renamed, its `len` call is not; and `std::fmt` is
    // repeated, so it gets an alias.
    assert!(!out.contains("cells") && out.contains("self."), "{out}");
    assert_eq!(report.paths.len(), 1, "{report:?}");
    assert!(!out.contains("fmt::Formatter"), "{out}");
}

#[test]
fn a_method_in_an_impl_with_a_const_block_argument_stays_a_member() {
    // The `{ 2 }` ends the walk back from the braces before `impl`: `len`
    // must stay a member, or `g.len()` would reach `Vec::len` through
    // `Deref` instead (the reviewer's case: 99 before, 3 after).
    let source = "struct Grid<const N: usize>(Vec<u8>);
        impl<const N: usize> std::ops::Deref for Grid<N> {
            type Target = Vec<u8>;
            fn deref(&self) -> &Vec<u8> { &self.0 }
        }
        impl Grid<{ 2 }> { fn len(&self) -> usize { 99 } }
        fn main() { let g: Grid<2> = Grid(vec![1, 2, 3]); println!(\"{}\", g.len()); }";
    let (out, _) = rename(source, &rustc()).unwrap();
    assert!(out.contains("fn len(&self)"), "{out}");
    assert_eq!(output_of(&out, "const-after"), "99\n");
}

#[test]
fn std_paths_use_trees_and_the_prelude_are_kept() {
    let source = "use std::collections::HashMap;
        use std::io::{self, BufRead};
        use std::cmp::Ordering;
        fn pick(a: i32, b: i32) -> bool {
            let stdin = io::stdin();
            let map: HashMap<i32, i32> = HashMap::with_capacity(4);
            let lines = stdin.lock().lines();
            a.cmp(&b) == Ordering::Less && Option::<i32>::None.is_none()
        }";
    assert_kept(
        source,
        &[
            "std",
            "HashMap",
            "io",
            "BufRead",
            "stdin",
            "cmp",
            "Ordering",
            "Less",
            "lock",
            "lines",
            "with_capacity",
            "Option",
            "None",
            "is_none",
            "i32",
        ],
        &["pick", "map", "a", "b"],
    );
}

#[test]
fn a_kept_name_that_std_cannot_reach_does_not_keep_the_names_behind_it() {
    // `board` is kept by the format string (its count keeps the captured
    // name), but `board::Board` is the bundle's own path.
    let source = "mod board { pub struct Board; }
        fn show(board: u8) { let piece = board::Board; eprintln!(\"{board:>0$}\", 2); }";
    assert_kept(source, &["board", "eprintln"], &["Board", "show", "piece"]);
}

#[test]
fn attributes_formats_and_text_macros_keep_their_names() {
    let source = "#![allow(dead_code)]
        #[derive(Clone, Debug)]
        #[inline(always)]
        fn go(width: usize, score: i64, other: i64) -> String {
            let label = stringify!(alpha);
            format!(\"{score:>width$} {0} {{literal}}\", other)
        }";
    assert_kept(
        source,
        &[
            "allow",
            "dead_code",
            "derive",
            "Clone",
            "Debug",
            "inline",
            "always",
            "score",
            "width",
        ],
        &["go", "other", "label"],
    );
    assert!(kept_in(source).contains("alpha"));
    assert!(kept_in(source).contains("literal"));
    assert_eq!(braced_words("\"{a:>w$} {} {0:?} {{b}}\""), ["a", "w", "b"]);
}

#[test]
fn keywords_macros_and_special_names_are_kept() {
    let source = "macro_rules! twice { ($value:expr) => { $value * 2 } }
        fn main() {
            let _unused = 1;
            let r#type = twice!(3);
            let numbers = vec![r#type];
            println!(\"{}\", numbers.len());
        }";
    assert_kept(
        source,
        &[
            "macro_rules",
            "expr",
            "main",
            "_unused",
            "r#type",
            "vec",
            "println",
            "let",
            "fn",
        ],
        // The bundle's own macro and its variables get new names.
        &["twice", "value", "numbers"],
    );
}

#[test]
fn the_most_frequent_names_get_the_shortest_new_names() {
    let source = "fn rarely_used() {}
        fn often_used() { often_used(); often_used(); rarely_used(); }
        const MAX_DEPTH: usize = 3;
        struct BoardState;
        fn i() {}";
    let tokens = tokens(source).unwrap();
    let analysis = Analysis::of(&tokens, StdNames::get());
    assert_eq!(analysis.candidates[0], ("often_used".to_string(), 3));
    let mapping = mapping(source);
    assert_eq!(mapping["often_used"], "a");
    assert_eq!(mapping["rarely_used"], "b");
    // Upper-case names get upper-case letters (some, like `A`, are std
    // names).
    let (depth, board) = (&mapping["MAX_DEPTH"], &mapping["BoardState"]);
    assert!(
        depth.len() == 1 && depth.chars().all(|c| c.is_ascii_uppercase()),
        "{depth}"
    );
    assert!(
        board.len() == 1 && board.chars().all(|c| c.is_ascii_uppercase()),
        "{board}"
    );
    assert_ne!(depth, board);
    // A name is renamed only to a shorter one.
    assert!(!mapping.contains_key("i"));
}

#[test]
fn new_names_are_not_used_in_the_bundle_or_by_std() {
    // `a` and `b` are taken by the bundle; `c` and `e` are std names.
    let source = "fn a() {} fn b() {} fn long_name() { long_name(); }";
    let std = StdNames::get();
    let mapping = mapping(source);
    let new = &mapping["long_name"];
    assert!(new != "a" && new != "b" && !std.has(new), "{new}");
    assert_eq!(new.len(), 1);
}

#[test]
fn only_names_change_not_literals_or_comments() {
    let source = "// long_name in a comment\nfn long_name() -> &'static str { \"long_name\" }\n";
    let out = renamed(source);
    assert!(
        out.starts_with("// long_name in a comment\nfn a() -> &'static str"),
        "{out}"
    );
    assert!(out.contains("\"long_name\""), "{out}");
}

#[test]
fn a_renamed_program_compiles_and_is_shorter() {
    let source = "struct GameState { player_score: i64, opponent_score: i64 }
        impl GameState {
            fn difference(&self) -> i64 { self.player_score - self.opponent_score }
        }
        fn main() {
            let state = GameState { player_score: 3, opponent_score: 1 };
            println!(\"{}\", state.difference());
        }";
    let (out, report) = rename(source, &rustc()).unwrap();
    assert!(out.len() < source.len(), "{out}");
    assert_eq!(report.refused, 0);
    assert_eq!(report.compiles, 1);
    assert!(report.renamed >= 4, "{report:?}");
    crate::prune::check(&out, &rustc()).unwrap();
}

#[test]
fn a_renaming_that_does_not_compile_is_undone() {
    // `start` and `end` are fields of std's `Range`, here only in a struct
    // literal, where the rules do not see std: rustc rejects their renaming.
    let source = "struct Span { start: usize, width: usize }
        fn main() {
            let range = std::ops::Range { start: 1, end: 4 };
            let Span { start, width } = Span { start: 2, width: range.len() };
            println!(\"{}\", start + width);
        }";
    let (out, report) = rename(source, &rustc()).unwrap();
    assert!(out.contains("Range { start: 1, end: 4 }"), "{out}");
    assert!(report.refused >= 1, "{report:?}");
    assert!(report.renamed >= 2, "{report:?}");
    crate::prune::check(&out, &rustc()).unwrap();
}

#[test]
fn nothing_to_rename_leaves_the_text() {
    let source = "fn main() { let x = 1; println!(\"{x}\"); }\n";
    let (out, report) = rename(source, &rustc()).unwrap();
    assert_eq!(out, source);
    assert_eq!(report, Report::default());
}

#[test]
fn names_a_std_glob_import_may_bring_are_kept() {
    // Renamed, the variants would become bindings that match anything.
    let source = "use std::cmp::Ordering::*;
        fn compare_numbers(a: i32, b: i32) -> i32 {
            match a.cmp(&b) { Less => -1, Equal => 0, Greater => 1 }
        }
        fn main() { println!(\"{}\", compare_numbers(2, 1)); }";
    assert_kept(source, &["Less", "Equal", "Greater"], &["compare_numbers"]);
    let (out, _) = rename(source, &rustc()).unwrap();
    assert!(
        out.contains("Less => -1, Equal => 0, Greater => 1"),
        "{out}"
    );

    // Through a name that leads into std, and in a use tree.
    let source = "use std::cmp;
        use cmp::Ordering::*;
        use std::{io::*, num::FpCategory};
        fn main() { let _ = (Less, stdin(), FpCategory::Nan); }";
    assert_kept(source, &["Less", "stdin", "Nan"], &[]);
    // A glob of the bundle's own enum keeps nothing.
    let source = "mod shapes { pub enum Shape { Round, Square } }
        use shapes::Shape::*;
        fn main() { let _ = (Round, Square); }";
    assert_kept(source, &[], &["Round", "Square", "Shape", "shapes"]);
}

#[test]
fn names_that_a_macro_of_the_bundle_turns_into_text_are_kept() {
    let source = "macro_rules! show { ($n:ident) => { println!(\"{}\", stringify!($n)) } }
        macro_rules! again { ($n:ident) => { show!($n) } }
        fn main() { let player_score = 1; show!(player_score); again!(opponent_score); }";
    assert_kept(
        source,
        &["player_score", "opponent_score"],
        &["show", "again"],
    );
}

#[test]
fn std_enum_variants_are_listed() {
    let std = StdNames::get();
    for name in ["Less", "Equal", "Greater", "Nan", "V4", "Relaxed"] {
        assert!(std.has(name), "{name}");
    }
}

#[test]
fn after_the_letters_come_cjk_ideographs_for_every_case() {
    // Forty long names of each case: the letters run out.
    let mut source = String::new();
    for i in 0..40 {
        source.push_str(&format!(
            "fn long_function_{i}() {{}} struct LongStruct{i}; const LONG_CONST_{i}: u8 = 0;\n"
        ));
    }
    let mapping = mapping(&source);
    assert_eq!(mapping.len(), 120);
    // One UTF-16 unit each, all different.
    let news: BTreeSet<&String> = mapping.values().collect();
    assert_eq!(news.len(), 120);
    assert!(news.iter().all(|new| crate::cg_size(new) == 1), "{news:?}");
    let first = char::from_u32(CJK_FIRST).unwrap().to_string();
    assert!(news.contains(&first), "{news:?}");
    // Upper-case and CamelCase names share the capital letters that std
    // does not use.
    let capitals = news
        .iter()
        .filter(|new| new.chars().all(|c| c.is_ascii_uppercase()))
        .count();
    assert!((10..=26).contains(&capitals), "{capitals}");
}

#[test]
fn cjk_names_compile_without_warnings() {
    let mut source = String::from("fn main() { let mut total = 0u64;\n");
    for i in 0..30 {
        source.push_str(&format!("let value_{i} = {i}u64; total += value_{i};\n"));
    }
    source.push_str("println!(\"{total}\"); }\n");
    let (out, report) = rename(&source, &rustc()).unwrap();
    assert_eq!(report.refused, 0, "{out}");
    assert!(out.contains('\u{4E00}'), "{out}");
    crate::prune::check(&out, &rustc()).unwrap();
}

#[test]
fn the_middle_of_a_std_path_is_kept_only_there() {
    let source = "use std::cell::RefCell;
        use std::collections::{HashMap, BTreeMap};
        fn main() {
            let cell = RefCell::new(1);
            let collections: HashMap<u8, BTreeMap<u8, u8>> = HashMap::new();
            let max = std::cmp::max(*cell.borrow(), 2);
            println!(\"{} {}\", collections.len(), max);
        }";
    let tokens = tokens(source).unwrap();
    let kept = kept(&tokens, StdNames::get());
    assert!(!kept.names.contains("cell") && !kept.names.contains("collections"));
    let positions: Vec<&str> = kept
        .positions
        .iter()
        .map(|&at| tokens[at].text.as_str())
        .collect();
    // `new` and `len` keep their names as members; a local `len` would be
    // renamed.
    // `max` ends a std path that no `use` imports, so it keeps its name at
    // that place only.
    assert_eq!(
        positions,
        ["cell", "collections", "new", "new", "max", "len"]
    );
    let (out, report) = rename(source, &rustc()).unwrap();
    assert_eq!(report.refused, 0);
    assert!(out.contains("use std::cell::RefCell;"), "{out}");
    assert!(
        out.contains("use std::collections::{HashMap, BTreeMap};"),
        "{out}"
    );
    assert!(
        !out.contains("let cell") && !out.contains("let collections"),
        "{out}"
    );
    crate::prune::check(&out, &rustc()).unwrap();

    // A use tree that imports its segment with `self` keeps it everywhere.
    assert_kept("use std::io::{self, Read};", &["io", "Read"], &[]);
}

#[test]
fn only_a_paths_first_name_leads_into_std() {
    // `crate::board::Ordering` is the bundle's own path: its `LESSER` is
    // renamed, though `Ordering` leads into std where it comes first.
    let source = "use std::cmp::Ordering;
        mod board { pub mod Ordering { pub const LESSER: i32 = 1; } }
        fn main() { let _ = (Ordering::Less, crate::board::Ordering::LESSER); }";
    assert_kept(source, &["Ordering", "Less"], &["LESSER", "board"]);
}

#[test]
fn self_gets_a_short_name_in_methods_that_use_it_often() {
    let source = "struct Counter { hits: u64, misses: u64 }
        impl Counter {
            fn total(&self) -> u64 { self.hits + self.misses + self.hits * self.misses }
            fn bump(&mut self) { self.hits += 1; self.misses += 1; self.hits += self.misses; }
            fn into_total(mut self) -> u64 { self.hits += 1; self.misses += 1; self.hits += 1; self.misses += 1; self.hits + self.misses }
            fn once(&self) -> u64 { self.hits }
            fn nested(&self) -> u64 { fn inner() -> u64 { 1 } self.hits + self.hits + self.hits + self.hits + inner() }
            fn path(&self) -> u64 { self::helper() + self.hits + self.hits + self.hits + self.hits }
        }
        fn helper() -> u64 { 2 }
        fn main() {
            let mut counter = Counter { hits: 1, misses: 2 };
            counter.bump();
            println!(\"{} {} {} {}\", counter.total(), counter.once(), counter.nested(), counter.path());
            println!(\"{}\", counter.into_total());
        }";
    let (out, report) = rename(source, &rustc()).unwrap();
    assert_eq!(report.refused, 0, "{out}");
    let name = report.self_name.clone().expect("a name for self");
    assert_eq!(report.methods, 4, "{out}");
    assert!(out.contains(&format!("{{ let {name}=self;")), "{out}");
    assert!(out.contains(&format!("{{ let mut {name}=self;")), "{out}");
    // Too few uses, or a nested `fn`, keep `self`; so does a `self::` path.
    assert!(out.contains("{ self."), "{out}");
    assert!(out.contains("self::"), "{out}");
    crate::prune::check(&out, &rustc()).unwrap();
}

#[test]
fn types_get_aliases_where_they_save_room() {
    let source = "#[derive(Clone, Debug)]
        struct Grid { cells: Vec<usize>, rows: Vec<usize>, width: usize, height: usize }
        mod small { pub fn one(x: usize) -> usize { x } }
        fn area(grid: &Grid) -> usize { grid.width as usize * grid.height as usize + usize::MAX % 7 }
        fn biggest(values: &[usize]) -> Option<usize> { values.iter().copied().max() }
        fn main() {
            let grid = Grid { cells: Vec::new(), rows: Vec::<usize>::with_capacity(2), width: 3, height: 1_000 };
            let start = std::time::Instant::now();
            println!(\"{} {:?} {} {} {}\", area(&grid), biggest(&[1, 2]), small::one(2), grid.cells.len() + grid.rows.len(), start.elapsed().as_nanos() > 0);
        }";
    let (out, report) = rename(source, &rustc()).unwrap();
    assert_eq!(report.refused, 0, "{out}");
    let usize_alias = report
        .aliases
        .iter()
        .find(|(ty, _, _)| ty == "usize")
        .unwrap_or_else(|| panic!("{report:?}"));
    // Declared at the root only: `small` uses `usize` too rarely.
    assert_eq!(usize_alias.2, 1);
    assert!(
        out.contains(&format!("type {}=usize;", usize_alias.1)),
        "{out}"
    );
    assert!(out.contains("(x: usize) -> usize { x }"), "{out}");
    // Paths and attributes keep their names; numbers lose their separators.
    assert!(out.contains("std::time::Instant::now()"), "{out}");
    assert!(out.contains("#[derive(Clone, Debug)]"), "{out}");
    assert!(out.contains("1000") && !out.contains("1_000"), "{out}");
    crate::prune::check(&out, &rustc()).unwrap();
}

#[test]
fn an_alias_that_does_not_compile_is_undone() {
    // `Instant` is imported in `main` only: the root's alias cannot see it.
    let source = "fn main() {
            use std::time::Instant;
            let (a, b, c, d) = (Instant::now(), Instant::now(), Instant::now(), Instant::now());
            println!(\"{:?}\", (d - a) + (c - b));
        }";
    let (out, report) = rename(source, &rustc()).unwrap();
    assert!(report.refused >= 1, "{report:?}");
    assert!(report.aliases.is_empty(), "{report:?}");
    assert!(!out.contains("type "), "{out}");
    crate::prune::check(&out, &rustc()).unwrap();
}

#[test]
fn self_read_by_a_format_string_keeps_its_name() {
    // Renamed, `self.x += 1` would change a copy that the string does not
    // read: the program would print the old value without an error.
    let source = "#[derive(Clone, Copy, Debug)]
        struct Pos { x: i32, y: i32 }
        impl Pos {
            fn shifted(mut self) -> String { self.x += 1; self.y += 1; self.x += 3; self.y += 5; self.x *= 2; self.y *= 2; self.x -= 1; self.y -= 1; format!(\"{self:?}\") }
        }
        fn main() { println!(\"{}\", Pos { x: 1, y: 2 }.shifted()); }";
    let (out, report) = rename(source, &rustc()).unwrap();
    assert_eq!(report.methods, 0, "{out}");
    assert!(!out.contains("=self;"), "{out}");
    crate::prune::check(&out, &rustc()).unwrap();
}

#[test]
fn the_arguments_of_the_bundles_macros_keep_types_and_self() {
    // A rule of the macro matches the word itself: `width!(C)` would take
    // the other rule without an error.
    let source = "macro_rules! width { (usize) => { 8 }; ($t:ty) => { 64 }; }
        macro_rules! who { (self) => { 1 }; ($e:expr) => { 2 }; }
        struct Unit;
        impl Unit {
            fn pick(&self) -> u32 { let _ = (self, self, self, self, self); who!(self) }
        }
        fn main() {
            let sizes: [usize; 4] = [width!(usize), 1usize, 2usize, 3usize];
            let more: (usize, usize, usize, usize) = (1, 2, 3, 4);
            println!(\"{:?} {:?} {}\", sizes, more, Unit.pick());
        }";
    let (out, report) = rename(source, &rustc()).unwrap();
    assert!(out.contains("!(usize)"), "{out}");
    assert!(out.contains("!(self)"), "{out}");
    assert_eq!(report.methods, 0, "{out}");
    crate::prune::check(&out, &rustc()).unwrap();
}

/// The names that the format strings of `source` capture and may make
/// arguments, call by call, with the slot of each.
fn captures_in(source: &str) -> Vec<Vec<(String, usize)>> {
    calls(&tokens(source).unwrap())
        .into_iter()
        .map(|call| {
            call.captures
                .into_iter()
                .map(|c| (c.name, c.slot))
                .collect()
        })
        .collect()
}

/// What `source`, a program, prints, compiled with the session's rustc.
fn output_of(source: &str, name: &str) -> String {
    let dir = std::env::temp_dir().join(format!("cg-rename-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("main.rs");
    std::fs::write(&file, source).unwrap();
    let binary = dir.join("main");
    let compiled = std::process::Command::new("rustc")
        .args(["--edition", "2021", "-o"])
        .arg(&binary)
        .arg(&file)
        .output()
        .unwrap();
    assert!(
        compiled.status.success(),
        "{}\n{source}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let run = std::process::Command::new(&binary).output().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(run.status.success());
    String::from_utf8(run.stdout).unwrap()
}

#[test]
fn the_captures_of_std_format_strings_are_found() {
    let pairs = |list: &[(&str, usize)]| -> Vec<(String, usize)> {
        list.iter().map(|&(n, s)| (n.to_string(), s)).collect()
    };
    assert_eq!(
        captures_in("fn f() { format!(\"{score} {} {turn:>5.2} {}{x:?}\", a, b); }"),
        [pairs(&[("score", 0), ("turn", 1), ("x", 2)])]
    );
    assert_eq!(
        captures_in(
            "fn f() { write!(out, \"{a}\"); writeln!(out, \"{b}\",); \
             assert!(ok, \"{c} {{d}} \\n \\\\x\"); assert_eq!(x, y, \"{e}\"); \
             std::println!(\"{f}\"); }"
        ),
        [
            pairs(&[("a", 0)]),
            pairs(&[("b", 0)]),
            pairs(&[("c", 0)]),
            pairs(&[("e", 0)]),
            pairs(&[("f", 0)]),
        ]
    );
    // An index, a count, a named argument, a raw string, a lone `}`, an
    // argument that `|` or `<` may split, a macro of the bundle, a call in
    // a macro definition, another crate's macro, an escape that may stand
    // for a brace, a call in the arguments of a macro of the bundle or of
    // one that turns them into text: left out.
    for source in [
        "fn f() { println!(\"\\x7b\\x7d {a} {}\", b); }",
        "fn f() { format!(\"\\u{7b}{a}\\u{7d}\"); }",
        "fn f() { stringify!(format!(\"{a}\")); }",
        "macro_rules! pick { ($($t:tt)*) => {} } fn f() { pick!(format!(\"{a}\")); }",
        "fn f() { format!(\"{a} {0}\", b); }",
        "fn f() { format!(\"{a:w$}\"); }",
        "fn f() { format!(\"{a:.*}\", 2, b); }",
        "fn f() { format!(\"{a} {w}\", w = 3); }",
        "fn f() { format!(r\"{a}\"); }",
        "fn f() { format!(\"{a} }\"); }",
        "fn f() { format!(\"{a} {}\", |x| x); }",
        "fn f() { format!(\"{a} {}\", h::<u8, u16>()); }",
        "macro_rules! format { () => {} } fn f() { format!(\"{a}\"); }",
        "macro_rules! m { () => { format!(\"{a}\") } }",
        "fn f() { other::format!(\"{a}\"); }",
        "fn f() { format!(\"{a} {}\"); }",
    ] {
        let found = captures_in(source);
        assert!(
            found.iter().all(|c| !c.contains(&("a".to_string(), 0))),
            "{source}: {found:?}"
        );
    }
}

#[test]
fn names_captured_by_std_format_strings_may_be_renamed() {
    let source = "fn f(score: i64, width: usize, other: i64) -> String {
            format!(\"{score:>5} {} {{literal}}\", other) + &format!(\"{score:>width$}\")
        }
        fn g(turn: u32) -> String { format!(\"{turn}\") }";
    // `score` is read by name by a string with a count, `turn` only by a
    // string where it may become an argument.
    assert_kept(source, &["score", "width", "literal"], &["turn", "other"]);
}

#[test]
fn renamed_captures_become_arguments_in_order() {
    let source = "fn f(score: i64, a: i64, turn_count: u32, b: i64) -> String {
            format!(\"{score} {} {turn_count:>5} {:?} {score}\", a, b,)
        }";
    let out = renamed(source);
    let names = mapping(source);
    let (s, t) = (&names["score"], &names["turn_count"]);
    assert!(
        out.contains(&format!(
            "format!(\"{{}} {{}} {{:>5}} {{:?}} {{}}\",{s}, a,{t}, b,{s},)"
        )),
        "{out}"
    );
}

#[test]
fn a_program_with_captures_made_arguments_prints_the_same() {
    let source = "use std::fmt::Write;
        fn main() {
            let player_score = 41i64;
            let turn_number = 7u32;
            let label_text = \"best\";
            let mut out = String::new();
            write!(out, \"{label_text}: {} {player_score:>6} {turn_number:03}\", player_score + 1).unwrap();
            writeln!(out, \"[{:?}|{label_text:?}|{}]\", (1, 2), turn_number).unwrap();
            assert!(turn_number > 0, \"{turn_number} {}\", player_score);
            print!(\"{out}\");
            println!(\"{player_score}{turn_number}{label_text}{{literal}}\");
        }";
    let (out, report) = rename(source, &rustc()).unwrap();
    assert_eq!(report.refused, 0, "{out}");
    for name in ["player_score", "turn_number", "label_text"] {
        assert!(!out.contains(name), "{name} in {out}");
    }
    assert!(out.contains("{{literal}}"), "{out}");
    assert_eq!(output_of(&out, "after"), output_of(source, "before"));
}

#[test]
fn std_member_names_are_renamed_away_from_their_member_places() {
    let source = "struct Link { next: usize, pub count: u32 }
        struct Walk { at: usize }
        impl Iterator for Walk {
            type Item = usize;
            fn next(&mut self) -> Option<usize> { self.at += 1; Some(self.at) }
        }
        fn inner() -> u32 { 3 }
        fn make(next: usize) -> Link { let count = inner(); Link { next, count } }
        fn widen(from: u32) -> u64 { u64::from(from) }
        fn same(next: Link) -> Link { next }
        fn main() {
            let mut walk = Walk { at: 0 };
            let next = walk.next().unwrap();
            let count = (0..next).count();
            let mut link = make(next + count);
            println!(\"{next} {count} {}\", widen(3));
            let Link { ref mut next, count } = link;
            *next += count as usize;
            let index = link.next;
            link = same(link);
            println!(\"{index} {} {}\", link.next, link.count);
        }";
    let tokens = tokens(source).unwrap();
    let kept = kept(&tokens, StdNames::get());
    // A free `fn` named like a member is no member; nor is a local named
    // like a member that a std path reaches (`u64::from`).
    for name in ["next", "count", "inner", "from"] {
        assert!(!kept.names.contains(name), "{name}");
    }
    let shorthands: Vec<(&str, &str)> = kept
        .shorthands
        .iter()
        .map(|(&at, &start)| (tokens[at].text.as_str(), tokens[start].text.as_str()))
        .collect();
    // `-> Link { next }` is a body, not a shorthand.
    assert_eq!(
        shorthands,
        [
            ("next", "next"),
            ("count", "count"),
            ("next", "ref"),
            ("count", "count")
        ]
    );

    let (out, report) = rename(source, &rustc()).unwrap();
    assert_eq!(report.refused, 0, "{out}");
    for kept in [
        "{ next: F, pub count: u32 }",
        "fn next(&mut self)",
        ".next().unwrap()",
        ".count();",
        "Item = F",
        "::from(",
        ".next, ",
        ".count)",
        "{ next:ref mut ",
        "{ next:a, count:b }",
    ] {
        assert!(out.contains(kept), "{kept} in {out}");
    }
    for renamed in [
        "let next",
        "let count",
        "let index",
        "(next:",
        "*next",
        "inner",
        "(from",
    ] {
        assert!(!out.contains(renamed), "{renamed} in {out}");
    }
    assert!(out.len() < source.len());
    assert_eq!(
        output_of(&out, "members-after"),
        output_of(source, "members-before")
    );
}

#[test]
fn a_member_name_whose_shorthands_cost_more_is_kept() {
    // Renaming `count` saves 3 * 4 characters and its two shorthands
    // cost 2 * 6.
    let source = "struct Tally { count: u32 }
        fn make(count: u32) -> (Tally, Tally) { (Tally { count }, Tally { count }) }
        fn main() { println!(\"{}\", make(2).0.count); }";
    let names = mapping(source);
    assert!(!names.contains_key("count"), "{names:?}");
}

#[test]
fn names_the_bundle_owns_are_renamed_at_their_member_places() {
    // `set`, `value`, `valid`, `test`, `new`, `line` and `DEFAULT` are std
    // members too, but here they belong to the bundle's types: a field, an
    // inherent method, an associated const, a variant, a prelude macro's name.
    let source = "#[derive(Clone, Copy)]
        struct Bits { valid: u64, value: u8 }
        enum Kind { Guard, Other }
        impl Bits {
            const DEFAULT: Bits = Bits { valid: 3, value: 1 };
            fn new(valid: u64) -> Bits { Bits { valid, value: 0 } }
            fn set(&mut self, at: u32) { self.valid |= 1 << at; }
            fn test(&self, at: u32) -> bool { self.valid >> at & 1 == 1 }
            fn value(&self) -> u8 { self.value + 1 }
        }
        fn kind(n: u8) -> Kind { if n > 1 { Kind::Guard } else { Kind::Other } }
        fn main() {
            let mut bits = Bits::new(Bits::DEFAULT.valid);
            bits.set(4);
            let mut line = Vec::new();
            line.push(bits.test(4));
            line.push(bits.test(5));
            let guard = matches!(kind(bits.value()), Kind::Guard);
            println!(\"{line:?} {} {guard}\", bits.value());
        }";
    let tokens = tokens(source).unwrap();
    let kept = kept(&tokens, StdNames::get());
    for name in [
        "set", "value", "valid", "test", "new", "line", "DEFAULT", "Guard",
    ] {
        assert!(!kept.names.contains(name), "{name}");
    }
    // The places that stay are std's: `Vec::new` and `Vec::push`.
    let places: Vec<&str> = kept
        .positions
        .iter()
        .map(|&at| tokens[at].text.as_str())
        .collect();
    assert_eq!(places, ["new", "push", "push"]);
    let (out, report) = rename(source, &rustc()).unwrap();
    assert_eq!(report.refused, 0, "{out}");
    for gone in [
        "set", "value", "valid", "test", "DEFAULT", "Guard", "line", "Bits",
    ] {
        assert!(!out.contains(gone), "{gone} in {out}");
    }
    assert!(out.contains("Vec::new()"), "{out}");
    assert!(!out.contains("fn new"), "{out}");
    assert_eq!(
        output_of(&out, "owned-after"),
        output_of(source, "owned-before")
    );
}

#[test]
fn names_that_std_or_its_traits_may_reach_keep_their_member_places() {
    // `max` is a method of `Ord`, which `Bits` could implement; `get` is a
    // method of the bundle's trait, implemented for `Vec` too; `fmt` belongs
    // to `Display`. `valid` is the bundle's alone.
    let source = "use std::cell::Cell;
        use std::fmt;
        struct Bits { valid: u64 }
        trait Look { fn get(&self) -> u64; }
        impl Look for Vec<u64> { fn get(&self) -> u64 { self[0] } }
        impl Look for Bits { fn get(&self) -> u64 { self.valid } }
        impl Bits { fn max(&self) -> u64 { self.valid } }
        impl fmt::Display for Bits {
            fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, \"{}\", self.valid) }
        }
        fn main() {
            let bits = Bits { valid: 1 };
            let cell = Cell::new(1);
            println!(\"{} {} {} {}\", bits.max(), cell.get(), Look::get(&vec![7u64]), bits.get());
            println!(\"{bits}\");
        }";
    let tokens = tokens(source).unwrap();
    let kept = kept(&tokens, StdNames::get());
    let places = |name: &str| {
        kept.positions
            .iter()
            .filter(|&&at| tokens[at].text == name)
            .count()
    };
    assert_eq!(places("max"), 2);
    assert_eq!(places("get"), 6);
    assert!(kept.names.contains("fmt"));
    assert!(!kept.names.contains("valid") && places("valid") == 0);
    let (out, report) = rename(source, &rustc()).unwrap();
    assert_eq!(report.refused, 0, "{out}");
    for kept in ["fn max(", ".max()", ".get()", "fn fmt(", "::get(&"] {
        assert!(out.contains(kept), "{kept} in {out}");
    }
    assert_eq!(out.matches("fn get(").count(), 3, "{out}");
    assert!(!out.contains("valid"), "{out}");
    assert_eq!(
        output_of(&out, "kept-after"),
        output_of(source, "kept-before")
    );
}

#[test]
fn an_owned_name_that_a_std_type_also_has_is_undone() {
    // `set` is defined on `Bits` and called on a `Cell`: renaming all its
    // places does not compile, and the name keeps its text.
    let source = "use std::cell::Cell;
        struct Bits { on: u64 }
        impl Bits { fn set(&mut self, at: u32) { self.on |= 1 << at; } }
        fn main() {
            let mut bits = Bits { on: 0 };
            bits.set(3);
            let cell = Cell::new(1);
            cell.set(2);
            println!(\"{} {}\", bits.on, cell.get());
        }";
    let (out, report) = rename(source, &rustc()).unwrap();
    assert!(report.refused >= 1, "{report:?}");
    assert!(out.contains("fn set(") && out.contains(".set(2)"), "{out}");
    assert_eq!(
        output_of(&out, "undone-after"),
        output_of(source, "undone-before")
    );
}

#[test]
fn a_std_path_ends_where_it_is_used_not_everywhere() {
    // `std::mem::replace(..)` keeps `replace` at that place; the bundle's
    // own `replace` is renamed. `use std::mem::swap` imports `swap`, kept
    // everywhere.
    let source = "use std::mem::swap;
        struct Top { replace: u8 }
        fn main() {
            let mut top = Top { replace: 3 };
            let mut other = 1u8;
            swap(&mut top.replace, &mut other);
            let replace = std::mem::replace(&mut top.replace, 9);
            println!(\"{} {} {}\", top.replace, other, replace);
        }";
    let tokens = tokens(source).unwrap();
    let kept = kept(&tokens, StdNames::get());
    assert!(kept.names.contains("swap") && !kept.names.contains("replace"));
    let (out, _) = rename(source, &rustc()).unwrap();
    assert!(
        out.contains("std::mem::replace(") && out.contains("swap("),
        "{out}"
    );
    assert!(
        !out.contains("top.replace") && !out.contains("let replace"),
        "{out}"
    );
    assert_eq!(
        output_of(&out, "path-after"),
        output_of(source, "path-before")
    );
}

#[test]
fn std_paths_that_repeat_get_one_alias_when_it_pays() {
    let source = "use std::cmp::Ordering;
        fn sign(a: i32, b: i32) -> i32 {
            match a.cmp(&b) {
                std::cmp::Ordering::Less => -1,
                std::cmp::Ordering::Equal => 0,
                std::cmp::Ordering::Greater => 1,
            }
        }
        fn flip(o: Ordering) -> std::cmp::Ordering {
            match o { Ordering::Less => std::cmp::Ordering::Greater, _ => std::cmp::Ordering::Less }
        }
        fn main() {
            let once = std::mem::swap::<u8>;
            let mut v = std::cmp::Reverse(5);
            let w = std::cmp::Reverse(6);
            let mut x = [1u8, 2];
            let (a, b) = x.split_at_mut(1);
            once(&mut a[0], &mut b[0]);
            if w < v { v = std::cmp::Reverse(7); }
            println!(\"{} {:?} {:?} {} {x:?}\", sign(1, 2) + sign(3, 3) + sign(4, 1), flip(Ordering::Less), flip(Ordering::Greater), v.0);
        }";
    let (out, report) = rename(source, &rustc()).unwrap();
    assert_eq!(report.refused, 0, "{out}");
    let aliased: Vec<&str> = report.paths.iter().map(|(p, _, _)| p.as_str()).collect();
    // The two `Ordering` variants used most are aliased on their own; the
    // type's own path appears twice and the repeated `Reverse` too.
    assert!(aliased.contains(&"std::cmp::Reverse"), "{report:?}");
    assert!(
        aliased.iter().any(|p| p.starts_with("std::cmp::Ordering")),
        "{report:?}"
    );
    // One use of `std::mem::swap` does not pay.
    assert!(
        !aliased.iter().any(|p| p.starts_with("std::mem")),
        "{report:?}"
    );
    assert!(out.contains("std::mem::swap::<u8>"), "{out}");
    for (path, alias, uses) in &report.paths {
        assert!(
            out.contains(&format!("use {path} as {alias};")),
            "{alias} in {out}"
        );
        assert!(!out.contains(&format!("{path}(")), "{path} in {out}");
        assert!(super::path_pays(*uses, path, alias), "{path} {alias}");
    }
    assert!(out.len() < source.len());
    assert_eq!(
        output_of(&out, "paths-after"),
        output_of(source, "paths-before")
    );
}

#[test]
fn a_path_alias_pays_only_when_it_saves_room() {
    use super::{path_declaration, path_pays};
    assert_eq!(
        path_declaration("A", "std::cmp::Reverse"),
        "use std::cmp::Reverse as A;"
    );
    // `std::cmp::Reverse` is 17 characters; the declaration 27.
    assert!(!path_pays(1, "std::cmp::Reverse", "A"));
    assert!(path_pays(2, "std::cmp::Reverse", "A"));
    // A longer alias saves less.
    assert!(path_pays(2, "std::cmp::Reverse", "Ab"));
    assert!(!path_pays(2, "std::cmp::Reverse", "Abc"));
    assert!(!path_pays(9, "std::cmp::Reverse", "std::cmp::Reverse"));
}

#[test]
fn path_aliases_never_clash_with_a_name_of_the_bundle() {
    let source = "struct A; struct B;
        fn main() {
            let _ = (A, B);
            let a = std::cmp::Reverse(1);
            let b = std::cmp::Reverse(2);
            let c = std::cmp::Reverse(3);
            let d = std::cmp::Reverse(4);
            println!(\"{}\", a.0 + b.0 + c.0 + d.0);
        }";
    let (out, report) = rename(source, &rustc()).unwrap();
    assert_eq!(report.refused, 0, "{out}");
    let (path, alias, uses) = &report.paths[0];
    assert_eq!((path.as_str(), *uses), ("std::cmp::Reverse", 4));
    // Every name of the bundle was in the source: the alias is none of them.
    let tokens = tokens(source).unwrap();
    assert!(!tokens.iter().any(|t| t.text == *alias), "{alias}");
    assert_eq!(
        output_of(&out, "clash-after"),
        output_of(source, "clash-before")
    );
}

#[test]
fn std_paths_in_uses_attributes_modules_and_macros_keep_their_text() {
    let source = "mod inner { pub fn f() -> std::cmp::Reverse<u8> { std::cmp::Reverse(1) } pub fn g() -> std::cmp::Reverse<u8> { std::cmp::Reverse(2) } }
        macro_rules! pick { (std::cmp::Reverse) => { 1 }; () => { 2 } }
        #[derive(Debug)]
        struct S;
        fn main() {
            use std::cmp::Reverse;
            let (a, b) = (inner::f(), inner::g());
            println!(\"{} {} {} {:?}\", pick!(std::cmp::Reverse), pick!(), a.0 + b.0 + Reverse(1).0, S);
            println!(\"{}\", stringify!(std::cmp::Reverse));
        }";
    let (out, report) = rename(source, &rustc()).unwrap();
    assert_eq!(report.refused, 0, "{out}");
    // The paths in the module are out of the root alias's reach, the others
    // are in a macro, a `use` or a `stringify!`.
    assert!(report.paths.is_empty(), "{report:?}");
    assert_eq!(out.matches("std::cmp::Reverse").count(), 8, "{out}");
    assert_eq!(
        output_of(&out, "blocked-after"),
        output_of(source, "blocked-before")
    );
}

#[test]
fn a_path_that_may_end_at_a_trait_is_not_aliased() {
    // `use std::ops::Add as F;` would bring the trait into scope, and its
    // by-value `add` would win `S.add(1)` over the bundle's own `My::add`.
    let source = "struct S; struct T; struct U;
        trait My { fn add(&self, o: i32) -> i32; }
        impl My for S { fn add(&self, o: i32) -> i32 { 100 + o } }
        impl std::ops::Add<i32> for S { type Output = i32; fn add(self, o: i32) -> i32 { o } }
        impl std::ops::Add<i32> for T { type Output = i32; fn add(self, o: i32) -> i32 { o + 1 } }
        impl std::ops::Add<i32> for U { type Output = i32; fn add(self, o: i32) -> i32 { o + 2 } }
        fn main() { println!(\"{} {}\", S.add(1), std::ops::Add::add(T, 1) + std::ops::Add::add(U, 1)); }";
    let (out, report) = rename(source, &rustc()).unwrap();
    // The module may be aliased (it brings no trait into scope), the trait not.
    assert!(
        report.paths.iter().all(|(p, _, _)| p == "std::ops"),
        "{report:?}"
    );
    assert!(!out.contains("use std::ops::Add as"), "{out}");
    assert_eq!(output_of(&out, "trait-after"), "101 5\n");
    assert_eq!(output_of(source, "trait-before"), "101 5\n");
}
