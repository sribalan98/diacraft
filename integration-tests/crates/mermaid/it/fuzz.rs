//! The fuzz target's law (`crates/mermaid/fuzz/src/lib.rs`), run on crafted texts and on texts made from a seed.

#[path = "../../../../crates/mermaid/fuzz/src/lib.rs"]
mod law;

use diacraft_testkit_base::rng::xorshift_bytes;

#[test]
fn the_law_holds_for_texts_made_from_seeds() {
    for seed in 0..6_000_u64 {
        let mut data = xorshift_bytes(seed, 3 + usize::try_from(seed % 60).unwrap());
        // Most of the inputs are the words of the syntax.
        if seed % 4 != 0 {
            let words = u8::try_from(law::recipe::WORDS.len()).unwrap();
            data.iter_mut().for_each(|byte| *byte %= words);
        }
        law::exercise(&data);
    }
}

#[test]
fn the_law_holds_for_the_recipe_of_a_style_of_end() {
    // The words these bytes stand for spell `style end --> ` under a header: a statement that must not make a node called `end`.
    law::exercise(&[0x00, 0x41, 0x03, 0x0a]);
}

#[test]
fn the_law_holds_for_crafted_texts_and_each_part_of_them() {
    for text in [
        "",
        "flowchart LR\nA[Start] --> B{Is it?}\nB -- yes --> C@{ shape: db, label: \"x\ny\" } & D:::hot\nclassDef hot fill:#f00,color:rgb(1,2,3)",
        "---\ntitle: T\n---\n%%{init: {\n}}%%\ngraph BT;a-->b;;subgraph s [\"`t`\"];a;end\naccDescr { x\ny }\nclick a \"u\" \"t\"\nlinkStyle 0,1 interpolate b stroke:red",
        "graph\r\nA[\"é#9829;<br/>#no;\"]\r%% c\rA e1@-.->|\"t\"| B\ne1@{ curve: x }\nstyle A stroke-width:1pt\\,2",
    ] {
        law::exercise(text.as_bytes());
        for at in 0..text.len() {
            law::exercise(&text.as_bytes()[..at]);
            law::exercise(&text.as_bytes()[at..]);
        }
    }
}
