//! Tests of the shortening, which run rustc 1.90.0 as the minifier does.

use super::{shorten, units, Report};
use crate::minify::tokens;
use crate::prune::Rustc;

fn rustc() -> Rustc {
    Rustc::find().expect("these tests need rustc 1.90.0: `rustup toolchain install 1.90.0`")
}

/// `source` shortened, and the report.
fn run(source: &str) -> (String, Report) {
    shorten(source, &rustc()).unwrap()
}

/// Whitespace removed, to compare code.
fn squash(code: &str) -> String {
    code.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn a_tail_return_becomes_its_value() {
    let (out, report) =
        run("fn f(x: u8) -> u8 { let y = x + 1; return y * 2; }\nfn main() { f(1); }");
    assert_eq!(
        squash(&out),
        "fn f(x: u8) -> u8 { let y = x + 1; y * 2 } fn main() { f(1); }"
    );
    assert_eq!((report.tails, report.loops, report.refused), (1, 0, 0));
}

#[test]
fn a_last_bare_return_goes() {
    let (out, report) =
        run("fn f(v: &mut Vec<u8>) { v.push(1); return; }\nfn main() { f(&mut vec![]); }");
    assert_eq!(
        squash(&out),
        "fn f(v: &mut Vec<u8>) { v.push(1); } fn main() { f(&mut vec![]); }"
    );
    assert_eq!(report.tails, 1);
}

#[test]
fn a_return_value_that_ends_in_a_block_is_rewritten() {
    let (out, report) =
        run("fn f(x: u8) -> u8 { return match x { 0 => 1, _ => 2 }; }\nfn main() { f(1); }");
    assert!(
        squash(&out).starts_with("fn f(x: u8) -> u8 { match x"),
        "{out}"
    );
    assert_eq!(report.tails, 1);
}

#[test]
fn a_return_after_a_block_statement_is_rewritten() {
    let (out, report) =
        run("fn f(x: u8) -> u8 { if x > 3 { println!(); } return x; }\nfn main() { f(1); }");
    assert!(squash(&out).contains("} x }"), "{out}");
    assert_eq!(report.tails, 1);
}

#[test]
fn a_nested_fn_and_its_outer_fn_are_each_rewritten() {
    let source = "fn f(x: u8) -> u8 { fn g(y: u8) -> u8 { return y + 1; } return g(x); }\nfn main() { f(1); }";
    let (out, report) = run(source);
    assert_eq!(
        squash(&out),
        "fn f(x: u8) -> u8 { fn g(y: u8) -> u8 { y + 1 } g(x) } fn main() { f(1); }"
    );
    assert_eq!(report.tails, 2);
}

#[test]
fn a_closure_with_braces_is_rewritten() {
    let source = "fn main() { let f = |x: u8| { return x + 1; }; let g = move || { return 2u8; }; f(1); g(); }";
    let (out, report) = run(source);
    assert_eq!(
        squash(&out),
        "fn main() { let f = |x: u8| { x + 1 }; let g = move || { 2u8 }; f(1); g(); }"
    );
    assert_eq!(report.tails, 2);
}

#[test]
fn a_block_after_or_is_not_a_closure() {
    let tokens = tokens("fn main() { let a = true; let b = a || { return; }; }").unwrap();
    assert!(units(&tokens).0.is_empty());
}

#[test]
fn a_return_in_an_if_at_the_end_stays() {
    let source =
        "fn f(x: u8) -> u8 { if x > 1 { return 1; } else { return 2; } }\nfn main() { f(1); }";
    let (out, report) = run(source);
    assert_eq!(out, source);
    assert_eq!(report.tails, 0);
}

#[test]
fn a_return_followed_by_a_statement_stays() {
    let source =
        "fn f() -> u8 { return 1; #[allow(unreachable_code)] fn g() {} }\nfn main() { f(); }";
    let (out, _) = run(source);
    assert!(out.contains("return 1;"), "{out}");
}

#[test]
fn a_return_that_does_not_compile_as_a_tail_is_undone() {
    // `x.borrow()` lives to the end of the tail expression, past `x`.
    let source = "use std::cell::RefCell;\n\
        fn f() -> usize { let x = RefCell::new(vec![1u8]); return x.borrow().len(); }\n\
        fn g(a: u8) -> u8 { return a; }\nfn main() { f(); g(1); }";
    let (out, report) = run(source);
    assert!(out.contains("return x.borrow().len();"), "{out}");
    assert!(squash(&out).contains("fn g(a: u8) -> u8 { a }"), "{out}");
    assert_eq!((report.tails, report.refused), (1, 1));
}

#[test]
fn iter_and_iter_mut_loops_become_references() {
    let source = "struct S { a: Vec<u8> }\n\
        fn main() {\n\
            let mut v = vec![1u8];\n\
            let mut w = [[0u8; 2]; 2];\n\
            let mut s = S { a: vec![] };\n\
            for x in v.iter() { println!(\"{x}\"); }\n\
            for x in v.iter_mut() { *x += 1; }\n\
            for x in s.a.iter() { println!(\"{x}\"); }\n\
            for x in w[1].iter_mut() { *x += 1; }\n\
            for x in std::iter::empty::<u8>().chain([1u8].iter().copied()) { println!(\"{x}\"); }\n\
        }";
    let (out, report) = run(source);
    let out = squash(&out);
    assert!(out.contains("for x in &v {"), "{out}");
    assert!(out.contains("for x in &mut v {"), "{out}");
    assert!(out.contains("for x in &s.a {"), "{out}");
    assert!(out.contains("for x in &mut w[1] {"), "{out}");
    assert!(out.contains("[1u8].iter().copied()"), "{out}");
    assert_eq!(
        (report.loops, report.refused, report.loops_refused),
        (4, 0, None)
    );
}

#[test]
fn a_loop_over_a_method_call_result_stays() {
    let source =
        "fn f() -> Vec<u8> { vec![1] }\nfn main() { for x in f().iter() { println!(\"{x}\"); } }";
    let (out, report) = run(source);
    assert_eq!(out, source);
    assert_eq!(report.loops, 0);
}

#[test]
fn a_loop_over_enumerate_stays() {
    let source = "fn main() { let v = vec![1u8]; for (i, x) in v.iter().enumerate() { println!(\"{i}{x}\"); } }";
    let (out, report) = run(source);
    assert_eq!(out, source);
    assert_eq!(report.loops, 0);
}

#[test]
fn a_loop_whose_reference_does_not_compile_is_undone() {
    let source =
        "fn main() { let v = vec![1u8]; let r = &v; for x in r.iter() { println!(\"{x}\"); } }";
    let (out, report) = run(source);
    assert_eq!(out, source);
    assert_eq!((report.loops, report.refused), (0, 1));
}

#[test]
fn an_inherent_iter_does_not_stop_a_loop_over_a_vec() {
    let source = "struct S(Vec<u8>);\n\
        impl S { fn iter(&self) -> std::slice::Iter<'_, u8> { self.0.iter() } }\n\
        fn main() { let s = S(vec![1]); let v = vec![1u8]; for x in s.iter() { println!(\"{x}\"); } for x in v.iter() { println!(\"{x}\"); } }";
    let (out, report) = run(source);
    let out = squash(&out);
    assert!(out.contains("for x in &v {"), "{out}");
    assert!(out.contains("for x in s.iter() {"), "{out}");
    assert_eq!(
        (report.loops, report.refused, report.loops_refused),
        (1, 1, None)
    );
}

#[test]
fn a_trait_with_iter_implemented_for_a_vec_keeps_all_loops() {
    let source = "trait Items { fn iter(&self) -> u8; }\n\
        impl Items for Vec<u8> { fn iter(&self) -> u8 { 7 } }\n\
        fn main() { let v = vec![1u8]; println!(\"{}\", Items::iter(&v)); for x in v.iter() { println!(\"{x}\"); } }";
    let (out, report) = run(source);
    assert_eq!(out, source);
    assert_eq!(report.loops, 0);
    assert!(report.loops_refused.unwrap().contains("trait"));
}

#[test]
fn a_bundle_with_its_own_iter_mut_in_a_trait_keeps_all_loops() {
    let source = "trait T { fn iter_mut(&mut self); }\nfn main() { let mut v = vec![1u8]; for x in v.iter_mut() { *x += 1; } }";
    let (out, report) = run(source);
    assert_eq!(out, source);
    assert!(report.loops_refused.is_some());
}

#[test]
fn a_bundle_with_an_into_iterator_impl_keeps_all_loops() {
    let source = "struct S(Vec<u8>);\n\
        impl IntoIterator for S { type Item = u8; type IntoIter = std::vec::IntoIter<u8>; fn into_iter(self) -> Self::IntoIter { self.0.into_iter() } }\n\
        fn main() { let v = vec![1u8]; for x in v.iter() { println!(\"{x}\"); } }";
    let (out, report) = run(source);
    assert_eq!(out, source);
    assert_eq!(report.loops, 0);
    assert!(report.loops_refused.unwrap().contains("IntoIterator"));
}

#[test]
fn fn_types_and_macro_definitions_are_left_alone() {
    let source = "macro_rules! m { () => { fn h() -> u8 { return 1; } }; }\nm!();\n\
        fn k(f: fn(u8) -> u8) -> u8 { f(1) }\nfn main() { k(|x| x); h(); }";
    let (out, report) = run(source);
    assert_eq!(out, source);
    assert_eq!(report.tails, 0);
}
