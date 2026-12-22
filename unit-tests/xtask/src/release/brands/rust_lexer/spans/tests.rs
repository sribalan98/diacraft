use super::*;

#[test]
fn the_lexer_knows_strings_chars_and_lifetimes() {
    let t = b"let c = '\"'; let s = r#\"a \"// no\" b\"#; fn f<'a>(x: &'a str) {} // yes\nlet e = '\\'';";
    let spans = rust_spans(t);
    let comments: Vec<&[u8]> = spans.comments.iter().map(|&(a, b)| &t[a..b]).collect();
    assert_eq!(comments, vec![&b"// yes"[..]]);
    let strings: Vec<&[u8]> = spans.strings.iter().map(|&(a, b)| &t[a..b]).collect();
    assert_eq!(strings, vec![&b"a \"// no\" b"[..]]);
}

/// The text of each `#[cfg(test)]` block of `t`.
fn blocks(t: &str) -> Vec<&str> {
    rust_spans(t.as_bytes()).tests.iter().map(|&(a, b)| &t[a..b]).collect()
}

#[test]
fn an_attribute_on_a_match_arm_does_not_mark_what_follows_the_arm() {
    let middle = "fn write(p: Pack) {\n    match p {\n        #[cfg(test)]\n        Pack::Panics => panic!(\"forced\"),\n        Pack::Stored => { store(\"shipped\") }\n    }\n}\nfn write_next() { log(\"shipped\") }\n";
    assert_eq!(blocks(middle), Vec::<&str>::new());
    let last = "match p {\n    Pack::Stored => 1,\n    #[cfg(test)]\n    Pack::Panics => 2\n}\nfn write_next() { log(\"shipped\") }\n";
    assert_eq!(blocks(last), Vec::<&str>::new());
}

#[test]
fn an_attribute_on_a_field_a_variant_or_an_argument_ends_with_it() {
    for marked in [
        "struct S {\n    #[cfg(test)]\n    hook: u32,\n    n: u32,\n}",
        "struct S {\n    #[cfg(test)]\n    pub(crate) hook: u32\n}",
        "enum E {\n    #[cfg(test)]\n    Panics,\n    Stored,\n}",
        "fn f(#[cfg(test)] hook: u32, n: u32);",
        "fn f(n: u32, #[cfg(test)] hook: u32) { g(\"shipped\") }",
        "static T: &[u32] = &[#[cfg(test)] 1, 2];",
    ] {
        let text = format!("{marked}\nimpl S {{\n    fn g() {{ log(\"shipped\") }}\n}}\n");
        assert_eq!(blocks(&text), Vec::<&str>::new(), "{marked}");
    }
}

#[test]
fn an_attribute_inside_a_test_block_does_not_reach_past_it() {
    let t = "#[cfg(test)]\nmod t {\n    struct S {\n        #[cfg(test)]\n        a: u32,\n    }\n}\nfn shipped() { other }\n";
    assert_eq!(blocks(t).len(), 1);
}

#[test]
fn a_match_arm_with_a_block_is_marked_to_the_end_of_that_block() {
    let t = "match p {\n    #[cfg(test)]\n    Pack::Panics => { test }\n    Pack::Stored => { shipped }\n}";
    assert_eq!(blocks(t), vec!["{ test }"]);
}

#[test]
fn the_commas_of_an_items_generics_and_bounds_do_not_end_its_attribute() {
    for item in [
        "fn f() -> Result<(), String> { body }",
        "fn f<A, B>(a: A, b: B) where A: Read, B: Write { body }",
        "pub(crate) fn f() -> HashMap<u32, u32> { body }",
        "#[allow(dead_code)]\n// why, and\n/* how, */\nimpl<K, V> Map<K, V> { body }",
        "const M: Pair<u32, u32> = Pair { body };",
        "let m: HashMap<u32, u32> = HashMap { body };",
        "unsafe impl<A, B> Send for P<A, B> { body }",
    ] {
        let text = format!("#[cfg(test)]\n{item}\nfn shipped() {{ other }}\n");
        assert_eq!(blocks(&text), vec!["{ body }"], "{item}");
    }
}
