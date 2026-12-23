use serde_json::json;

use super::super::{Kind, MAX_MASTERS, MAX_STENCILS, SEARCH_ID, parse, parse_search};
use super::*;

#[test]
fn the_engines_list_is_read_as_it_is_given_and_nothing_in_it_is_trusted() {
    let list = json!({"stencils": [
        {"id": "basic", "name": "Basic Shapes", "masters": [{"id": "rectangle", "name": "Rectangle", "width": 1.5, "height": 1.0}]},
        {"id": "two", "name": "Second", "masters": [{"id": "a", "name": "A\u{1b}[31m", "width": -3, "height": "tall"}, {"name": "no id"}]},
        {"name": "no id"},
        "not a stencil"
    ]});
    let stencils = parse(&list);
    assert_eq!(stencils.len(), 2);
    assert_eq!(
        stencils[0].masters,
        [MasterInfo {
            id: "rectangle".into(),
            name: "Rectangle".into(),
            width: 1.5,
            height: 1.0,
            one_d: false,
            autoconnect: true,
            part: false,
            report: false,
            stencil: None,
            member_of: None,
            icon: false,
            home: None,
            ends: None,
            prompt: None,
            pattern: None
        }]
    );
    assert_eq!(stencils[1].masters.len(), 1, "a master with no id is left out");
    assert_eq!(stencils[1].masters[0].name, "A[31m", "control characters do not reach the screen");
    assert_eq!((stencils[1].masters[0].width, stencils[1].masters[0].height), (1.0, 1.0), "a size that is not a size is a unit");
    assert!(parse(&json!({})).is_empty() && parse(&json!(null)).is_empty());
    let many = json!({"stencils": (0..=MAX_STENCILS).map(|i| json!({"id": format!("s{i}"), "name": "S", "masters": []})).collect::<Vec<_>>()});
    assert_eq!(parse(&many).len(), MAX_STENCILS);
}

#[test]
fn a_one_dimensional_masters_ends_are_read_from_the_list_and_nothing_in_it_is_trusted() {
    let list = json!({"stencils": [{"id": "s", "name": "S", "masters": [
        {"id": "a", "name": "A", "width": 1.5, "height": 0.0, "one_d": true, "ends": {"begin": 22, "end": 4, "pattern": 2}},
        {"id": "b", "name": "B", "width": 1.5, "height": 0.0, "one_d": true},
        {"id": "c", "name": "C", "width": 1.5, "height": 0.0, "one_d": true, "ends": "junk"},
        {"id": "d", "name": "D", "width": 1.0, "height": 1.0, "ends": {"begin": 3, "end": 3, "pattern": 1}},
        {"id": "e", "name": "E", "width": 1.5, "height": 0.0, "one_d": true, "ends": {"begin": 1000, "end": -4, "pattern": "dash"}}
    ]}]});
    let masters = &parse(&list)[0].masters;
    assert_eq!(masters[0].ends, Some(Ends { begin: 22, end: 4, pattern: 2 }));
    assert!(masters[0].directed_preview(), "a built-in one-dimensional master has its ends drawn");
    assert_eq!(masters[1].ends, None, "a list that says nothing gives none");
    assert!(masters[1].directed_preview(), "and the master is drawn as a plain line");
    assert_eq!(masters[2].ends, None, "an entry that is no object gives none");
    assert!(!masters[3].directed_preview(), "a two-dimensional master has no line ends to draw, whatever its entry says");
    assert_eq!(masters[4].ends, Some(Ends::PLAIN), "numbers that are none are no mark and a solid line");
    // A master of a stencil file keeps its own outline.
    let file = json!({"stencils": [{"id": "file-1", "name": "F", "builtin": false, "masters": [
        {"id": "1", "name": "Line", "width": 1.5, "height": 0.0, "one_d": true, "ends": {"begin": 4, "end": 4, "pattern": 1}}
    ]}]});
    assert!(!parse(&file)[0].masters[0].directed_preview(), "a file's master is never given the marks of a list");
}

#[test]
fn the_search_results_are_read_with_nothing_in_them_trusted() {
    let answer = json!({"text": "ar\u{1b}row", "matches": 3, "complete": false, "notes": ["one\u{7}", "two"], "results": [
        {"id": "arrows", "name": "Arrow Shapes", "builtin": true, "masters": [{"id": "arrows.right", "name": "Right Arrow", "width": 1.5, "height": 0.8}]},
        {"id": "file-2", "name": "Mine", "builtin": false, "masters": [{"id": "9", "name": "Hidden arrow", "hidden": true}, {"id": "10", "name": "Arrow Two"}]},
        {"name": "no id"}, "not a group"
    ]});
    let found = parse_search(&answer).unwrap();
    assert_eq!((found.text.as_str(), found.matches, found.complete), ("arrow", 3, false));
    assert_eq!(found.notes, ["one", "two"]);
    assert!(found.more.is_empty(), "a new search has had no press of More results");
    assert_eq!((found.stencil.kind, found.stencil.id.as_str(), found.stencil.name.as_str()), (Kind::Search, SEARCH_ID, "Search Results"));
    let ids: Vec<&str> = found.stencil.masters.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(ids, ["arrows.right", "10"], "a hidden master is left out");
    assert_eq!(found.stencil.masters[1].stencil.as_deref(), Some("file-2"));
    assert_eq!(found.stencil.masters[1].home.as_ref().map(|h| h.name.as_str()), Some("Mine"));
    assert!(parse_search(&json!({})).is_none());
    // Past the cap: a list of masters is cut as a stencil's is.
    let many = json!({"results": [{"id": "f", "name": "F", "builtin": false, "masters": (0..3_000).map(|i| json!({"id": i.to_string(), "name": "m"})).collect::<Vec<_>>()}]});
    assert_eq!(parse_search(&many).unwrap().stencil.masters.len(), MAX_MASTERS);
}
