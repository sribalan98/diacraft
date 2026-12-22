//! The law of the DOT reader for any bytes, and the files the fuzzer's bytes stand for. The crate's tests include this file (`integration-tests/crates/dot/it/fuzz.rs`).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![allow(clippy::panic, reason = "a broken law must fail the run")]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the case count is bounded and fits in a u64"
)]

use diacraft_dot::look::{EdgeLook, GraphLook, NodeLook};
use diacraft_dot::{CASES_KEPT, Graph, Label, MAX_EDGES, MAX_LABEL_CHARS, MAX_NODES, MAX_POINTS_EACH, Notes, read, sniff};

/// What a read may hold: enough for any small file, so that a refusal for memory is a finding.
const ROOM: usize = 64 << 20;

/// The words a byte below their number stands for: the language's own, and attributes with values of every kind.
const WORDS: &[&str] = &[
    "digraph ",
    "graph ",
    "strict ",
    "subgraph ",
    "node ",
    "edge ",
    "{",
    "}",
    "[",
    "]",
    "->",
    "--",
    ";",
    ",",
    "=",
    ":",
    "+",
    "\"",
    "\\",
    "<",
    ">",
    "a ",
    "b ",
    "cluster_x ",
    "1a",
    "-.5",
    "1e999",
    "// x\n",
    "/*",
    "*/",
    "# y\r",
    "\n",
    "\\N",
    "\\G",
    "\\E",
    "\\l",
    "\\r",
    "\\n",
    "\\L",
    "|",
    "<f0> ",
    "{a|b}",
    "\\|",
    "&amp;",
    "&#x41;",
    "&#0;",
    "&",
    "<!--",
    "-->",
    "<TABLE>",
    "</TABLE>",
    "<TR>",
    "</TR>",
    "<TD BALIGN=\"LEFT\">",
    "</TD>",
    "<BR/>",
    "<BR ALIGN=\"RIGHT\"/>",
    "<B>",
    "</B>",
    "<IMG SRC=\"x\"/>",
    "label=",
    "shape=record ",
    "shape=circle ",
    "shape=point ",
    "shape=what ",
    "style=\"filled,invis\" ",
    "style=\"setlinewidth(3),x(1,2)\" ",
    "color=\"0.5 1 1\" ",
    "color=\"#ff 00 00 80\" ",
    "color=\"red;0.5:blue\" ",
    "color=\"/svg/green\" ",
    "colorscheme=svg ",
    "penwidth=\"3 4\" ",
    "width=2in ",
    "fixedsize=shape ",
    "fontname=\"times:italic\" ",
    "fontname=\"A-BoldOblique\" ",
    "fontsize=0 ",
    "bb=\"0,0,9,9\" ",
    "pad=\"0.1,x\" ",
    "pos=\"1,1\" ",
    "pos=\"e,1,1 2,2 3,3 4,4 5,5;1,1\" ",
    "splines=ortho ",
    "rankdir=LR ",
    "cluster=true ",
    "charset=latin1 ",
    "headport=\"n:s\" ",
    ":n ",
    ":f0:_ ",
    "arrowhead=onormalvee ",
    "dir=both ",
    "tooltip=t ",
    "xlabel=x ",
    "\u{e9}",
    "\u{feff}",
    "\u{202e}",
];

/// The text the fuzzer's bytes stand for: a word for a byte below their number, else the byte.
fn spelled(data: &[u8]) -> Vec<u8> {
    let mut text = Vec::new();
    for byte in data.iter().take(4_096) {
        match WORDS.get(usize::from(*byte)) {
            Some(word) => text.extend_from_slice(word.as_bytes()),
            None => text.push(*byte),
        }
    }
    text
}

/// A file with `inside` between `before` and `after`.
fn around(before: &str, inside: &[u8], after: &str) -> Vec<u8> {
    [before.as_bytes(), inside, after.as_bytes()].concat()
}

/// Reads the files `data` stands for: the bytes themselves, and behind a first byte that picks the place, their words as a file, as statements, as attributes or as a label.
pub fn exercise(data: &[u8]) {
    check(data);
    let Some((place, rest)) = data.split_first() else { return };
    let words = spelled(rest);
    let placed = "digraph g { graph [bb=\"0,0,9,9\"] node [pos=\"1,1\"] ";
    let file = match place % 7 {
        0 => words,
        1 => around("digraph g { ", &words, " }"),
        2 => around(placed, &words, " }"),
        3 => around(&format!("{placed} a:n -> b:f0 [ "), &words, " ] }"),
        4 => around(&format!("{placed} a [ "), &words, " ] }"),
        5 => around("graph { a [shape=record, label=\"", &words, "\"] }"),
        _ => around("graph { a [label=<", &words, ">] a -- a }"),
    };
    check(&file);
}

/// What holds for every file: it is read the same twice, a refusal is in words with a line, and a graph is inside the limits with looks a drawing can be made of.
fn check(bytes: &[u8]) {
    let found = read(bytes, ROOM);
    assert_eq!(found, read(bytes, ROOM), "the same bytes are read the same");
    match found {
        Ok(graph) => {
            assert!(sniff(bytes), "a file that is read is known for a graph");
            check_graph(&graph);
        }
        Err(error) => assert!(error.line >= 1 && !error.words.is_empty() && !error.words.contains("memory"), "{error}"),
    }
}

fn check_graph(graph: &Graph) {
    assert!(graph.nodes.len() <= MAX_NODES && graph.edges.len() <= MAX_EDGES);
    let mut notes = graph.notes.clone();
    let look = GraphLook::read(graph, &mut notes);
    let placed = look.layout.is_some();
    let finite = |(x, y): (f64, f64)| x.is_finite() && y.is_finite();
    assert!(look.gaps.0 > 0.0 && look.gaps.1 > 0.0 && finite(look.gaps));
    let mut ports = Vec::new();
    for (at, node) in graph.nodes.iter().enumerate() {
        let found = NodeLook::read(graph, node, placed, &mut notes);
        assert!(found.size.0 > 0.0 && found.size.1 > 0.0 && finite(found.size) && finite(found.grown((1.0, 1.0))));
        assert!(found.line.weight.is_finite() && found.letters.size >= 1.0 && !found.letters.font.family.is_empty());
        assert!(!placed || look.layout.as_ref().and_then(|layout| layout.centre(at)).is_some_and(finite));
        check_label(&found.label, node.attributes.written("label").map_or(0, |value| value.text.len()));
        ports.push(found.ports().to_vec());
    }
    for edge in &graph.edges {
        assert!(edge.tail < graph.nodes.len() && edge.head < graph.nodes.len());
        let found = EdgeLook::read(graph, edge, &ports, placed, &mut notes);
        assert!(found.arrow_size.is_finite() && found.line.weight >= 0.0);
        if let Some(path) = &found.path {
            assert!(placed && path.points.len() % 3 == 1 && (4..=MAX_POINTS_EACH).contains(&path.points.len()));
            assert!(path.begin().is_some() && path.finish().is_some());
        }
        check_label(&found.label, edge.attributes.written("label").map_or(0, |value| value.text.len()));
    }
    check_notes(&notes);
}

fn check_label(label: &Label, written: usize) {
    let characters = label.paragraphs.iter().map(|paragraph| paragraph.text.chars().count()).sum::<usize>();
    assert!(characters <= MAX_LABEL_CHARS && label.paragraphs.len() <= MAX_LABEL_CHARS + 1);
    assert!(label.paragraphs.iter().all(|paragraph| !paragraph.text.contains(['\n', '\r', '\0'])));
    assert!(label.looked <= written.saturating_mul(3), "looked at {} bytes of {written}", label.looked);
}

fn check_notes(notes: &Notes) {
    for (class, noted) in notes.iter() {
        assert!(noted.count >= noted.cases.len() as u64 && noted.cases.len() <= CASES_KEPT, "{class}: {noted:?}");
    }
}
