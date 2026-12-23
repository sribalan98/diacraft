use super::*;

#[test]
fn the_ends_of_a_connector_are_told_from_the_cell_a_connect_row_names() {
    assert_eq!(end_of(Some("BeginX")), Some(false));
    assert_eq!(end_of(Some("BeginY")), Some(false));
    assert_eq!(end_of(Some("EndX")), Some(true));
    assert_eq!(end_of(Some("EndY")), Some(true));
    assert_eq!(end_of(Some("PinX")), None);
    assert_eq!(end_of(None), None);
}

#[test]
fn an_attribute_is_taken_out_of_a_list_and_the_others_stay_in_order() {
    let raw = RawAttrs::from_pairs([("OriginalID", "4"), ("UniqueID", "{1}"), ("IsCustomName", "1")]);
    let kept = without(&raw, "UniqueID");
    assert_eq!(kept.iter().collect::<Vec<_>>(), [("OriginalID", "4"), ("IsCustomName", "1")]);
    assert_eq!(without(&raw, "Nothing"), raw);
}

#[test]
fn a_copy_keeps_no_id_of_the_shape_it_was_copied_from_and_every_other_attribute() {
    let raw = RawAttrs::from_pairs([("UniqueID", "{1}"), ("xml:id", "id3"), ("ext:note", "x"), ("draw:id", "id3"), ("draw:layer", "layout")]);
    assert_eq!(copied_raw(&raw).iter().collect::<Vec<_>>(), [("ext:note", "x"), ("draw:layer", "layout")]);
    for one in NOT_COPIED {
        let alone = RawAttrs::from_pairs([("ext:note", "x"), (one, "v")]);
        assert_eq!(copied_raw(&alone).iter().collect::<Vec<_>>(), [("ext:note", "x")], "{one}");
    }
    let plain = RawAttrs::from_pairs([("ext:note", "x")]);
    assert_eq!(copied_raw(&plain), plain);
}

/// The cost of reading what a copy's formulas name, counted: a formula that names a shape by `ID` is read by the parser once or twice, and no other formula is.
#[test]
fn a_paste_of_4_096_shapes_reads_each_formula_that_names_a_shape_twice_at_most_and_no_other() {
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
    const SHAPES: u32 = 4_096;
    let mut page = PageBuilder::new();
    for i in 0..SHAPES {
        let shape = ShapeBuilder::new(i + 1)
            .cell("PinX", &(1.0 + f64::from(i % 64)).to_string())
            .cell("PinY", &(1.0 + f64::from(i / 64)).to_string())
            .cell("Width", "1")
            .cell("Height", "1")
            .formula("LocPinX", "Width*0.5", "0.5")
            .formula("LocPinY", "Sheet.1!Height*0.5", "0.5");
        page = page.shape(shape);
    }
    let built = DocBuilder::new().page(1, page).build();
    let mut session = crate::Session::with_test_document(built).unwrap();
    let ids: Vec<u32> = (1..=SHAPES).collect();
    session.execute("edit.copy", &serde_json::json!({"ids": ids})).unwrap();
    crate::tally::draw::reset();
    session.execute("edit.paste", &serde_json::json!({})).unwrap();
    let (parsed, naming) = (crate::tally::draw::formulas_parsed(), usize::try_from(SHAPES).unwrap());
    assert!((naming..=2 * naming).contains(&parsed), "{parsed} formulas parsed for {naming} that name a shape");
}

#[test]
fn a_clipboard_clone_shares_what_it_holds_and_counts_its_own_pastes() {
    let contents = Contents {
        entries: vec![],
        connects: vec![],
        masters: vec![],
        page: 1,
        bounds: Rect { x0: 0.0, y0: 0.0, x1: 1.0, y1: 1.0 },
        shapes: 0,
        pictures: false,
        named: vec![],
        from: Arc::new(Document::empty()),
        foreign: None,
        taken: None,
        links: vec![],
    };
    let clip = Clipboard { contents: Arc::new(contents), pastes: 0, last: None, source: None };
    let again = clip.pasted_at((1.0, -1.0));
    assert_eq!((clip.pastes(), again.pastes()), (0, 1));
    assert_eq!((clip.last_shift(), again.last_shift()), (None, Some((1.0, -1.0))));
    assert!(Arc::ptr_eq(&clip.contents, &again.contents));
    assert!(clip.is_empty());
    assert_eq!(clip.bounds(), (0.0, 0.0, 1.0, 1.0));
}

#[test]
fn the_groups_above_a_shape_are_found_in_one_walk_outermost_first_and_a_bad_path_finds_none() {
    use crate::draw::{drop_shape, group_shapes};
    let mut doc = Document::new_blank();
    let rectangle = crate::stencil::find_master("rectangle").unwrap();
    let ids: Vec<u32> = (0..3).map(|k| drop_shape(&mut doc, 1, rectangle, 1.0 + f64::from(k), 1.0).unwrap().id).collect();
    let inner = group_shapes(&mut doc, 1, ids.get(..2).unwrap(), 0).unwrap().id;
    let outer = group_shapes(&mut doc, 1, &[inner, ids[2]], 0).unwrap().id;
    let deep = doc.find_shape(Owner::Page(1), ids[0]).unwrap();
    assert_eq!(groups_above(&doc, &deep), [outer, inner]);
    let middle = doc.find_shape(Owner::Page(1), inner).unwrap();
    assert_eq!(groups_above(&doc, &middle), [outer]);
    let top = doc.find_shape(Owner::Page(1), outer).unwrap();
    assert!(groups_above(&doc, &top).is_empty(), "a shape of the page is in no group");
    // A path that leads nowhere, a page that is not there and a master's path give nothing and never panic.
    assert!(groups_above(&doc, &ShapeRef { owner: Owner::Page(1), path: vec![9, 9, 9] }).is_empty());
    assert!(groups_above(&doc, &ShapeRef { owner: Owner::Page(77), path: vec![0, 0] }).is_empty());
    assert!(groups_above(&doc, &ShapeRef { owner: Owner::Master(1), path: vec![0, 0] }).is_empty());
    assert!(groups_above(&doc, &ShapeRef { owner: Owner::Page(1), path: vec![] }).is_empty());
}

#[test]
fn a_master_pasted_into_another_drawing_names_no_part_of_the_package_it_came_from() {
    // A master read from a file names the part it came from and the `Rel` of its row: the drawing it is pasted into has a package of its own, which names its parts, and
    // two masters would otherwise name one part of it.
    let mut master = Master {
        id: 3,
        name_u: Some(Arc::from("Box")),
        part_name: Some(Arc::from("/visio/masters/master1.xml")),
        rel_id: Some(Arc::from("rId1")),
        ..Master::default()
    };
    let kept = || diacraft_doc::Kept { raw: diacraft_doc::RawAttrs::from_pairs([("k", "v")]), ..Default::default() };
    master.ext.make_mut().vsdx.0.push((Arc::from("Rel"), kept()));
    // The root of its part held an attribute and a prefix: the prefix is kept for what is kept below it, the rest goes.
    let root = diacraft_doc::Kept { raw: diacraft_doc::RawAttrs::from_pairs([("k", "v"), ("xmlns:zz", "urn:zz")]), ..Default::default() };
    master.ext.make_mut().vsdx.0.push((Arc::from("MasterContents"), root));
    master.ext.make_mut().vsdx.0.push((Arc::from("Shapes"), kept()));
    master.ext.make_mut().vsdx.0.push((Arc::from("Connects"), kept()));
    master.ext.make_mut().vsdx.0.push((Arc::from("NoPageSheet"), diacraft_doc::Kept::default()));
    let mut doc = Document::new_blank();
    let (map, left_out) = ensure_masters(&mut doc, &[Arc::new(master)]).unwrap();
    assert_eq!(left_out, 0, "nothing it keeps is a reference");
    let copy = doc.master(*map.get(&3).unwrap()).unwrap();
    assert!(copy.part_name.is_none() && copy.rel_id.is_none(), "{:?} {:?}", copy.part_name, copy.rel_id);
    let keys: Vec<&str> = copy.ext.get().map(|e| e.vsdx.0.iter().map(|(k, _)| &**k).collect()).unwrap_or_default();
    // The nodes its `Shapes` and `Connects` hold and whether its row had a `PageSheet` are the master's own; of the root of its part, the prefixes it declared.
    assert_eq!(
        keys,
        ["MasterContents", "Shapes", "Connects", "NoPageSheet"],
        "what is the master's own stays; the row's `Rel` and the root of its part go"
    );
    let root = copy.ext.get().and_then(|e| e.vsdx.0.iter().find(|(k, _)| &**k == "MasterContents").map(|(_, v)| v.clone())).unwrap();
    assert_eq!(root.raw, diacraft_doc::RawAttrs::from_pairs([("xmlns:zz", "urn:zz")]), "the root keeps its prefixes and nothing else");
    assert!(root.kept.is_empty());
}

/// A master with the ids given.
fn with_ids(id: u32, name: &str, unique: &str, base: &str) -> Arc<Master> {
    let mut m = Master { id, name_u: Some(Arc::from(name)), unique_id: Some(Arc::from(unique)), ..Master::default() };
    m.raw.push("BaseID", base);
    Arc::new(m)
}

#[test]
fn a_built_in_master_held_with_the_unique_id_of_0_2_3_is_the_drawings_master_of_the_same_base_id() {
    // A built-in master in a drawing may hold a `UniqueID` that is its `BaseID`'s text, or another one: the two are one master by the `BaseID`.
    let spec = crate::stencil::find_master("process").unwrap();
    // The `BaseID` the drawing's master holds: a master with a US and a metric size has its US variant's in a US drawing.
    let base = spec.guid_for(crate::stencil::Units::Us);
    let mut doc = Document::new_blank();
    let have = crate::stencil::ensure_master(&mut doc, spec).unwrap();
    let held = [with_ids(have + 4, "Process", &base, &base)];
    let (map, _) = ensure_masters(&mut doc, &held).unwrap();
    assert_eq!(map.get(&(have + 4)), Some(&have), "the document's own master, by its BaseID");
    assert_eq!(doc.masters.len(), 1, "no second copy");
    // The same master held under the `ID` the document gives its own: the same master.
    let held = [with_ids(have, "Process", &base, &base)];
    let (map, _) = ensure_masters(&mut doc, &held).unwrap();
    assert_eq!((map.get(&have), doc.masters.len()), (Some(&have), 1));
    // A master of a file whose BaseID is no built-in's is matched by its `UniqueID` alone, as before.
    let other = [with_ids(9, "Process", "{F0000000-0000-4000-8000-000000000009}", "{F0000000-0000-4000-8000-00000000000A}")];
    let (map, _) = ensure_masters(&mut doc, &other).unwrap();
    assert_eq!((map.get(&9), doc.masters.len()), (Some(&9), 2), "put back: another master");
    let again = [with_ids(11, "Other", "{F0000000-0000-4000-8000-000000000009}", "{F0000000-0000-4000-8000-00000000000B}")];
    let (map, _) = ensure_masters(&mut doc, &again).unwrap();
    assert_eq!((map.get(&11), doc.masters.len()), (Some(&9), 2), "the same UniqueID is the same master");
}

#[test]
fn two_masters_of_a_file_that_share_a_base_id_that_is_no_built_in_ones_stay_two() {
    let mut doc = Document::new_blank();
    let held = [
        with_ids(1, "A", "{A0000000-0000-4000-8000-000000000001}", "{B0000000-0000-4000-8000-000000000001}"),
        with_ids(2, "B", "{A0000000-0000-4000-8000-000000000002}", "{B0000000-0000-4000-8000-000000000001}"),
    ];
    let (map, _) = ensure_masters(&mut doc, &held).unwrap();
    assert_eq!((map.get(&1), map.get(&2), doc.masters.len()), (Some(&1), Some(&2), 2), "a copy that keeps a BaseID is another master");
}
