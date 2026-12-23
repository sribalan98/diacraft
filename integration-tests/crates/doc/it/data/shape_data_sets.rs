//! The shape data sets as one element: what is read from an element is what is written back.

use std::sync::Arc;

use diacraft_doc::{
    MAX_FIELD_CELLS, MAX_LOG_ITEMS, MAX_SET_FIELDS, MAX_SHAPE_DATA_SET_BYTES, RawAttrs, RawElement, RawNode, ShapeDataSet, ShapeDataSets,
    ShapeDataSetsError,
};

fn element(name: &str, attrs: &[(&str, &str)], children: Vec<RawElement>) -> RawElement {
    RawElement {
        name: Arc::from(name),
        attrs: RawAttrs::from_pairs(attrs.iter().copied()),
        children: children.into_iter().map(RawNode::Element).collect(),
    }
}

/// The element of one set with one field and a change log, every element of it in the prefix `p` (with its colon; empty for none).
fn sets_in(p: &str) -> RawElement {
    let named = |name: &str| format!("{p}{name}");
    let field = element(&named("CustProp"), &[("rowname", "Owner")], vec![element(&named("Label"), &[("result", "Owner")], Vec::new())]);
    let set = element(&named("Set"), &[("name", "Asset")], vec![field]);
    let log =
        element(&named("Change_Log"), &[], vec![element(&named("New_Items"), &[], vec![element(&named("Item"), &[("name", "Asset")], Vec::new())])]);
    let defns = element(&named("Set_Defns"), &[], vec![set]);
    element(&named("Custom_Property_Sets"), &[("Version", "11.0")], vec![defns, log])
}

#[test]
fn an_element_with_no_prefix_is_written_back_as_it_was_read() {
    let read = sets_in("");
    assert_eq!(ShapeDataSets::from_element(&read).unwrap().to_element(), read);
}

#[test]
fn an_element_in_a_prefix_is_written_back_in_it() {
    // The reader takes the element with or without a prefix: written with none, its elements are in another namespace than the file's.
    let read = sets_in("s:");
    assert_eq!(ShapeDataSets::from_element(&read).unwrap().to_element(), read);
}

#[test]
fn a_field_of_an_element_in_a_prefix_has_the_cells_it_has_with_no_prefix() {
    for prefix in ["", "s:"] {
        let sets = ShapeDataSets::from_element(&sets_in(prefix)).unwrap();
        assert_eq!(sets.sets[0].fields[0].cell("Label"), "Owner", "in the prefix {prefix:?}");
    }
}

#[test]
fn a_set_added_to_an_element_in_a_prefix_is_listed_in_the_change_log_it_has_and_written_in_the_prefix() {
    let mut sets = ShapeDataSets::from_element(&sets_in("s:")).unwrap();
    sets.add(ShapeDataSet { name: Arc::from("Pump"), ..ShapeDataSet::default() }).unwrap();
    let written = sets.to_element();
    let RawNode::Element(log) = &written.children[1] else { panic!("no change log in {written:?}") };
    let names: Vec<&str> = log.children.iter().filter_map(|n| if let RawNode::Element(list) = n { Some(&*list.name) } else { None }).collect();
    assert_eq!(names, ["s:New_Items", "s:Modified_Items", "s:Deleted_Items", "s:Renamed_Items"]);
    let back = ShapeDataSets::from_element(&written).unwrap();
    assert_eq!(back, sets);
}

#[test]
fn a_cell_in_another_prefix_than_its_element_is_read_by_its_local_name_and_written_back_in_its_own() {
    let cells = vec![element("o:Label", &[("result", "Theirs")], Vec::new()), element("Prompt", &[("result", "?")], Vec::new())];
    let field = element("s:CustProp", &[("rowname", "Owner")], cells);
    let set = element("s:Set", &[("name", "Asset")], vec![field]);
    let read = element("s:Custom_Property_Sets", &[], vec![element("s:Set_Defns", &[], vec![set])]);
    let sets = ShapeDataSets::from_element(&read).unwrap();
    let field = &sets.sets[0].fields[0];
    assert_eq!((field.cell("Label"), field.cell("Prompt")), ("Theirs", "?"));
    assert_eq!(sets.to_element(), read);
}

#[test]
fn a_prefix_so_long_that_the_elements_written_with_it_pass_the_byte_cap_is_refused() {
    // Every element the sets make carries the prefix of the root, so a long one is paid for by each of them.
    let prefix = format!("{}:", "p".repeat(100_000));
    let set = |n: usize| element(&format!("{prefix}Set"), &[("name", &n.to_string())], Vec::new());
    let defns = element(&format!("{prefix}Set_Defns"), &[], (0..100).map(set).collect());
    let read = element(&format!("{prefix}Custom_Property_Sets"), &[], vec![defns]);
    assert_eq!(ShapeDataSets::from_element(&read), Err(ShapeDataSetsError::TooMuchText));
}

/// An element of one set, `set`, with `fields`, and a change log `log` when there is one.
fn element_of(set: &str, fields: Vec<RawElement>, log: Option<RawElement>) -> RawElement {
    let defns = element("Set_Defns", &[], vec![element("Set", &[("name", set)], fields)]);
    element("Custom_Property_Sets", &[], std::iter::once(defns).chain(log).collect())
}

#[test]
fn a_field_of_as_many_cells_as_the_cap_is_read_and_one_more_is_refused() {
    let of = |n: usize| {
        let cells = (0..n).map(|k| element(&format!("Cell{k}"), &[("result", "x")], Vec::new())).collect();
        element_of("s", vec![element("CustProp", &[("rowname", "r")], cells)], None)
    };
    let sets = ShapeDataSets::from_element(&of(MAX_FIELD_CELLS)).unwrap();
    assert_eq!(sets.sets[0].fields[0].cells.len(), MAX_FIELD_CELLS);
    assert_eq!(ShapeDataSets::from_element(&of(MAX_FIELD_CELLS + 1)), Err(ShapeDataSetsError::TooManyCells));
}

#[test]
fn a_set_of_as_many_fields_as_the_cap_is_read_and_one_more_is_refused() {
    let of = |n: usize| element_of("s", (0..n).map(|k| element("CustProp", &[("rowname", &format!("r{k}"))], Vec::new())).collect(), None);
    let sets = ShapeDataSets::from_element(&of(MAX_SET_FIELDS)).unwrap();
    assert_eq!(sets.sets[0].fields.len(), MAX_SET_FIELDS);
    assert_eq!(ShapeDataSets::from_element(&of(MAX_SET_FIELDS + 1)), Err(ShapeDataSetsError::TooManyFields));
}

#[test]
fn a_change_log_of_as_many_entries_as_the_cap_is_read_and_one_more_is_refused() {
    let of = |n: usize| {
        let items = (0..n).map(|_| element("Item", &[("name", "s")], Vec::new())).collect();
        element_of("s", Vec::new(), Some(element("Change_Log", &[], vec![element("New_Items", &[], items)])))
    };
    let sets = ShapeDataSets::from_element(&of(MAX_LOG_ITEMS)).unwrap();
    assert_eq!(sets.log.as_ref().map(|log| log.lists[0].items.len()), Some(MAX_LOG_ITEMS));
    assert_eq!(ShapeDataSets::from_element(&of(MAX_LOG_ITEMS + 1)), Err(ShapeDataSetsError::TooManyLogItems));
}

#[test]
fn text_of_as_many_bytes_as_the_cap_is_read_and_one_byte_more_is_refused() {
    // The set's name, the field's row and the cell's name are 7 bytes: the value of the cell is the rest of the cap.
    let of = |value: usize| {
        let cell = element("Label", &[("result", &"v".repeat(value))], Vec::new());
        element_of("s", vec![element("CustProp", &[("rowname", "r")], vec![cell])], None)
    };
    let fits = MAX_SHAPE_DATA_SET_BYTES - "s".len() - "r".len() - "Label".len();
    let sets = ShapeDataSets::from_element(&of(fits)).unwrap();
    assert_eq!(sets.sets[0].fields[0].cell("Label").len(), fits);
    assert_eq!(ShapeDataSets::from_element(&of(fits + 1)), Err(ShapeDataSetsError::TooMuchText));
}
