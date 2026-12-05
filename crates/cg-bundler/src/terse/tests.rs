//! Tests of the panic messages' removal. [`shorten`] needs no compiler;
//! the last test runs [`terse`] with rustc 1.90.0.

use super::{shorten, terse};
use crate::prune::Rustc;

fn short(source: &str) -> String {
    shorten(source).unwrap().0
}

#[test]
fn panic_macros_lose_their_arguments() {
    assert_eq!(short("fn f() { panic!(\"bad\"); }"), "fn f() { panic!(); }");
    assert_eq!(
        short("fn f() { unreachable!(\"x {}\", g(1, (2, 3))); }"),
        "fn f() { unreachable!(); }"
    );
    assert_eq!(short("fn f() { todo!(\"x\") }"), "fn f() { todo!() }");
    assert_eq!(
        short("fn f() { unimplemented!{\"x\"} }"),
        "fn f() { unimplemented!{} }"
    );
    assert_eq!(short("fn f() { panic!() }"), "fn f() { panic!() }");
    assert_eq!(
        short("fn f() { std::panic!(\"x\") }"),
        "fn f() { std::panic!() }"
    );
}

#[test]
fn a_format_string_with_arguments_goes() {
    let (out, report) = shorten("fn f(a: u8) { panic!(\"bad {} at {a:?}\", a + 1); }").unwrap();
    assert_eq!(out, "fn f(a: u8) { panic!(); }");
    assert_eq!(report.panics, 1);
    assert!(report.saved > 10);
}

#[test]
fn assertions_keep_their_values() {
    assert_eq!(short("assert!(a, \"m {}\", b);"), "assert!(a);");
    assert_eq!(short("assert!(f(a, b), \"m\");"), "assert!(f(a, b));");
    assert_eq!(short("assert!(a);"), "assert!(a);");
    assert_eq!(short("assert!(a,);"), "assert!(a,);");
    assert_eq!(
        short("debug_assert!(a < b, \"m\");"),
        "debug_assert!(a < b);"
    );
    assert_eq!(short("assert_eq!(a, b, \"m {}\", c);"), "assert_eq!(a, b);");
    assert_eq!(
        short("assert_ne!(f(a, [1, 2]), b, \"m\");"),
        "assert_ne!(f(a, [1, 2]), b);"
    );
    assert_eq!(
        short("debug_assert_eq!(a, b, \"m\");"),
        "debug_assert_eq!(a, b);"
    );
    assert_eq!(short("debug_assert_ne!(a, b);"), "debug_assert_ne!(a, b);");
    // A turbofish's comma is not a separator.
    assert_eq!(
        short("assert!(f::<A, B>(x), \"m\");"),
        "assert!(f::<A, B>(x));"
    );
    assert_eq!(
        short("assert_eq!(f::<A, Vec<B>>(x), y, \"m\");"),
        "assert_eq!(f::<A, Vec<B>>(x), y);"
    );
}

#[test]
fn nested_parentheses_do_not_confuse_the_cut() {
    assert_eq!(
        short("assert!((a, (b, c)).0 == 1, \"m ({})\", (d, e));"),
        "assert!((a, (b, c)).0 == 1);"
    );
    assert_eq!(
        short("panic!(\"{}\", format!(\"{}\", (1, (2, 3)).0));"),
        "panic!();"
    );
    // A panic inside a kept argument is shortened too.
    assert_eq!(
        short("assert!(g(|| panic!(\"x\")), \"m\");"),
        "assert!(g(|| panic!()));"
    );
}

#[test]
fn expect_with_a_literal_becomes_unwrap() {
    assert_eq!(short("let x = a.expect(\"no a\");"), "let x = a.unwrap();");
    assert_eq!(
        short("let x = a.b().expect(r#\"no a\"#);"),
        "let x = a.b().unwrap();"
    );
    // Not a single string literal.
    for left in [
        "a.expect(format!(\"x {}\", 1));",
        "a.expect(msg);",
        "a.expect(&format!(\"x\"));",
        "a.expect(\"x\", 1);",
        "a.expect(b\"x\");",
        "a.expect();",
        "expect(\"x\");",
    ] {
        assert_eq!(short(left), left);
    }
}

#[test]
fn a_bundle_with_its_own_expect_is_left_alone() {
    let source = "struct S; impl S { fn expect(&self, m: &str) {} }\n\
                  fn f(s: S) { s.expect(\"x\"); panic!(\"y\"); }";
    // Only `.expect` is refused; the panic still goes.
    assert_eq!(short(source), source.replace("panic!(\"y\")", "panic!()"));
}

#[test]
fn other_output_stays() {
    let source = "fn f() { eprintln!(\"a {}\", 1); println!(\"b\"); print!(\"c\"); \
                  write!(o, \"d\").unwrap(); writeln!(o, \"e\").unwrap(); \
                  let s = format!(\"f\"); }";
    assert_eq!(short(source), source);
}

#[test]
fn a_macro_inside_a_macro_rules_body() {
    let source = "macro_rules! check { ($c:expr, $m:expr) => { assert!($c, \"bad {}\", $m); \
                  if !$c { panic!(\"no {}\", $m) } }; }";
    assert_eq!(
        short(source),
        "macro_rules! check { ($c:expr, $m:expr) => { assert!($c); if !$c { panic!() } }; }"
    );
}

#[test]
fn a_macro_of_the_bundle_with_a_panic_name_is_left_alone() {
    let source = "macro_rules! todo { ($x:expr) => {}; } fn f() { todo!(1); panic!(\"x\"); }";
    assert_eq!(short(source), source.replace("panic!(\"x\")", "panic!()"));
}

#[test]
fn strings_and_comments_that_look_like_code_stay() {
    let source = "// panic!(\"x\")\nfn f() { let s = \"panic!(\\\"x\\\")\"; let t = r#\"a.expect(\"x\")\"#; }";
    assert_eq!(short(source), source);
}

#[test]
fn the_report_counts_each_form() {
    let (_, report) = shorten(
        "fn f() { panic!(\"a\"); assert!(x, \"b\"); assert_eq!(1, 2, \"c\"); y.expect(\"d\"); }",
    )
    .unwrap();
    assert_eq!((report.panics, report.asserts, report.expects), (1, 2, 1));
    assert_eq!(report.undone, None);
}

#[test]
fn a_result_that_compiles_is_kept_and_one_that_does_not_is_undone() {
    let rustc = Rustc::find().expect("these tests need rustc 1.90.0");
    let source = "fn main() { let x: Option<u8> = Some(1); let v = x.expect(\"no\"); \
                  assert!(v == 1, \"bad {}\", v); if v > 5 { panic!(\"big {v}\"); } }";
    let (out, report) = terse(source, &rustc).unwrap();
    assert!(!out.contains("no") && !out.contains("big"), "{out}");
    assert_eq!(report.undone, None);

    // `expect` of a type that is not Option or Result, through a trait.
    let source = "trait T { fn expect(&self, m: &str) -> u8; }\n\
                  impl T for u8 { fn expect(&self, _: &str) -> u8 { *self } }\n\
                  fn main() { let v = 1u8.expect(\"x\"); assert!(v == 1); }";
    let (out, report) = terse(source, &rustc).unwrap();
    assert_eq!(out, source);
    assert_eq!(report.undone, None);

    // A rewrite that does not compile is undone, with the reason: here a
    // macro makes a method `expect` that the scan of `fn expect` cannot see.
    let source = "trait T { fn make(&self) -> u8; }\n\
                  macro_rules! m { ($n:ident) => { fn $n(&self, _: &str) -> u8 { 1 } }; }\n\
                  trait U { m!(expect); }\n\
                  impl U for u8 { m!(expect); }\n\
                  fn main() { let _ = 1u8.expect(\"x\"); panic!(\"y\"); }";
    let (out, report) = terse(source, &rustc).unwrap();
    assert_eq!(out, source);
    let why = report.undone.expect("the rewrite does not compile");
    assert!(why.contains("does not compile"), "{why}");
    assert_eq!(report.panics + report.expects, 0);
}

#[test]
fn a_bundle_that_may_read_a_panic_message_keeps_them_all() {
    let source = "fn main() {
        let r = std::panic::catch_unwind(|| panic!(\"boom {}\", 42));
        if let Err(e) = r { println!(\"{:?}\", e.downcast_ref::<String>()); }
        let v: Option<u8> = Some(1);
        v.expect(\"needed\");
    }";
    let (out, report) = shorten(source).unwrap();
    assert_eq!(out, source);
    assert_eq!(report.panics + report.asserts + report.expects, 0);
    assert!(report.undone.unwrap().contains("catch_unwind"));
    let hooked = "fn main() { std::panic::set_hook(Box::new(|i| println!(\"{i}\"))); assert!(1 > 0, \"m\"); }";
    let (out, report) = shorten(hooked).unwrap();
    assert_eq!(out, hooked);
    assert!(report.undone.unwrap().contains("set_hook"));
}
