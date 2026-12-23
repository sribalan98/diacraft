//! The fuzz target `graphml_open` of `crates/engine/fuzz` run here: its law (`fuzz/src/graph.rs`, which `external_fuzzed` includes) held to crafted files and to files made of the format's elements.

use crate::io::clipboard::external_fuzzed::law::graph as law;

#[test]
fn the_law_holds_for_crafted_files() {
    for text in [
        "",
        "<graphml/>",
        "<graphml><graph/></graphml>",
        "<graphml><graph><node id=\"a\"/></graph><graph id=\"b\"/></graphml>",
        "<graphml><graph><node id=\"g\" yfiles.foldertype=\"group\"><graph/></node><edge source=\"g\" target=\"g\"/></graph></graphml>",
        "<mxfile>",
        "PK\u{3}\u{4}",
    ] {
        for first in [0, 16, 17, 255] {
            law::graphml_open(&[&[first], text.as_bytes()].concat());
        }
    }
}

/// A refusal names the element that does not end. The fuzzer found one whose name filled the words past their most.
#[test]
fn the_law_holds_for_a_file_whose_damage_has_a_long_name() {
    let file = format!("\0<graphml><graph></{}></graphml>", "\u{11}".repeat(400));
    law::graphml_open(file.as_bytes());
}

#[test]
#[expect(clippy::cast_possible_truncation, reason = "the round's kind is 0 to 4 and a byte is the state's low bits")]
fn the_law_holds_for_files_made_of_the_formats_elements() {
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    for round in 0..600_usize {
        let mut input = vec![1, (round % 5) as u8];
        for _ in 0..8 + round % 90 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            input.push((state >> 32) as u8);
        }
        law::graphml_open(&input);
    }
}
