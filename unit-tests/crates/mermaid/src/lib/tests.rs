//! The reader held to whole texts: the test vectors of as far as they are the reader's, and its limits. The engine's tests hold the drawings.

mod limits;
mod links;
mod nodes;
mod styles;

use super::{Error, ErrorKind, Flowchart, has_header, read};
use crate::header::Direction;

fn chart(text: &str) -> Flowchart {
    read(text.as_bytes()).unwrap_or_else(|error| panic!("{text}: {error}"))
}

fn refused(text: &str) -> Error {
    read(text.as_bytes()).map(|_| ()).expect_err(text)
}

/// The count of `class` and its cases.
fn noted(chart: &Flowchart, class: &str) -> (u64, Vec<String>) {
    chart.notes.get(class).map(|noted| (noted.count, noted.cases.clone())).unwrap_or_default()
}

/// Each node's id and label.
fn labels(chart: &Flowchart) -> Vec<(&str, &str)> {
    chart.nodes.iter().map(|node| (node.id.as_str(), node.label.as_str())).collect()
}

/// Each link as the ids of its nodes.
fn pairs(chart: &Flowchart) -> Vec<String> {
    chart.links.iter().map(|link| format!("{}-{}", chart.nodes[link.from].id, chart.nodes[link.to].id)).collect()
}

/// The text with other line ends.
#[test]
fn a_flowchart_has_its_nodes_links_and_direction() {
    let chart = chart("flowchart LR\nA[Start] --> B{Is it?}");
    assert_eq!((chart.direction, labels(&chart)), (Direction::LeftToRight, vec![("A", "Start"), ("B", "Is it?")]));
    assert_eq!(pairs(&chart), ["A-B"]);
    assert_eq!(chart.notes.iter().count(), 0);
    for text in ["flowchart LR\r\nA[Start] --> B{Is it?}\r\n", "flowchart LR\rA[Start] --> B{Is it?}", "\u{feff}flowchart LR;A[Start] --> B{Is it?};"]
    {
        assert_eq!(read(text.as_bytes()).unwrap(), chart);
    }
}

#[test]
fn the_header_is_found_after_what_is_taken_away_and_is_the_only_test_of_a_text() {
    for text in [
        "graph",
        "graph\nA-->B",
        "flowchart TD\n",
        "\n\n  graph LR;A-->B",
        "---\ntitle: T\n---\n%%{init: {}}%%\n%% c\nflowchart-elk RL\nnot a ( flowchart",
    ] {
        assert!(has_header(text), "{text}");
    }
    for text in [
        "",
        "graph of sales: up 5%",
        "Flowchart LR\nA-->B",
        "sequenceDiagram\nA->>B: Hi",
        "```mermaid\nflowchart LR\nA-->B\n```",
        "---\ntitle: T\nflowchart LR",
        "%%{init\nflowchart LR",
        "A\nflowchart LR",
    ] {
        assert!(!has_header(text), "{text}");
    }
}

/// And the other texts that are no flowchart.
#[test]
fn a_text_that_is_no_flowchart_is_refused_by_what_it_is() {
    assert_eq!(refused("sequenceDiagram\nA->>B: Hi").kind, ErrorKind::OtherDiagram("sequenceDiagram".to_owned()));
    for text in ["", "\n\n%% only a comment\n", "# A title"] {
        assert_eq!(refused(text).kind, ErrorKind::NotAFlowchart, "{text}");
    }
    let broken = refused("\nflowchart sideways\nA");
    assert_eq!((broken.kind, broken.line), (ErrorKind::Syntax, Some(2)));
    let not_text = read(b"flowchart LR\nA[\xff]").unwrap_err();
    assert_eq!((not_text.kind, not_text.line), (ErrorKind::NotText, None));
}

#[test]
fn configuration_is_passed_and_counted() {
    let chart = chart("---\ntitle: T\nconfig:\n  theme: forest\n---\n%%{init: {\"theme\":\"dark\"}}%%\nflowchart LR\nA-->B");
    assert_eq!((chart.nodes.len(), chart.links.len()), (2, 1));
    assert_eq!(noted(&chart, "mermaid_config_ignored"), (2, vec!["title".to_owned(), "config".to_owned()]));
    assert_eq!(noted(&chart, "mermaid_directive_ignored"), (1, vec!["init".to_owned()]));
}

#[test]
fn a_comment_holds_nothing() {
    assert_eq!(labels(&chart("flowchart LR\n%% this is a comment A -- text --> B{node}\n   C")), [("C", "C")]);
}

#[test]
fn the_accessible_title_and_description_are_the_last_ones() {
    let chart = chart("flowchart LR\naccTitle: First\naccTitle: Big decisions; yes\naccDescr: one line\naccDescr { First line\nsecond line }\nA");
    assert_eq!(chart.title.as_deref(), Some("Big decisions; yes"));
    assert_eq!(chart.description.as_deref(), Some("First line\nsecond line"));
    assert_eq!(refused("graph\naccDescr { open").line, Some(2));
    assert_eq!(super::read(b"graph\naccTitle:\nA").unwrap().title, None);
}

#[test]
fn a_click_is_counted_and_nothing_of_it_is_kept() {
    let chart = chart("flowchart LR\nA-->B\nclick A \"https://example.com/a;b\" \"tip\" _blank\nclick B call cb(\"a\")");
    assert_eq!(noted(&chart, "mermaid_click_ignored"), (2, vec!["A".to_owned(), "B".to_owned()]));
    assert_eq!(chart.nodes.len(), 2);
    assert!(!format!("{chart:?}").contains("example"));
}

/// The `;` of an entity code ends no statement, in what a click would call as anywhere else.
#[test]
fn an_entity_code_in_a_click_does_not_end_the_line() {
    let chart = chart("flowchart LR\nA-->B\nclick A call cb(#35;x) \"tip\"\nclick B call cb(x); C");
    assert_eq!(noted(&chart, "mermaid_click_ignored"), (2, vec!["A".to_owned(), "B".to_owned()]));
    assert_eq!(chart.nodes.len(), 3);
}

/// A header alone is a flowchart with nothing in it.
#[test]
fn a_header_alone_is_an_empty_flowchart() {
    let chart = chart("flowchart BT");
    assert_eq!((chart.direction, chart.nodes.len(), chart.links.len()), (Direction::BottomToTop, 0, 0));
}

#[test]
fn a_statement_outside_the_syntax_is_refused_on_its_line_with_what_was_expected() {
    for (text, line, words) in [
        ("flowchart TD\nA --> B\nA ->> C", 3, "a link such as -->"),
        ("flowchart LR\n--> B", 2, "a node or another statement"),
        ("flowchart LR\nA -->", 2, "after the link"),
        ("flowchart LR\nA --> B\n\nA B", 4, "a link such as -->"),
        ("flowchart LR\nA &  --> B", 2, "after &"),
        ("flowchart LR\nA: b", 2, "a colon or a comma"),
        ("flowchart LR\nA,B", 2, "a colon or a comma"),
        ("flowchart LR\nA[|f:v|x]", 2, "fields"),
        ("flowchart LR\nA[\"unterminated --> B", 2, "a quote is not closed"),
        ("flowchart LR\nA[a (b)]", 2, "double quotes"),
        ("flowchart LR\nA@{ shape: rect, label: &a [x] }", 2, "YAML"),
        ("flowchart LR\nstyle A", 2, "styles such as"),
        ("flowchart LR\nclass A", 2, "the name of a class"),
        ("flowchart LR\nclass --> B", 2, "the name of a class"),
        ("flowchart LR\nlinkStyle stroke:red", 2, "the numbers of links"),
        ("flowchart LR\nclick", 2, "after click"),
        ("flowchart LR\naccTitle big", 2, "a colon"),
    ] {
        let error = refused(text);
        assert_eq!((error.kind.clone(), error.line), (ErrorKind::Syntax, Some(line)), "{text}: {error}");
        assert!(error.words.contains(words), "{text}: {error}");
    }
}
