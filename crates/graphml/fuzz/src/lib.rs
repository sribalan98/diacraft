//! The law of the GraphML reader for any bytes, and the files the fuzzer's bytes stand for. The crate's tests include this file (`integration-tests/crates/graphml/it/fuzz.rs`). The engine's fuzz target of the
//! format makes its files with the same recipe.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![allow(clippy::panic, reason = "a broken law must fail the run")]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the case count is bounded and fits in a u64"
)]

mod recipe;

use diacraft_graphml::notes::class;
use diacraft_graphml::{
    CASES_KEPT, EdgeLook, Graph, Label, MAX_EDGES, MAX_GRAPHS, MAX_LABEL_CHARS, MAX_NODES, MAX_POINTS_EACH, MAX_ROWS, MAX_VALUE_BYTES, Named,
    NodeLook, Notes, Point, Value, read,
};

pub use recipe::spelled;

/// What a read may hold: enough for any small file, so that a refusal for memory is a finding.
const ROOM: usize = 64 << 20;

/// Reads the files `data` stands for: the bytes themselves, and the elements they are a recipe of.
pub fn exercise(data: &[u8]) {
    check(data);
    check(&spelled(data));
}

/// Reads `bytes` and holds what is read to the limits of the reader and to what the engine makes a drawing from.
fn check(bytes: &[u8]) {
    let found = read(bytes, ROOM);
    assert_eq!(found, read(bytes, ROOM), "the same bytes are read the same");
    match found {
        Ok(drawing) => {
            assert!((1..=MAX_GRAPHS).contains(&drawing.graphs.len()));
            assert!(drawing.graphs.iter().map(|graph| graph.nodes.len()).sum::<usize>() <= MAX_NODES);
            assert!(drawing.graphs.iter().map(|graph| graph.edges.len()).sum::<usize>() <= MAX_EDGES);
            drawing.graphs.iter().for_each(check_graph);
            check_notes(&drawing.notes);
        }
        Err(error) => assert!(!error.words.is_empty() && error.words.chars().count() <= 300 && !error.words.contains("memory"), "{error}"),
    }
}

fn check_graph(graph: &Graph) {
    let mut ids = std::collections::HashSet::new();
    for (at, node) in graph.nodes.iter().enumerate() {
        assert!(!node.id.is_empty() && ids.insert(node.id.as_str()), "a name of its own");
        assert!(
            node.parent.is_none_or(|group| group < at && graph.nodes.get(group).is_some_and(|group| group.is_group)),
            "a group stands before its members"
        );
        check_label(node.label.as_ref());
        check_values(&node.values);
        node.look.iter().for_each(check_node_look);
    }
    for edge in &graph.edges {
        assert!(edge.source.node < graph.nodes.len() && edge.target.node < graph.nodes.len());
        check_label(edge.label.as_ref());
        check_values(&edge.values);
        edge.look.iter().for_each(check_edge_look);
    }
}

fn check_node_look(look: &NodeLook) {
    assert!(look.line.width.is_finite() && look.line.width >= 0.0);
    let corners = look.outline.corners();
    assert!(corners.iter().all(|(x, y)| (0.0..=1.0).contains(x) && (0.0..=1.0).contains(y)));
    let Some(geometry) = look.geometry else { return };
    assert!(geometry.x.is_finite() && geometry.y.is_finite() && geometry.width > 0.0 && geometry.height > 0.0);
    let size = (geometry.width, geometry.height);
    // A line from the middle out of the box leaves the outline on or inside the box.
    for far in [(1.0e6, 0.0), (0.0, -1.0e6), (1.0e6, 1.0e6), (-3.0e6, 1.0e5)] {
        let Some((x, y)) = look.outline.leave(size, (0.0, 0.0), far) else { panic!("{look:?} is not left toward {far:?}") };
        assert!(x.abs() <= size.0 * 0.500_001 && y.abs() <= size.1 * 0.500_001, "{look:?}: {x}, {y}");
    }
}

fn check_edge_look(look: &EdgeLook) {
    let finite = |(x, y): &Point| x.is_finite() && y.is_finite();
    assert!(look.line.width.is_finite() && look.line.width >= 0.0);
    if let Some(path) = &look.path {
        assert!(path.points.len() <= MAX_POINTS_EACH && path.points.iter().chain([&path.source, &path.target]).all(finite));
    }
}

fn check_label(label: Option<&Label>) {
    let Some(label) = label else { return };
    assert!(label.lines.iter().map(|line| line.chars().count()).sum::<usize>() <= MAX_LABEL_CHARS);
    assert!(label.lines.iter().all(|line| !line.contains(['\n', '\r', '\0'])));
    assert!(label.letters.as_ref().is_none_or(|letters| letters.size > 0.0 && letters.size.is_finite()));
}

fn check_values(values: &[Named]) {
    assert!(values.len() <= MAX_ROWS);
    for named in values {
        match &named.value {
            Value::Text(text) => assert!(text.len() <= MAX_VALUE_BYTES),
            Value::Number(number) => assert!(number.is_finite()),
            Value::Boolean(_) => {}
        }
    }
}

fn check_notes(notes: &Notes) {
    for (name, noted) in notes.iter() {
        assert!(class::ALL.contains(&name), "{name}");
        assert!(noted.count >= noted.cases.len() as u64 && noted.cases.len() <= CASES_KEPT, "{name}: {noted:?}");
    }
}
