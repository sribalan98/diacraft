//! The fuzz target's law (`crates/dot/fuzz/src/lib.rs`), run on crafted bytes and on bytes made from a seed.

#[path = "../../../../crates/dot/fuzz/src/lib.rs"]
mod law;

use diacraft_testkit_base::rng::xorshift_bytes;

#[test]
fn the_law_holds_for_bytes_made_from_seeds() {
    for seed in 0..3_000_u64 {
        let mut data = xorshift_bytes(seed, 4 + usize::try_from(seed % 120).unwrap());
        // Most of the inputs are the words of the language.
        if seed % 3 != 0 {
            data.iter_mut().for_each(|byte| *byte %= 96);
        }
        law::exercise(&data);
    }
}

#[test]
fn the_law_holds_for_crafted_files() {
    for text in [
        "",
        "digraph",
        "digraph {",
        "digraph { a -> b }",
        "strict graph { a -- a -- b [label=\"\\E\"] }",
        "digraph { bb=\"0,0,9,9\" a [pos=\"1,1\" label=<<TABLE><TR><TD PORT=\"n\">x<BR/>y</TD></TR></TABLE>>] a:n -> a [pos=\"1,1 2,2 3,3 4,4\"] }",
        "graph { a [label=<<!--<!-- -->] }",
        "graph { a [label=<<a <b \"> <!-- c\" > >] }",
        "graph { graph [charset=latin1] \u{e9} }",
    ] {
        law::exercise(text.as_bytes());
        for at in 0..text.len() {
            law::exercise(&text.as_bytes()[..at]);
        }
    }
}
