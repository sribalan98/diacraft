//! The params docs of the list, clipboard, group and stencil commands, and of `shape.members`, name the keys they take.

use serde_json::json;

use crate::cmd::command_sweep::keys;

#[test]
fn the_params_docs_name_the_keys_of_the_clipboard_group_and_stencil_commands() {
    // The clipboard commands and group and ungroup: the shapes are `ids`, and `edit.paste` takes the place of the copies.
    assert_eq!(keys("shape.members"), ["id", "page"]);
    assert_eq!(keys("list.info"), ["id", "page"]);
    assert_eq!(keys("list.insert"), ["list", "ids", "at", "page"]);
    assert_eq!(keys("list.reorder"), ["list", "ids", "at", "page"]);
    assert_eq!(keys("edit.copy"), ["ids", "page"]);
    assert_eq!(keys("edit.copy_drawio"), ["ids", "page"]);
    assert_eq!(keys("text.copy"), ["id", "page", "start", "end"]);
    // `copy_only` copies what a cut copies, for a window that copies first.
    assert_eq!(keys("edit.cut"), ["ids", "page", "copy_only", "keep_clipboard"]);
    assert_eq!(keys("edit.paste"), ["page", "x", "y", "selected"]);
    assert_eq!(keys("shape.duplicate"), ["ids", "dx", "dy", "into_group", "page"]);
    assert_eq!(keys("shape.transfer_page"), ["ids", "page", "to", "copy"]);
    assert_eq!(keys("shape.group"), ["ids", "page"]);
    assert_eq!(keys("shape.ungroup"), ["ids", "page"]);
    assert_eq!(keys("shape.rotate_diagram"), ["how", "ids", "page"]);
    assert_eq!(keys("shape.add_to_group"), ["group", "ids", "page"]);
    assert_eq!(keys("shape.remove_from_group"), ["ids", "page"]);
    // The stencil commands.
    assert_eq!(keys("stencil.open"), ["path", "id", "my_shapes"]);
    assert_eq!(keys("stencil.close"), ["id", "discard"]);
    assert_eq!(keys("stencil.new"), ["units"]);
    assert_eq!(keys("stencil.edit"), ["stencil", "on", "discard"]);
    assert_eq!(keys("stencil.save"), ["stencil", "force"]);
    assert_eq!(keys("stencil.save_as"), ["stencil", "path", "my_shapes", "force"]);
    assert_eq!(keys("stencil.copy"), ["masters", "page"]);
    assert_eq!(keys("stencil.search"), ["text", "mode", "page"]);
    assert_eq!(keys("stencil.quick"), ["stencil", "page"]);
    assert_eq!(keys("stencil.add_quick"), ["stencil", "master", "at"]);
    assert_eq!(keys("stencil.remove_quick"), ["stencil", "master"]);
    assert_eq!(keys("stencil.reset"), ["stencil"]);
    assert_eq!(keys("stencil.icon"), ["stencil", "master"]);
}

/// A parameter given as `null` is one left out, as `dash_style` and the other parameters of the call are: the rest of the call is done.
#[test]
fn a_pattern_master_given_as_null_is_one_left_out() {
    for key in ["fill_pattern_master", "line_pattern_master"] {
        let mut s = crate::blank_session();
        crate::run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3, "y": 3}));
        let answer = s.execute("shape.format", &json!({"ids": [1], "fill": "#ff0000", key: null}));
        assert!(answer.is_ok(), "{key}: {answer:?}");
    }
}

/// The same of the answers of a startup wizard: a template is started with none.
#[test]
fn a_wizard_given_as_null_is_one_left_out() {
    let mut s = diacraft_engine::Session::isolated();
    let answer = s.execute("file.new", &json!({"template": "basic-diagram", "wizard": null}));
    assert!(answer.is_ok(), "{answer:?}");
}

/// A key that an entry of a list does not take is refused by name, as the entries of `hyperlink.set` and `shapedata.define` refuse it.
#[test]
fn a_mistyped_key_in_an_entry_of_a_list_is_refused() {
    let mut taken = Vec::new();
    for (id, params) in [
        ("shape.gradient", json!({"ids": [1], "stops": [{"position": 0, "color": "#336699", "opacity": 50}, {"position": 1, "color": "#CC0000"}]})),
        ("text.format", json!({"ids": [1], "tabs": [{"position": 2, "align": "right"}]})),
        ("text.format", json!({"ids": [1], "tabs_add": [{"position": 2, "align": "right"}]})),
        ("document.set_properties", json!({"custom": [{"name": "Length", "type": "number", "value": "3.5", "unit": "m"}]})),
    ] {
        let mut s = crate::blank_session();
        crate::run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3, "y": 3}));
        if s.execute(id, &params).is_ok() {
            taken.push(format!("{id} {params}"));
        }
    }
    assert!(taken.is_empty(), "taken without a word: {taken:#?}");
}

/// A query of a page or of a shape that is not there says so in words, as `sheet.cell` and the other queries do: an empty answer would say that the page has nothing.
#[test]
fn a_query_of_a_page_or_a_shape_that_is_not_there_is_refused() {
    let mut s = crate::blank_session();
    crate::run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3, "y": 3}));
    let asked = [
        ("connector.neighbour", json!({"from": 77, "direction": "right"})),
        ("connector.neighbour", json!({"from": 1, "page": 999, "direction": "right"})),
        ("comment.list", json!({"page": 999})),
        ("language.at", json!({"page": 999})),
    ];
    let answered: Vec<_> =
        asked.iter().filter_map(|(id, params)| s.execute(id, params).ok().map(|answer| format!("{id} {params}: {answer}"))).collect();
    assert!(answered.is_empty(), "answered for what is not there: {answered:#?}");
}

/// A field query of a page that is not there says so in words, as the other queries of a page do.
#[test]
fn a_field_query_of_a_page_that_is_not_there_is_refused() {
    let mut s = crate::blank_session();
    let answer = s.execute("text.field_choices", &json!({"page": 999}));
    assert!(answer.is_err(), "answered for a page that is not there: {answer:?}");
}

/// The most rows `data.rows` answers is the most it documents: a count above it is refused, and the count at it is taken.
#[test]
fn a_count_of_rows_above_the_most_is_refused() {
    let mut s = crate::blank_session();
    crate::run(&mut s, "data.import", json!({"kind": "csv", "bytes": "SUQsTmFtZQoxLEFubgo="}));
    let answer = s.execute("data.rows", &json!({"set": 1, "count": 16_385}));
    assert!(answer.is_err(), "taken without a word: {answer:?}");
    crate::run(&mut s, "data.rows", json!({"set": 1, "count": 16_384}));
}

/// The most findings `spelling.check` answers is the most it documents: a `max` above it is refused, and the `max` at it is taken.
#[test]
fn a_max_of_findings_above_the_most_is_refused() {
    let mut s = crate::blank_session();
    let answer = s.execute("spelling.check", &json!({"max": 10_001}));
    assert!(answer.is_err(), "taken without a word: {answer:?}");
    crate::run(&mut s, "spelling.check", json!({"max": 10_000}));
}

/// `orgchart.info` says more of at most 1,024 shapes: a longer list is refused, not cut.
#[test]
fn a_list_of_shapes_longer_than_the_most_of_orgchart_info_is_refused() {
    let mut s = crate::blank_session();
    let ids: Vec<u32> = (1..=1_025).collect();
    let answer = s.execute("orgchart.info", &json!({"ids": ids}));
    assert!(answer.is_err(), "taken without a word");
    let shape = crate::run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}))["id"].clone();
    crate::run(&mut s, "orgchart.info", json!({"ids": vec![shape; 1_024]}));
}

/// The `quick` of `orgchart.info` is true or false, as the flags of the other commands are.
#[test]
fn a_quick_that_is_neither_true_nor_false_is_refused() {
    let mut s = crate::blank_session();
    let answer = s.execute("orgchart.info", &json!({"quick": "yes"}));
    assert!(answer.is_err(), "taken without a word: {answer:?}");
}

/// The other nested objects a command reads hold only the keys they take too: a slot change of the tabs, and a place of `edit.find` and of `edit.replace`. A match given back as
/// `edit.find` lists it is taken as it is.
#[test]
fn a_mistyped_key_in_a_nested_object_is_refused() {
    let mut s = crate::blank_session();
    crate::run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3, "y": 3}));
    crate::run(&mut s, "shape.set_text", json!({"id": 1, "text": "aaa"}));
    let asked = [
        ("text.format", json!({"ids": [1], "tabs_slots": {"from": [], "to": [], "form": []}})),
        ("edit.find", json!({"what": "a", "after": {"page": 1, "id": 1, "place": "text", "ofset": 0}})),
        ("edit.replace", json!({"what": "a", "with": "b", "at": {"page": 1, "id": 1, "place": "text", "start": 0, "end": 1, "strat": 0}})),
    ];
    let taken: Vec<_> = asked.iter().filter(|(id, params)| s.execute(id, params).is_ok()).map(|(id, params)| format!("{id} {params}")).collect();
    assert!(taken.is_empty(), "taken without a word: {taken:#?}");
    let found = crate::run(&mut s, "edit.find", json!({"what": "a"}));
    crate::run(&mut s, "edit.replace", json!({"what": "a", "with": "b", "at": found["matches"][0]}));
}

/// A key of a link given as null is a key left out, as at the top level of a call.
#[test]
fn a_key_of_a_link_given_as_null_is_one_left_out() {
    let mut s = crate::blank_session();
    crate::run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3, "y": 3}));
    let link = json!({"address": "https://example.com", "description": null, "new_window": null, "default": null});
    let answer = s.execute("hyperlink.set", &json!({"id": 1, "links": [link]}));
    assert!(answer.is_ok(), "{answer:?}");
}
