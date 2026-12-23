//! The fuzz target `graph_open` of `crates/engine/fuzz` run here: its law (`fuzz/src/graph.rs`, which `external_fuzzed` includes) held to crafted files and to graphs made of random statements.

use crate::io::clipboard::external_fuzzed::law::graph as law;

#[test]
fn the_law_holds_for_crafted_files() {
    for text in [
        "",
        "digraph { a -> b }",
        "a:n -> b:se [pos=\"1,1 2,2 3,3 4,4\"]; a -> a; b -> b:ne",
        "graph [bb=\"0,0,9,9\"] a -> b [pos=\"e,1,1 2,2 3,3 4,4 5,5\", label=\"x\"]",
        "subgraph cluster_a { \"\"; \"two\nlines\" } -> { c d }",
        "PK\u{3}\u{4}",
        "<svg content=\"",
        "node [shape=point style=invis] a -> b -> c -> a [splines=none]",
    ] {
        for first in [0, 1, 16, 17, 255] {
            law::graph_open(&[&[first], text.as_bytes()].concat());
        }
    }
}

#[test]
fn the_law_holds_for_graphs_made_of_statements() {
    const STATEMENTS: [&str; 22] = [
        "a;",
        "b [shape=diamond, style=\"filled,rounded\"];",
        "c [shape=circle, label=\"x\\ly\\r\"];",
        "d [pos=\"30,40\", width=2];",
        "a -> b;",
        "b -> a [label=back];",
        "a -> a;",
        "a:n -> b:se;",
        "c:nw -> c:_ [dir=both, arrowtail=crow];",
        "a -> {b c d} -> e;",
        "subgraph s { f g } -> a;",
        "subgraph cluster_x { f; node [style=invis]; h };",
        "a -> b [pos=\"1,1 2,2 3,3 4,4\"];",
        "e -> f [pos=\"e,9,9 1,1 2,2 3,3 4,4;5,5\", label=path];",
        "graph [bb=\"0,0,90,90\"];",
        "node [pos=\"9,9\"];",
        "graph [rankdir=LR, nodesep=2];",
        "graph [splines=ortho];",
        "graph [splines=none];",
        "edge [penwidth=4, color=\"#ff000080\"];",
        "r [shape=record, label=\"<p>one|{two|three}\"];",
        "r:p -> a;",
    ];
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    for _ in 0..150 {
        let mut text = vec![0];
        text.extend_from_slice(b"digraph {");
        for _ in 0..12 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            text.extend_from_slice(STATEMENTS[usize::try_from(state % 22).unwrap()].as_bytes());
        }
        text.push(b'}');
        law::graph_open(&text);
        assert!(diacraft_engine::dotfile::read_unattended(&text[1..], "a.gv").unwrap().is_some(), "{}", String::from_utf8_lossy(&text));
    }
}
