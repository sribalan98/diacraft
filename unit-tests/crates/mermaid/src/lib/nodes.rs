//! Nodes and subgraphs.

use super::{chart, labels, noted, pairs, refused};
use crate::outline::Outline;

fn outlines(text: &str) -> Vec<Outline> {
    chart(text).nodes.iter().map(|node| node.outline).collect()
}

#[test]
fn every_pair_of_brackets_is_a_node_of_its_own_outline() {
    let text =
        "flowchart TD\na1(r)\na2([s])\na3[[p]]\na4[(d)]\na5((c))\na6>o]\na7{d}\na8{{h}}\na9[/l/]\na10[\\l\\]\na11[/t\\]\na12[\\t/]\na13(((dc)))";
    let wanted = [
        Outline::Rounded,
        Outline::Terminator,
        Outline::Subroutine,
        Outline::Cylinder,
        Outline::Circle,
        Outline::Asymmetric,
        Outline::Decision,
        Outline::Hexagon,
        Outline::LeanRight,
        Outline::LeanLeft,
        Outline::Trapezoid,
        Outline::ManualOperation,
        Outline::DoubleCircle,
    ];
    assert_eq!(outlines(text), wanted);
    assert_eq!(noted(&chart(text), "mermaid_shape_approximated"), (3, ["round", "odd", "double circle"].map(str::to_owned).to_vec()));
}

#[test]
fn metadata_sets_the_outline_and_the_label() {
    let chart = chart(
        "flowchart LR\nA@{ shape: db, label: \"Orders\" }\nB@{ shape: card }\nC @{ shape: docs, label: 'Two\n   lines' }\nD[old]@{ label: \"\" }",
    );
    assert_eq!(labels(&chart), [("A", "Orders"), ("B", "B"), ("C", "Two\nlines"), ("D", "D")]);
    assert_eq!(
        chart.nodes.iter().map(|node| node.outline).collect::<Vec<_>>(),
        [Outline::Cylinder, Outline::Process, Outline::Documents, Outline::Process]
    );
    assert_eq!(noted(&chart, "mermaid_shape_approximated"), (1, vec!["card".to_owned()]));
}

#[test]
fn an_icon_and_a_picture_are_boxes_with_their_label_and_never_fetched() {
    let chart = chart(
        "graph\nA@{ icon: \"fa:user\", form: \"square\", label: \"User\", pos: \"t\", h: 60 }\nB@{ img: \"https://example.com/x.png\", shape: circle }",
    );
    assert_eq!(labels(&chart), [("A", "User"), ("B", "B")]);
    assert!(chart.nodes.iter().all(|node| node.outline == Outline::Process));
    assert_eq!(noted(&chart, "mermaid_external_ignored"), (2, vec!["A".to_owned(), "B".to_owned()]));
    assert_eq!(noted(&chart, "mermaid_metadata_ignored"), (3, ["form", "pos", "h"].map(str::to_owned).to_vec()));
    assert_eq!(noted(&chart, "mermaid_shape_approximated").0, 0);
}

#[test]
fn the_last_text_and_the_last_outline_of_a_node_count() {
    let chart = chart("graph\nA(one<b>)\nA{two}\nA --> B\nB --> A\nB[three]");
    assert_eq!(labels(&chart), [("A", "two"), ("B", "three")]);
    assert_eq!(chart.nodes[0].outline, Outline::Decision);
    assert_eq!(chart.notes.iter().count(), 0, "what the last one takes the place of is not counted");
}

#[test]
fn the_word_end_closes_a_subgraph_and_is_no_node() {
    for (text, line) in
        [("flowchart LR\nstart --> end", 2), ("flowchart LR\nA --> B\nend", 3), ("flowchart LR\nend --> A", 2), ("flowchart LR\nend[x]", 2)]
    {
        let error = refused(text);
        assert_eq!(error.line, Some(line), "{text}");
        assert!(error.words.contains("End"), "{error}");
    }
    let open = refused("flowchart LR\nsubgraph S\nA");
    assert_eq!((open.line, open.words.contains("not closed")), (Some(2), true));
    assert_eq!(labels(&chart("graph\nstart --> End\nendpoint\nclassic\ngraphs\nstyles")).len(), 6);
}

/// With a subgraph that is linked before it is opened.
#[test]
fn a_subgraph_gives_its_nodes_and_is_none_itself() {
    let text = "flowchart TB\nide1 --> c1\nc1-->a2\nsubgraph one\na1-->a2\nend\nsubgraph ide1 [two]\nb1-->b2\nend\none --> ide1";
    let chart = chart(text);
    assert_eq!(labels(&chart).iter().map(|(id, _)| *id).collect::<Vec<_>>(), ["c1", "a2", "a1", "b1", "b2"]);
    assert_eq!(pairs(&chart), ["c1-a2", "a1-a2", "b1-b2"]);
    assert_eq!(noted(&chart, "mermaid_subgraphs_unframed"), (2, vec!["one".to_owned(), "ide1 (two)".to_owned()]));
    assert_eq!(noted(&chart, "mermaid_link_to_subgraph_dropped"), (2, vec!["ide1 --> c1".to_owned(), "one --> ide1".to_owned()]));
}

#[test]
fn a_subgraph_is_named_by_one_word_by_words_or_by_nothing() {
    for (head, case) in [
        ("subgraph one", "one"),
        ("subgraph \"one\"", "one"),
        ("subgraph My group (big)", "My group (big)"),
        ("subgraph \"`My **group**`\"", "My group"),
        ("subgraph id [A title]", "id (A title)"),
        ("subgraph id[\"A #quot;title#quot;\"]", "id (A \"title\")"),
    ] {
        let chart = chart(&format!("graph\n{head}\nA\nend\nid --> one --> My"));
        assert_eq!(noted(&chart, "mermaid_subgraphs_unframed"), (1, vec![case.to_owned()]), "{head}");
        let names: Vec<&str> = labels(&chart).iter().map(|(id, _)| *id).collect();
        assert_eq!((names.contains(&"one"), names.contains(&"id")), (case != "one", !case.starts_with("id")), "{head}");
    }
    assert_eq!(noted(&chart("graph\nsubgraph\nA\nend"), "mermaid_subgraphs_unframed"), (1, Vec::new()));
    let twice = chart("graph\nsubgraph S\nA\nend\nsubgraph S\nB\nsubgraph S\nC\nend\nend");
    assert_eq!((twice.nodes.len(), noted(&twice, "mermaid_subgraphs_unframed").0), (3, 1), "a repeated id is the same subgraph");
}

/// And what else is said of a subgraph.
#[test]
fn what_a_subgraph_asks_for_is_counted() {
    let chart = chart(
        "flowchart LR\nsubgraph S [Title]\ndirection TB\nx --> y\nend\ndirection RL\nS@{ view: collapsed }\nclassDef hot fill:red\nclass S hot\nstyle S fill:red",
    );
    assert_eq!(pairs(&chart), ["x-y"]);
    assert_eq!(noted(&chart, "mermaid_direction_ignored"), (2, vec!["S".to_owned()]));
    assert_eq!(noted(&chart, "mermaid_metadata_ignored"), (1, vec!["view".to_owned()]));
    assert_eq!(noted(&chart, "mermaid_style_unsupported").0, 0);
    let node = super::chart("graph\ndirection --> A");
    assert_eq!(pairs(&node).len(), 1);
}

/// The `;` of an entity code ends no statement.
#[test]
fn an_entity_code_in_the_title_of_a_subgraph_does_not_end_the_line() {
    for (title, case) in
        [("Sales #amp; Costs", "Sales & Costs"), ("Part #35;2 of 3", "Part #2 of 3"), ("s1 [Sales #amp; Costs]", "s1 (Sales & Costs)")]
    {
        let chart = chart(&format!("flowchart LR\nsubgraph {title}\nA\nend"));
        assert_eq!(labels(&chart), [("A", "A")], "{title}");
        assert_eq!(noted(&chart, "mermaid_subgraphs_unframed"), (1, vec![case.to_owned()]), "{title}");
    }
}
