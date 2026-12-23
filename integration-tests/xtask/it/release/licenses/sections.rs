//! `cargo xtask licenses`: the sections of the notices keep the numbers that their words name.

use std::collections::BTreeSet;

use xtask::release::licenses::assemble::{Assembly, Build};
use xtask::release::licenses::packs::{Pack, with_packs};
use xtask::release::licenses::render::{next_section, render};

use super::stale_lists::holding;

/// One build for `triple`.
fn build(triple: &str) -> Vec<Build> {
    vec![Build { triple: triple.to_owned(), label: triple.to_owned(), programs: Vec::new(), together: BTreeSet::new() }]
}

/// The words of `text` on one line, so that where the prose is broken does not matter.
fn words(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The word lists and the language packs follow the typeface, so its licence is not the last thing in either file.
#[test]
fn the_introduction_names_the_section_of_the_dejavu_licence() {
    for triple in ["x86_64-unknown-linux-gnu", "wasm32-unknown-unknown"] {
        let text = render(&holding(&["craft-proof"]), &build(triple));
        assert!(words(&text).contains("is in section 5."), "{triple}: {text}");
        assert!(text.contains("\n5. The typeface DejaVu Sans\n"), "{triple}");
        assert!(!words(&text).contains("at the end of this file"), "{triple}");
    }
}

#[test]
fn the_language_packs_take_the_number_after_the_last_section() {
    let pack = Pack { locale: "xx".to_owned(), name: "Example".to_owned(), licence: "MIT".to_owned(), upstream: "https://example.org".to_owned() };
    let builds = build("x86_64-unknown-linux-gnu");
    for (assembly, number) in [(Assembly::default(), 6), (holding(&["craft-proof"]), 7)] {
        assert_eq!(next_section(&assembly), number);
        let text = with_packs(&render(&assembly, &builds), next_section(&assembly), std::slice::from_ref(&pack)).unwrap();
        assert!(text.contains(&format!("\n{number}. The spelling dictionaries beside the programs\n")), "{text}");
        assert_eq!(text.contains("\n6. The English word lists\n"), number == 7);
    }
}
