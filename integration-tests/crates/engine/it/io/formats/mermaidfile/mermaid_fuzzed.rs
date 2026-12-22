//! The fuzz target `mermaid_open` of `crates/engine/fuzz` run here: its law (`fuzz/src/graph.rs`, which `external_fuzzed` includes) held to crafted texts and to texts made of the syntax's words.

use crate::io::clipboard::external_fuzzed::law::graph as law;

#[test]
fn the_law_holds_for_crafted_texts() {
    for text in [
        "",
        "graph",
        "flowchart LR\nA --> A & B\nB -- x --> A",
        "flowchart LR\nA@{ shape: f-circ }\nB@{ shape: text, label: \"\" }\nSheet.1 ~~~ B",
        "flowchart RL\nsubgraph A\nA --> B\nend",
        "pie",
        "PK\u{3}\u{4}",
    ] {
        for first in [0, 16, 17, 255] {
            law::mermaid_open(&[&[first], text.as_bytes()].concat());
        }
    }
}

#[test]
#[expect(clippy::cast_possible_truncation, reason = "the round's kind is 0 to 4 and a byte is the state's low bits")]
fn the_law_holds_for_texts_made_of_the_syntaxs_words() {
    let words = u8::try_from(law::flowchart::WORDS.len()).unwrap();
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    for round in 0..400_usize {
        let mut input = vec![1, (round % 5) as u8];
        for _ in 0..4 + round % 40 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            input.push((state >> 32) as u8 % words);
        }
        law::mermaid_open(&input);
    }
}
