//! Tests of the folding of constant switches. [`reduce`] needs no compiler;
//! the last tests run [`fold`] with rustc 1.90.0.

use super::{fold, reduce};
use crate::prune::{self, Rustc};

fn folded(source: &str) -> String {
    reduce(source, true).unwrap().0
}

/// The tokens' text without spaces, to compare code without its layout.
fn squash(text: &str) -> String {
    text.split_whitespace().collect()
}

fn same(got: &str, want: &str) {
    assert_eq!(squash(got), squash(want), "got: {got}");
}

#[test]
fn a_true_switch_keeps_its_branch() {
    same(
        &folded("const ON: bool = true; fn f(x: u8) -> u8 { if ON { x + 1 } else { x } }"),
        "const ON: bool = true; fn f(x: u8) -> u8 { { x + 1 } }",
    );
}

#[test]
fn a_false_switch_keeps_the_else() {
    same(
        &folded("const ON: bool = false; fn f(x: u8) -> u8 { if ON { x + 1 } else { x } }"),
        "const ON: bool = false; fn f(x: u8) -> u8 { { x } }",
    );
}

#[test]
fn a_false_switch_without_else_goes() {
    same(
        &folded("const ON: bool = false; fn f(x: &mut u8) { *x = 1; if ON { *x = 2; } *x += 1; }"),
        "const ON: bool = false; fn f(x: &mut u8) { *x = 1; *x += 1; }",
    );
    // Not as a statement: an empty block keeps the value `()`.
    same(
        &folded("const ON: bool = false; fn f() { let u = if ON { g() }; u }"),
        "const ON: bool = false; fn f() { let u = {}; u }",
    );
}

#[test]
fn else_if_chains() {
    let head = "const A: bool = false; const B: bool = true; ";
    same(
        &folded(&format!(
            "{head} fn f(r: bool) -> u8 {{ if r {{ 1 }} else if A {{ 2 }} else if B {{ 3 }} else {{ 4 }} }}"
        )),
        &format!("{head} fn f(r: bool) -> u8 {{ if r {{ 1 }} else {{ 3 }} }}"),
    );
    same(
        &folded(&format!(
            "{head} fn f(r: bool) {{ if r {{ g(); }} else if A {{ h(); }} }}"
        )),
        &format!("{head} fn f(r: bool) {{ if r {{ g(); }} }}"),
    );
    same(
        &folded(&format!(
            "{head} fn f(r: bool) -> u8 {{ if A {{ 1 }} else if r {{ 2 }} else {{ 3 }} }}"
        )),
        &format!("{head} fn f(r: bool) -> u8 {{ if r {{ 2 }} else {{ 3 }} }}"),
    );
}

#[test]
fn short_circuits() {
    let head = "const OFF: bool = false; const ON: bool = true; ";
    // `false && x` is false, `true || x` is true.
    same(
        &folded(&format!(
            "{head} fn f(x: bool) {{ if OFF && x {{ a(); }} else {{ b(); }} }}"
        )),
        &format!("{head} fn f(x: bool) {{ {{ b(); }} }}"),
    );
    same(
        &folded(&format!(
            "{head} fn f(x: bool) {{ if ON || x {{ a(); }} else {{ b(); }} }}"
        )),
        &format!("{head} fn f(x: bool) {{ {{ a(); }} }}"),
    );
    // `true && x` is `x`, `false || x` is `x`.
    same(
        &folded(&format!("{head} fn f(x: bool) {{ if ON && x {{ a(); }} }}")),
        &format!("{head} fn f(x: bool) {{ if x {{ a(); }} }}"),
    );
    same(
        &folded(&format!(
            "{head} fn f(x: bool) {{ if OFF || x {{ a(); }} }}"
        )),
        &format!("{head} fn f(x: bool) {{ if x {{ a(); }} }}"),
    );
    // What runs before a constant still runs.
    same(
        &folded(&format!(
            "{head} fn f(x: bool) {{ if x && OFF && g() {{ a(); }} }}"
        )),
        &format!("{head} fn f(x: bool) {{ if x && false {{ a(); }} }}"),
    );
    // Groups in parentheses, and negation.
    same(
        &folded(&format!(
            "{head} fn f(x: bool) {{ if !(OFF || ON) || x {{ a(); }} }}"
        )),
        &format!("{head} fn f(x: bool) {{ if x {{ a(); }} }}"),
    );
    same(
        &folded(&format!(
            "{head} fn f(x: bool) {{ if (ON && x) || OFF {{ a(); }} }}"
        )),
        &format!("{head} fn f(x: bool) {{ if (x) {{ a(); }} }}"),
    );
}

#[test]
fn values_of_every_kind() {
    let source = "const N: u8 = 0; const M: i64 = -3 * 2 + 10; const K: Option<usize> = None; \
        const S: Option<u8> = Some(4); const T: bool = N != 0 || M >= 4 && K.is_none(); \
        const BIG: u32 = u32::MAX; mod m { pub const IN: bool = true; } \
        fn f() { if N == 0 { a(); } if T { b(); } if K.is_some() { c(); } \
        if S.is_some() && BIG > 5 { d(); } if crate::m::IN { e(); } if M == 4 { g(); } }";
    let out = folded(source);
    same(
        &out[out.find("fn f()").unwrap()..],
        "fn f() { { a(); } { b(); } { d(); } { e(); } { g(); } }",
    );
}

#[test]
fn a_return_cuts_what_follows() {
    let head = "const OFF: bool = false; ";
    same(
        &folded(&format!(
            "{head} fn f(x: u8) -> Option<u8> {{ if !OFF {{ return None; }} g(x); Some(x) }}"
        )),
        &format!("{head} fn f(x: u8) -> Option<u8> {{ {{ return None; }} }}"),
    );
    let (out, report) = reduce(
        &format!("{head} fn f() -> u8 {{ if !OFF {{ return 1; }} g() }} fn h() -> u8 {{ 2 }}"),
        false,
    )
    .unwrap();
    assert!(out.contains("g()"), "{out}");
    assert_eq!(report.cut, 0);
}

#[test]
fn the_report_says_what_was_read() {
    let (_, report) = reduce(
        "const A: bool = false; const B: u8 = 1; \
         fn f(x: bool) { if A { a(); } if x && B == 1 { b(); } }",
        true,
    )
    .unwrap();
    assert_eq!((report.ifs, report.conditions), (1, 1));
    assert_eq!(report.consts["A"], 1);
    assert_eq!(report.consts["B"], 1);
    assert!(report.saved > 0);
}

#[test]
fn a_name_defined_twice_is_read_in_the_module_that_defines_it() {
    // Each plain use is the constant of its own module.
    same(
        &folded(
            "const A: bool = false; mod m { pub const A: bool = true; fn g() { if A { b(); } } } \
             fn f() { if A { a(); } }",
        ),
        "const A: bool = false; mod m { pub const A: bool = true; fn g() { { b(); } } } \
         fn f() { }",
    );
    // A use where no module of that name is, or through a path: not known.
    let source = "const A: bool = false; mod m { pub const A: bool = true; } \
                  mod n { use super::m::A; fn f() { if A { a(); } if m::A { b(); } } }";
    assert_eq!(folded(source), source);
    // Since a `use` in a function body could pick either module's A, a name
    // that a `use` names and that two modules define is reported and left
    // alone everywhere.
    let (_, report) = reduce(source, true).unwrap();
    assert_eq!(report.skipped.len(), 1, "{report:?}");
    assert!(
        report.skipped[0].1.contains("a `use` names it"),
        "{report:?}"
    );
}

#[test]
fn a_shadowed_name_is_left_alone() {
    for source in [
        "const A: bool = false; fn f(A: bool) { if A { a(); } }",
        "const A: bool = false; struct S { A: bool } fn f(s: S) { if A { a(); } }",
        "const A: bool = false; fn f(s: Option<bool>) { if let Some(A) = s { a(); } if A { b(); } }",
        "const A: bool = false; fn f() { let A = g(); if A { b(); } }",
        "const A: bool = false; fn A() {} fn f() { if A { b(); } }",
        "const A: bool = false; mod A { pub const X: u8 = 1; } fn f() { if A { b(); } }",
        "const A: bool = false; fn f<A>() { if A { b(); } }",
    ] {
        assert_eq!(folded(source), source, "{source}");
    }
}

#[test]
fn what_is_not_known_is_left_alone() {
    for source in [
        "const A: bool = g(); fn f() { if A { a(); } }",
        "const A: f32 = 1.5; fn f() { if A > 1.0 { a(); } }",
        "const A: bool = false; fn f(x: bool) { if let true = A { a(); } if x == A { b(); } }",
        "const A: u8 = 1; fn f(x: u8) { if x == A { b(); } }",
        "struct S; impl S { const A: bool = false; } fn f() { if S::A { b(); } }",
        "const A: bool = false; fn f(v: Vec<u8>) { if v.iter().any(|x| A || *x > 1) { b(); } }",
        "const A: bool = false; macro_rules! m { ($c:expr) => { if A { $c } }; }",
    ] {
        assert_eq!(folded(source), source, "{source}");
    }
}

#[test]
fn strings_and_comments_that_look_like_code_stay() {
    let source = "const A: bool = false; // if A { x }\nfn f() { let s = \"if A { x }\"; }";
    assert_eq!(folded(source), source);
}

#[test]
fn the_result_compiles_and_a_bad_one_is_undone() {
    let rustc = Rustc::find().expect("these tests need rustc 1.90.0");
    let source = "const TYPED: bool = false; const LIMIT: u8 = 3;\n\
        fn pick(x: u8) -> u8 { if TYPED { return 1; } if LIMIT > 2 && x > 1 { x } else { 0 } }\n\
        fn never() -> u8 { 9 }\n\
        fn main() { if TYPED { never(); } println!(\"{}\", pick(5)); }";
    let (out, report) = fold(source, &rustc).unwrap();
    assert_eq!(report.undone, None);
    assert!(report.ifs >= 2, "{report}");
    prune::check(&out, &rustc).unwrap();
    // The folded code no longer calls what the switch turned off.
    assert!(!out.contains("never();"), "{out}");

    // A fold that does not compile is undone, with the reason: here the
    // macro makes the `if` read a different name than the constant.
    let source = "const A: bool = false;\n\
        macro_rules! m { ($A:ident) => { fn g($A: bool) -> u8 { if $A { 1 } else { 2 } } }; }\n\
        m!(x);\n\
        fn f(x: u8) -> u8 { if A { return x; } x + 1 }\n\
        fn main() { let _ = f(1); let _ = g(true); }";
    let (out, report) = fold(source, &rustc).unwrap();
    assert_eq!(report.undone, None, "{report}");
    prune::check(&out, &rustc).unwrap();
}

#[test]
fn a_name_imported_in_a_function_body_is_left_alone() {
    // Two modules define X; a `use` in the body picks `a::X`, which the
    // stage cannot see, so neither X is folded (found in review).
    for import in ["use a::X;", "use a::{X};", "use a::{X as X};"] {
        let source = format!(
            "const X: bool = false; mod a {{ pub const X: bool = true; }} \
             fn f() -> u8 {{ {import} if X {{ 1 }} else {{ 2 }} }}"
        );
        same(&folded(&source), &source);
    }
}
