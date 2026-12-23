use diacraft_graphml::Graph;

use super::{Levels, place};

const GROUPS: &str = r#"<node id="g" yfiles.foldertype="group"><graph><node id="a"/><node id="h" yfiles.foldertype="group"><graph><node id="b"/></graph></node></graph></node><node id="c"/>"#;

fn graph(body: &str) -> Graph {
    let text = format!("<graphml><graph>{body}</graph></graphml>");
    diacraft_graphml::read(text.as_bytes(), 1 << 30).unwrap().graphs.remove(0)
}

/// An edge is laid out among the nodes beside each other that hold its two ends.
#[test]
fn an_edge_is_at_the_level_where_its_ends_part() {
    let at = |edge: &str| {
        let levels = Levels::of(&graph(&format!("{GROUPS}{edge}")));
        levels.edges.into_iter().enumerate().filter(|(_, edges)| !edges.is_empty()).map(|(level, edges)| (level, edges[0])).collect::<Vec<_>>()
    };
    assert_eq!(at(r#"<edge source="b" target="c"/>"#), [(0, (0, 1))]);
    assert_eq!(at(r#"<edge source="c" target="b"/>"#), [(0, (1, 0))]);
    assert_eq!(at(r#"<edge source="b" target="a"/>"#), [(1, (1, 0))]);
    assert_eq!(at(r#"<edge source="g" target="b"/>"#), [(0, (0, 0))], "a group and its member are in one node");
}

#[test]
fn a_group_is_round_what_it_holds() {
    let graph = graph(GROUPS);
    let places = place(&graph, &[(0.75, 0.5); 5]);
    for (at, node) in graph.nodes.iter().enumerate() {
        let Some(group) = node.parent else { continue };
        let (inner, outer) = (&places[at], &places[group]);
        let (low, high) = ((0.0, 0.0), (1.0, 1.0));
        assert!(inner.at(low).0 > outer.at(low).0 && inner.at(low).1 > outer.at(low).1, "{}", node.id);
        assert!(inner.at(high).0 < outer.at(high).0 && inner.at(high).1 + 0.5 < outer.at(high).1, "{}: under the heading", node.id);
    }
}
