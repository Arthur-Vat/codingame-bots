use super::{report, Report, ATTRIBUTES, HEADER, USES, WRAPPERS};
use crate::{cg_size, minify::minify};

const BEFORE: &str = "#![allow(unused)]\n\
    use std::fmt;\n\
    fn main() { helper(); }\n\
    mod lib_a { pub struct S { x: u8 } impl S { pub fn new() -> S { S { x: 1 } } }\n\
        pub mod inner { pub const K: u32 = 3; } }\n\
    mod lib_b { pub fn helper() {} }\n";

const HEADER_LINE: &str = "// Bundled by cg-bundler from the `p` package. Minified (ADR 0045).\n";

fn libraries() -> Vec<String> {
    vec!["lib_a".to_string(), "lib_b".to_string()]
}

fn bundle(after: &str) -> String {
    format!("{HEADER_LINE}{}", minify(after).unwrap())
}

fn size_of(report: &Report, module: &str, name: &str) -> usize {
    let found: Vec<_> = report
        .items
        .iter()
        .filter(|e| e.module == module && e.name == name && e.kind != "impl")
        .collect();
    assert_eq!(found.len(), 1, "{module} {name}: {:?}", report.items);
    found[0].size
}

#[test]
fn items_are_attributed_to_the_module_and_name_they_came_from() {
    // Flattened and renamed: every item at the root, with other names.
    let after = "#![allow(unused)]\nuse std::fmt;\nfn m() { h(); }\n\
        struct A { x: u8 } impl A { fn n() -> A { A { x: 1 } } }\n\
        const B: u32 = 3;\nfn h() {}\n";
    let bundle = bundle(after);
    let r = report("p", "bot", &libraries(), &[], BEFORE, &bundle).unwrap();
    let origin: Vec<_> = r
        .items
        .iter()
        .map(|e| (e.module.as_str(), e.kind.as_str(), e.name.as_str()))
        .collect();
    assert_eq!(
        origin,
        [
            ("bot", "fn", "main"),
            ("lib_a", "struct", "S"),
            ("lib_a", "impl", "S"),
            ("lib_a::inner", "const", "K"),
            ("lib_b", "fn", "helper"),
        ]
    );
    // Sizes are those of the minified text of each item (plus the gap).
    assert_eq!(size_of(&r, "lib_b", "helper"), cg_size("fn h(){}\n"));
    assert_eq!(size_of(&r, "lib_a::inner", "K"), cg_size("const B:u32=3;"));
    assert_eq!(size_of(&r, "lib_a", "S"), cg_size("struct A{x:u8}"));
}

#[test]
fn the_totals_add_up_to_the_size_of_the_bundle() {
    let after = "#![allow(unused)]\nuse std::fmt;\nfn m() { h(); }\n\
        struct A { x: u8 } impl A { fn n() -> A { A { x: 1 } } }\n\
        const B: u32 = 3;\nfn h() {}\n";
    let bundle = bundle(after);
    let r = report("p", "bot", &libraries(), &[], BEFORE, &bundle).unwrap();
    assert_eq!(r.total, cg_size(&bundle));
    let items: usize = r.items.iter().map(|e| e.size).sum();
    let other: usize = r.other.iter().map(|(_, n)| n).sum();
    assert_eq!(items + other, r.total);
    let modules: usize = r.modules().iter().map(|m| m.1).sum();
    assert_eq!(modules, items);
    let get = |what| r.other.iter().find(|(w, _)| *w == what).unwrap().1;
    assert_eq!(get(HEADER), cg_size(HEADER_LINE));
    assert_eq!(get(ATTRIBUTES), cg_size("#![allow(unused)]"));
    assert_eq!(get(USES), cg_size("use std::fmt;"));
    assert_eq!(get(WRAPPERS), 0);
    let text = r.markdown();
    assert!(text.contains("- Total: "), "{text}");
    assert!(text.contains("- Limit: 100000"), "{text}");
    assert!(
        text.contains(&format!("- Left: {}", 100_000 - r.total)),
        "{text}"
    );
    assert!(text.contains("| `lib_a::inner` |"), "{text}");
}

#[test]
fn modules_left_in_place_are_paired_too() {
    // The flattener skipped: the bundle keeps its modules, renamed.
    let after = "#![allow(unused)]\nuse std::fmt;\nfn m() { h(); }\n\
        mod a { struct A { x: u8 } impl A { fn n() -> A { A { x: 1 } } }\n\
        mod b { const B: u32 = 3; } }\n\
        mod c { fn h() {} }\n";
    let bundle = bundle(after);
    let r = report("p", "bot", &libraries(), &[], BEFORE, &bundle).unwrap();
    assert_eq!(size_of(&r, "lib_a::inner", "K"), cg_size("const B:u32=3;"));
    let wrappers = r.other.iter().find(|(w, _)| *w == WRAPPERS).unwrap().1;
    assert!(wrappers > 0);
    let items: usize = r.items.iter().map(|e| e.size).sum();
    let other: usize = r.other.iter().map(|(_, n)| n).sum();
    assert_eq!(items + other, r.total);
}

#[test]
fn a_bundle_that_does_not_pair_up_is_an_error() {
    let missing = bundle("fn m() { h(); }\nstruct A { x: u8 }\nfn h() {}\n");
    let err = report("p", "bot", &libraries(), &[], BEFORE, &missing).unwrap_err();
    assert!(err.contains("do not pair up"), "{err}");
    let swapped = bundle(
        "fn m() {}\nimpl A { fn n() {} }\nstruct A { x: u8 }\nconst B: u32 = 3;\nfn h() {}\n",
    );
    let err = report("p", "bot", &libraries(), &[], BEFORE, &swapped).unwrap_err();
    assert!(err.contains("item 1"), "{err}");
}

#[test]
fn impl_headers_statics_and_macros_are_read() {
    let before = "static mut N: u8 = 0;\n\
        impl std::fmt::Display for Foo<'a> { fn fmt(&self) {} }\n\
        thread_local! { static T: u8 = 1; }\n\
        macro_rules! m { () => {}; }\n\
        const fn f() -> [u8; 2] { [0; 2] }\n\
        const Z: S = S { a: 1 };\n";
    let r = report("p", "bot", &[], &[], before, &bundle(before)).unwrap();
    let names: Vec<_> = r.items.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "N",
            "std::fmt::Display for Foo<'a>",
            "thread_local",
            "m",
            "f",
            "Z"
        ]
    );
}

#[test]
fn aliases_declared_by_the_renamer_are_shown_apart() {
    let before = "type Real = u8;\nfn main() {}\n";
    let bundle = bundle("type U=usize;type V<T>=Vec<T>;type R = u8;\nfn m() {}\n");
    let aliases = [
        ("usize".to_string(), "U".to_string(), 1),
        ("Vec".to_string(), "V".to_string(), 1),
    ];
    let r = report("p", "bot", &[], &aliases, before, &bundle).unwrap();
    let get = |what| r.other.iter().find(|(w, _)| *w == what).unwrap().1;
    assert_eq!(
        get(super::ALIASES),
        cg_size("type U=usize;type V<T>=Vec<T>;")
    );
    assert_eq!(r.items.len(), 2);
    let items: usize = r.items.iter().map(|e| e.size).sum();
    let other: usize = r.other.iter().map(|(_, n)| n).sum();
    assert_eq!(items + other, r.total);
    // A count that does not match is an error.
    let wrong = [("usize".to_string(), "U".to_string(), 3)];
    let err = report("p", "bot", &[], &wrong, before, &bundle).unwrap_err();
    assert!(err.contains("type aliases"), "{err}");
}
