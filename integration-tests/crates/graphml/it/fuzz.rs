//! The fuzz target's law (`crates/graphml/fuzz/src/lib.rs`), run on crafted files and on bytes made from a seed.

#[path = "../../../../crates/graphml/fuzz/src/lib.rs"]
mod law;

use diacraft_testkit_base::rng::xorshift_bytes;

#[test]
fn the_law_holds_for_bytes_made_from_seeds() {
    for seed in 0..6_000_u64 {
        law::exercise(&xorshift_bytes(seed, 4 + usize::try_from(seed % 200).unwrap()));
    }
}

#[test]
fn the_law_holds_for_crafted_files_and_every_start_of_them() {
    for text in [
        "<graphml/>",
        "<graphml><graph/></graphml>",
        "<graphml><key id=\"k\" for=\"node\"><default>x</default></key><graph><node id=\"a\"><data key=\"k\">1</data></node><edge source=\"a\" target=\"a\"/></graph></graphml>",
        "<!DOCTYPE graphml [<!ENTITY a \"b\">]><graphml><graph><node id=\"&a;\"/></graph></graphml>",
        "\u{feff}<graphml><graph><node id=\"\u{e9}\"><graph><node id=\"b\"/></graph></node></graph></graphml>",
    ] {
        for at in 0..=text.len() {
            law::exercise(&text.as_bytes()[..at]);
        }
    }
}
